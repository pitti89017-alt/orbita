//! Quello che la finestra può far fare: spostare nel Cestino le cose dell'ultima anteprima, rimetterle a posto, eliminarle. E guardare il registro.
//!
//! La finestra manda solo numeri: quello dell'anteprima che ha mostrato, o quello di un'operazione del registro.

use crate::{
    apri,
    archivio::Archivio,
    pulizia::{Perche, VoceAnteprima},
};
use orbita_core::{
    Controllo, Guasto,
    avvio::{self, NonCambiata},
    pulizia::{self, Adesso, CambioAvvio, Esito, Piani, Piano, Protetti, Registro, Resta, Ritorno, Stato, VoceRegistro, VoceTornata, tutte_le_regole},
};
use orbita_platform::Cestino;
use serde::Serialize;
use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
    sync::Mutex,
};

/// Com'è andata. `operazione` manca se non si è provato a spostare niente.
#[derive(Debug, Serialize)]
pub struct Fatte {
    pub operazione: Option<u64>,
    pub voci: Vec<VoceAnteprima>,
}

#[derive(Debug, Serialize)]
pub struct Tornate {
    pub voci: Vec<VoceTornataVista>,
    /// I byte liberi in più, misurati. Vuoto se non si sa, o se si è solo rimesso a posto.
    pub liberati: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct VoceTornataVista {
    pub id: u64,
    pub nome: String,
    pub peso: u64,
    /// Perché è rimasta nel Cestino.
    pub resta: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct RegistroVisto {
    /// Quello di prima non si capiva: è stato messo da parte, e questo comincia da zero.
    pub ricominciato: bool,
    /// Dalla più recente.
    pub operazioni: Vec<OperazioneVista>,
    /// Le voci all'avvio spente e riaccese, dalla più recente.
    pub avvio: Vec<CambioVisto>,
}

#[derive(Debug, Serialize)]
pub struct CambioVisto {
    pub numero: u64,
    pub quando: i64,
    pub nome: String,
    pub etichetta: String,
    /// Vero se è stata riaccesa.
    pub accesa: bool,
    /// È l'ultimo cambio di quella voce, e l'ha spenta.
    pub riaccendibile: bool,
}

#[derive(Debug, Serialize)]
pub struct OperazioneVista {
    pub numero: u64,
    pub quando: i64,
    pub voci: Vec<VoceVista>,
}

#[derive(Debug, Serialize)]
pub struct VoceVista {
    pub id: u64,
    pub nome: String,
    /// Dove stava.
    pub via: String,
    /// L'ha scelta l'utente: nessuna regola la riconosce.
    pub tua: bool,
    /// L'app che si stava disinstallando.
    pub app: Option<String>,
    pub peso: u64,
    pub stato: &'static str,
    /// Perché è rimasta dov'era.
    pub salto: Option<Perche>,
    /// L'ultimo cambiamento.
    pub quando: i64,
}

/// L'ultima anteprima mostrata, e il registro di quello che è stato fatto. Uno alla volta: chi arriva dopo aspetta.
pub struct Cestinaio {
    registro: Archivio<Registro>,
    piani: Mutex<Piani>,
}

impl Cestinaio {
    pub fn nuovo(dove: PathBuf) -> Cestinaio {
        Cestinaio { registro: Archivio::nuovo(dove, Registro::apri, Registro::ricomincia), piani: Mutex::default() }
    }

    /// Tiene da parte quello che la finestra sta per mostrare. Quello di prima non vale più.
    pub fn metti(&self, piano: Piano) -> u64 {
        apri(&self.piani).metti(piano).numero
    }

    /// C'è una nuova analisi.
    pub fn scade(&self) {
        apri(&self.piani).scade();
    }

    /// Porta nel Cestino quello che c'era nell'anteprima `piano`, e nient'altro.
    pub fn esegui(&self, piano: u64, cestino: &dyn Cestino, protetti: &Protetti, adesso: &dyn Fn() -> Adesso<'static>, controllo: &Controllo, avanza: &dyn Fn(usize)) -> Result<Fatte, String> {
        self.con(|registro| {
            let Some(piano) = apri(&self.piani).prendi(piano, adesso().quando) else { return Ok(None) };
            let fatto = pulizia::esegui(piano, cestino, registro, protetti, adesso, controllo, avanza);
            let voci = fatto.voci.into_iter().map(|v| {
                let salto = match &v.esito {
                    Esito::NelCestino => None,
                    Esito::Saltato(s) => Some(s.into()),
                    Esito::NonSo => Some(Perche { perche: "non-so".into(), app: None }),
                };
                VoceAnteprima { id: v.nodo.0, peso: v.peso, libera: v.libera, trattenuti: v.trattenuti, salto, solo_sincronizzata: false }
            });
            Ok(Some(Fatte { operazione: fatto.operazione, voci: voci.collect() }))
        })?
        .ok_or_else(|| "L’anteprima è di prima: va rifatta, perché intanto qualcosa può essere cambiato. Orbita non ha spostato niente.".into())
    }

    pub fn rimetti(&self, operazione: u64, cestino: &dyn Cestino, controllo: &Controllo, quando: i64, avanza: &dyn Fn(usize)) -> Result<Tornate, String> {
        self.con(|r| pulizia::rimetti(operazione, cestino, r, controllo, quando, avanza)).map(|voci| Tornate { voci: tornate(voci), liberati: None })
    }

    /// `liberi` dice quanti byte ha liberi il disco.
    pub fn elimina(&self, operazione: u64, cestino: &dyn Cestino, controllo: &Controllo, quando: i64, liberi: &dyn Fn() -> Option<u64>, avanza: &dyn Fn(usize)) -> Result<Tornate, String> {
        self.con(|r| pulizia::elimina(operazione, cestino, r, controllo, quando, liberi, avanza)).map(|e| Tornate { voci: tornate(e.voci), liberati: e.liberati })
    }

    /// Prima guarda dov'è davvero ogni cosa: il Cestino può averlo svuotato qualcun altro, o Orbita può essersi interrotta.
    pub fn registro(&self, cestino: &dyn Cestino, quando: i64) -> Result<RegistroVisto, String> {
        self.con(|r| {
            r.riconcilia(cestino, quando)?;
            let operazioni = r.operazioni()?.into_iter().map(|o| OperazioneVista { numero: o.numero, quando: o.quando, voci: o.voci.iter().map(racconta).collect() });
            Ok(RegistroVisto { ricominciato: r.ricominciato(), operazioni: operazioni.collect(), avvio: visti(r.cambi_avvio()?) })
        })
    }

    /// Spegne o riaccende una voce all'avvio con `fai`, scrivendolo prima nel Registro.
    pub fn cambia_avvio(&self, etichetta: &str, nome: &str, accesa: bool, quando: i64, fai: &dyn Fn(&str, bool) -> io::Result<()>) -> Result<(), String> {
        self.con(|r| match avvio::cambia(r, etichetta, nome, accesa, quando, || fai(etichetta, accesa)) {
            Ok(()) => Ok(Ok(())),
            Err(NonCambiata::Registro(g)) => Err(g),
            Err(NonCambiata::Sistema(e)) => Ok(Err(format!("Il sistema non l’ha fatto, e non è cambiato niente: {e}"))),
            Err(NonCambiata::NonSo) => Ok(Err("Il sistema ci sta mettendo troppo: non so se è riuscito. La riga è nel Registro, e l’elenco dice com’è adesso.".to_string())),
        })?
    }

    pub fn cambi_avvio(&self) -> Result<Vec<CambioVisto>, String> {
        self.con(|r| r.cambi_avvio().map(visti))
    }

    /// Riaccende la voce di quel cambio, se è ancora l'ultima cosa che le è successa.
    pub fn riaccendi(&self, numero: u64, fai: &dyn Fn(&str, bool) -> io::Result<()>, quando: i64) -> Result<(), String> {
        let c = self.cambi_avvio()?.into_iter().find(|c| c.numero == numero && c.riaccendibile).ok_or("È già stata riaccesa, o il Registro nel frattempo è cambiato.")?;
        self.cambia_avvio(&c.etichetta, &c.nome, true, quando, fai)
    }

    fn con<T>(&self, fai: impl FnOnce(&mut Registro) -> Result<T, Guasto>) -> Result<T, String> {
        self.registro.con(fai).map_err(|e| senza_registro(&e))
    }
}

fn senza_registro(e: &Guasto) -> String {
    eprintln!("registro non disponibile: {e:?}");
    match e {
        Guasto::VersioneNuova(_) => "Il registro l’ha scritto una Orbita più nuova: questa non lo può usare. Aggiorna Orbita e riprova.",
        Guasto::Rovinato => "Il registro si era rovinato: Orbita l’ha messo da parte e ne ha cominciato uno nuovo. Quello che aveva già spostato è ancora nel Cestino, e da lì si può rimettere a posto. Riprova.",
        _ => "Orbita non riesce a usare il suo registro, e senza non sposta e non elimina niente: non potrebbe rimettere a posto. Controlla che sul disco ci sia un po’ di spazio, poi riprova.",
    }
    .into()
}

/// Arrivano dal più recente: di ogni voce si può riaccendere solo l'ultimo cambio.
fn visti(cambi: Vec<CambioAvvio>) -> Vec<CambioVisto> {
    let mut gia = HashSet::new();
    cambi
        .into_iter()
        .map(|c| {
            let ultimo = gia.insert(c.etichetta.clone());
            CambioVisto { numero: c.numero, quando: c.quando, nome: c.nome, etichetta: c.etichetta, accesa: c.accesa, riaccendibile: ultimo && !c.accesa }
        })
        .collect()
}

fn tornate(voci: Vec<VoceTornata>) -> Vec<VoceTornataVista> {
    let resta = |r: Ritorno| match r {
        Ritorno::Fatto => None,
        Ritorno::Resta(r) => Some(Resta::chiave(r)),
    };
    voci.into_iter().map(|v| VoceTornataVista { id: v.voce.numero, nome: nome(&v.voce), peso: v.voce.peso, resta: resta(v.esito) }).collect()
}

fn racconta(v: &VoceRegistro) -> VoceVista {
    VoceVista {
        id: v.numero,
        nome: nome(v),
        via: v.via.to_string_lossy().into_owned(),
        tua: v.regola.is_none(),
        app: v.regola.as_deref().and_then(|r| r.strip_prefix("app:")).map(str::to_string),
        peso: v.peso,
        stato: match v.stato {
            Stato::Previsto | Stato::NonSo => "non-so",
            Stato::NelCestino => "nel-cestino",
            Stato::Saltato => "saltato",
            Stato::Rimesso => "rimesso",
            Stato::Elimino => "elimino",
            Stato::Eliminato => "eliminato",
            Stato::Svuotato => "svuotato",
        },
        salto: v.perche.clone().map(|(perche, app)| Perche { perche, app }),
        quando: v.quando,
    }
}

/// Lo stesso nome che aveva nell'elenco di cosa si può togliere.
fn nome(v: &VoceRegistro) -> String {
    let regola = v.regola.as_ref().and_then(|id| tutte_le_regole().regole.iter().find(|r| r.id == *id));
    regola.map(|r| r.titolo(&v.via).unwrap_or_else(|| r.nome.clone())).unwrap_or_else(|| ultimo(&v.via))
}

fn ultimo(via: &Path) -> String {
    via.file_name().unwrap_or(via.as_os_str()).to_string_lossy().into_owned()
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::pulizia::{
        anteprima, elenco,
        comune::{Banco, CestinoDiProva, MB, Scena, ora, prova::cache},
    };
    use orbita_core::app::DaTogliere;
    use std::{fs, sync::Arc};

    /// Il computer di prova, il suo Cestino e un registro che si può riaprire.
    struct Prova {
        fuori: tempfile::TempDir,
        s: Scena,
        cestino: CestinoDiProva,
        c: Cestinaio,
        controllo: Arc<Controllo>,
    }

    impl Prova {
        fn nuova(b: Banco) -> Prova {
            let fuori = tempfile::tempdir().unwrap();
            let radice = pulizia::percorso_vero(fuori.path()).unwrap();
            Prova { s: Scena::nuova(b), cestino: CestinoDiProva::nuovo(radice.join("Cestino")), c: Cestinaio::nuovo(radice.join("dati/registro.db")), fuori, controllo: Arc::default() }
        }

        /// I numeri che la finestra vede per queste cose.
        fn anteprima(&self, scelti: &[&str]) -> (u64, Vec<VoceAnteprima>) {
            let scelti: Vec<u32> = scelti.iter().map(|p| self.s.nodo(p).0).collect();
            let a = anteprima(Some(&self.s.v), self.s.v.analisi().quando, &scelti, &self.s.protetti, &ora(&[]), &Controllo::default()).unwrap().unwrap();
            let voci = a.voci.iter().map(VoceAnteprima::from).collect();
            (self.c.metti(a), voci)
        }

        fn esegui(&self, piano: u64) -> Result<Fatte, String> {
            self.c.esegui(piano, &self.cestino, &self.s.protetti, &|| ora(&[]), &self.controllo, &|_| ())
        }

        fn registro(&self) -> RegistroVisto {
            self.c.registro(&self.cestino, 1).unwrap()
        }

        fn stati(&self) -> Vec<(String, &'static str)> {
            self.registro().operazioni.into_iter().flat_map(|o| o.voci).map(|v| (v.nome, v.stato)).collect()
        }
    }

    #[test]
    fn la_conferma_parla_dello_stesso_piano() {
        let p = Prova::nuova(cache(&["com.una.app", "com.due.app", "com.tre.app"]));
        let (vecchio, _) = p.anteprima(&["{cache}/com.una.app"]);
        let (nuovo, viste) = p.anteprima(&["{cache}/com.due.app", "{cache}/com.tre.app"]);
        // Un'anteprima che non è più sullo schermo non si può eseguire, e nemmeno un numero inventato.
        assert!(p.esegui(vecchio).is_err());
        assert!(p.esegui(nuovo + 1).is_err());
        assert!(p.cestino.dentro().is_empty());

        let fatte = p.esegui(nuovo).unwrap();
        let cosa = |v: &[VoceAnteprima]| v.iter().map(|v| (v.id, v.peso, v.libera, v.salto.is_none())).collect::<Vec<_>>();
        assert_eq!(cosa(&fatte.voci), cosa(&viste), "quello che è successo è quello che si era visto");
        assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["com.due.app", "com.tre.app"]);
        // Una volta sola: due clic non spostano due volte.
        assert!(p.esegui(nuovo).is_err());
        assert_eq!(p.registro().operazioni.len(), 1);
    }

    #[test]
    fn dopo_una_nuova_analisi_o_dieci_minuti_l_anteprima_va_rifatta() {
        let p = Prova::nuova(cache(&["com.una.app"]));
        let (piano, _) = p.anteprima(&["{cache}/com.una.app"]);
        p.c.scade();
        assert!(p.esegui(piano).is_err());
        let (piano, _) = p.anteprima(&["{cache}/com.una.app"]);
        let tardi = || Adesso { quando: ora(&[]).quando + 601, ..ora(&[]) };
        assert!(p.c.esegui(piano, &p.cestino, &p.s.protetti, &tardi, &p.controllo, &|_| ()).is_err());
        assert!(p.cestino.dentro().is_empty());
    }

    #[test]
    fn chiudere_la_finestra_a_meta_non_perde_nulla() {
        let mut p = Prova::nuova(cache(&["com.una.app", "com.due.app", "com.tre.app"]));
        let controllo = p.controllo.clone();
        // Chi guardava se ne va mentre si sposta la prima.
        p.cestino.dopo = Box::new(move |_| controllo.annulla());
        let (piano, _) = p.anteprima(&["{cache}/com.una.app", "{cache}/com.due.app", "{cache}/com.tre.app"]);
        let fatte = p.esegui(piano).unwrap();
        assert_eq!(fatte.voci.iter().map(|v| v.salto.as_ref().map(|s| s.perche.as_str())).collect::<Vec<_>>(), [None, Some("interrotto"), Some("interrotto")]);

        // Orbita si riapre: sa cosa ha spostato, e lo sa rimettere a posto.
        p.c = Cestinaio::nuovo(p.c.registro.dove.clone());
        assert_eq!(p.stati(), [("com.una.app".to_string(), "nel-cestino")]);
        let tornate = p.c.rimetti(fatte.operazione.unwrap(), &p.cestino, &Controllo::default(), 1, &|_| ()).unwrap();
        assert_eq!(tornate.voci.iter().map(|v| (v.nome.as_str(), v.resta)).collect::<Vec<_>>(), [("com.una.app", None)]);
        assert!(p.s.b.via("{cache}/com.una.app/dentro/x").exists() && p.cestino.dentro().is_empty());
        assert_eq!(p.stati(), [("com.una.app".to_string(), "rimesso")]);
    }

    #[test]
    fn senza_registro_non_si_sposta_niente() {
        let p = Prova::nuova(cache(&["com.una.app"]));
        // Al posto della cartella dei dati c'è un file.
        fs::write(p.fuori.path().join("dati"), "x").unwrap();
        let (piano, _) = p.anteprima(&["{cache}/com.una.app"]);
        assert!(p.esegui(piano).unwrap_err().contains("registro"));
        assert!(p.cestino.dentro().is_empty());
        assert!(p.c.registro(&p.cestino, 1).is_err());
    }

    /// Si rovina mentre Orbita è aperta: lo si dice una volta, e poi si ricomincia. Non deve restare bloccata per sempre.
    #[test]
    fn un_registro_che_si_rovina_non_blocca_orbita() {
        let p = Prova::nuova(cache(&["com.una.app", "com.due.app"]));
        let (piano, _) = p.anteprima(&["{cache}/com.una.app"]);
        p.esegui(piano).unwrap();
        let lungo = fs::metadata(&p.c.registro.dove).unwrap().len() as usize;
        fs::write(&p.c.registro.dove, vec![0xAA; lungo]).unwrap();
        let errore = p.c.registro(&p.cestino, 1).unwrap_err();
        assert!(errore.contains("rovinato") && !errore.contains("spazio"), "{errore}");
        let r = p.registro();
        assert!(r.ricominciato && r.operazioni.is_empty());
        let (piano, _) = p.anteprima(&["{cache}/com.due.app"]);
        p.esegui(piano).unwrap();
        assert_eq!(p.stati(), [("com.due.app".to_string(), "nel-cestino")]);
    }

    #[test]
    fn il_registro_chiama_le_cose_come_l_elenco() {
        let b = cache(&["com.una.app", "Homebrew"]);
        b.file("Progetti/sito/package.json", 5);
        b.file("Progetti/sito/node_modules/a/x", 2 * MB);
        b.file("Movies/viaggio.mov", 2 * MB);
        let p = Prova::nuova(b);
        let e = elenco(&p.s.v, &|_| None);
        let mut nomi: Vec<String> = e.voci.iter().map(|v| v.nome.clone().unwrap_or(e.regole[v.regola].nome.into())).collect();
        let (piano, _) = p.anteprima(&["{cache}/com.una.app", "{cache}/Homebrew", "Progetti/sito/node_modules", "Movies/viaggio.mov"]);
        p.esegui(piano).unwrap();
        let voci = p.registro().operazioni.remove(0).voci;
        let mut scritti: Vec<String> = voci.iter().filter(|v| !v.tua).map(|v| v.nome.clone()).collect();
        nomi.sort();
        scritti.sort();
        assert_eq!(scritti, nomi);
        // Quello che nessuna regola riconosce è dell'utente, e tiene il suo nome.
        let tue: Vec<_> = voci.iter().filter(|v| v.tua).map(|v| (v.nome.as_str(), p.s.b.nome(v.via.as_ref()))).collect();
        assert_eq!(tue, [("viaggio.mov", "Users/io/Movies/viaggio.mov".to_string())]);
    }

    #[test]
    fn di_una_disinstallazione_il_registro_dice_l_app() {
        let p = Prova::nuova(cache(&["com.ditta.prova"]));
        let casa = p.s.b.posti.personale.clone();
        let app = casa.join("Applications/Prova.app");
        fs::create_dir_all(app.join("Contents")).unwrap();
        let d = Arc::new(DaTogliere::nuova(&casa, &app, "com.ditta.prova", &[casa.join("Applications")], &[], &[]).unwrap());
        let piano = orbita_core::app::anteprima(&d, &[0], &p.s.protetti, &ora(&[]), &Controllo::default()).unwrap();
        p.esegui(p.c.metti(piano)).unwrap();
        let voci = p.registro().operazioni.remove(0).voci;
        assert_eq!(voci.iter().map(|v| (v.nome.as_str(), v.app.as_deref(), v.tua)).collect::<Vec<_>>(), [("Prova.app", Some("Prova"), false), ("com.ditta.prova", Some("Prova"), false)]);
    }

    #[test]
    fn eliminando_si_misura_lo_spazio_e_il_resto_del_cestino_non_si_tocca() {
        let p = Prova::nuova(cache(&["com.una.app"]));
        fs::write(p.cestino.dove.join("dell'utente"), "x").unwrap();
        let (piano, _) = p.anteprima(&["{cache}/com.una.app"]);
        let operazione = p.esegui(piano).unwrap().operazione.unwrap();
        let liberi = || Some(if p.cestino.dentro().len() == 2 { 10 * MB } else { 14 * MB });
        let e = p.c.elimina(operazione, &p.cestino, &Controllo::default(), 1, &liberi, &|_| ()).unwrap();
        assert_eq!((e.liberati, e.voci[0].resta), (Some(4 * MB), None));
        assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["dell'utente"]);
        assert_eq!(p.stati(), [("com.una.app".to_string(), "eliminato")]);
        // Non c'è più niente da rimettere, e chiederlo non è un errore.
        assert!(p.c.rimetti(operazione, &p.cestino, &Controllo::default(), 1, &|_| ()).unwrap().voci.is_empty());
    }
}
