//! Quello che la finestra può vedere e far togliere con gli strumenti dei sistemi: Docker, Xcode. Non passa dal Cestino.
//!
//! La finestra manda solo due numeri: quello della lettura che ha mostrato, e quello della riga.

use crate::{apri, archivio::Archivio};
use orbita_core::{
    Guasto,
    pulizia::Livello,
    strumenti::{Adesso, Attrezzo, Azione, Consigliato, Diario, Esito, Lettura, Nota, Peso, Rifiutata, Stato, Taccuino, Trovata, regola, usa},
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Mutex, TryLockError},
    thread,
    time::Duration,
};

#[derive(Debug, Serialize)]
pub struct StrumentiVisti {
    /// Da rimandare insieme al numero della riga. Vale una volta sola, e solo finché non se ne fa un'altra.
    pub lettura: u64,
    pub gruppi: Vec<Gruppo>,
}

/// Quello che ha uno strumento. Quelli che su questo computer non ci sono non compaiono.
#[derive(Debug, Serialize)]
pub struct Gruppo {
    pub chi: &'static str,
    pub stato: &'static str,
    /// Le parole dello strumento, se non risponde.
    pub parole: String,
    pub righe: Vec<RigaVista>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RigaVista {
    pub id: usize,
    pub regola: &'static str,
    /// Cosa toglie il tasto. Manca se si vede e basta.
    pub toglie: Option<&'static str>,
    /// Perché una cosa che di solito si può togliere adesso non si può.
    pub nota: Option<&'static str>,
    pub livello: Livello,
    /// Manca se basta `cosa`.
    pub nome: Option<String>,
    pub cosa: &'static str,
    pub chi: &'static str,
    pub se_tolgo: &'static str,
    pub consiglio: Consigliato,
    pub perche: &'static str,
    /// Quante cose ci sono in questa riga. Zero se non si sa.
    pub quante: u32,
    /// Manca se non si sa.
    pub peso: Option<u64>,
    /// Il peso è il minimo, o il massimo. Manca se è esatto.
    pub stima: Option<&'static str>,
    pub quando: Option<i64>,
}

/// Com'è andata.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Andata {
    pub esito: &'static str,
    /// Perché è rimasta, con le parole dello strumento se ne ha dette.
    pub perche: Option<&'static str>,
    pub parole: String,
    /// I byte liberi in più, misurati. Vuoto se non si sa.
    pub liberati: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct StoriaVista {
    pub ricominciato: bool,
    /// Dalla più recente.
    pub voci: Vec<VoceStoria>,
}

#[derive(Debug, Serialize)]
pub struct VoceStoria {
    pub numero: u64,
    pub quando: i64,
    pub toglie: &'static str,
    pub nome: String,
    pub chi: &'static str,
    pub peso: Option<u64>,
    pub stima: Option<&'static str>,
    pub stato: &'static str,
    pub perche: Option<String>,
    pub parole: String,
    pub liberati: Option<u64>,
}

struct Letta {
    numero: u64,
    /// Ogni riga, con il posto del suo strumento. I backup non ne hanno uno.
    righe: Vec<(Option<usize>, Trovata)>,
}

pub struct Strumenti {
    attrezzi: Vec<Attrezzo>,
    diario: Archivio<Diario>,
    fatte: Mutex<u64>,
    letta: Mutex<Option<Letta>>,
    /// Preso finché uno strumento sta togliendo qualcosa.
    lavoro: Mutex<()>,
}

impl Taccuino for Archivio<Diario> {
    fn con<T>(&self, fai: impl FnOnce(&mut Diario) -> Result<T, Guasto>) -> Result<T, Guasto> {
        Archivio::con(self, fai)
    }
}

impl Strumenti {
    pub fn nuovi(dove: PathBuf, attrezzi: Vec<Attrezzo>) -> Strumenti {
        Strumenti { attrezzi, diario: Archivio::nuovo(dove, Diario::apri, Diario::ricomincia), fatte: Mutex::default(), letta: Mutex::default(), lavoro: Mutex::default() }
    }

    /// Chiede a tutti insieme cosa hanno. Non cambia niente. `backup`: quelli dei telefoni, che vengono dall'analisi.
    pub fn guarda(&self, backup: Option<Trovata>) -> StrumentiVisti {
        let lette: Vec<Lettura> = thread::scope(|s| {
            let fili: Vec<_> = self.attrezzi.iter().map(|a| s.spawn(|| a.strumento.guarda())).collect();
            fili.into_iter().map(|f| f.join().unwrap_or(Lettura::NonRisponde(String::new()))).collect()
        });
        let mut righe: Vec<(Option<usize>, Trovata)> = Vec::new();
        let mut metti = |posto, chi, trovate: Vec<Trovata>| {
            let viste = trovate.iter().enumerate().filter_map(|(i, t)| vista(righe.len() + i, t)).collect();
            righe.extend(trovate.into_iter().map(|t| (posto, t)));
            Gruppo { chi, stato: "letto", parole: String::new(), righe: viste }
        };
        let mut gruppi = Vec::new();
        for (i, letta) in lette.into_iter().enumerate() {
            let chi = self.attrezzi[i].chi;
            let muto = |stato, parole| Gruppo { chi, stato, parole, righe: vec![] };
            match letta {
                Lettura::NonCe => {}
                Lettura::Spento => gruppi.push(muto("spento", String::new())),
                Lettura::NonRisponde(parole) => gruppi.push(muto("non-risponde", parole)),
                Lettura::Fatta(trovate) => gruppi.push(metti(Some(i), chi, trovate)),
            }
        }
        gruppi.extend(backup.map(|b| metti(None, "Finder", vec![b])));
        let mut fatte = apri(&self.fatte);
        *fatte += 1;
        *apri(&self.letta) = Some(Letta { numero: *fatte, righe });
        StrumentiVisti { lettura: *fatte, gruppi }
    }

    /// Toglie una riga dell'ultima lettura mostrata. `liberi` dice quanti byte ha liberi il disco.
    pub fn usa(&self, lettura: u64, riga: usize, quando: i64, liberi: &dyn Fn() -> Option<u64>, pazienza: impl Fn(&Azione) -> Duration) -> Result<Andata, String> {
        let letta = apri(&self.letta).take_if(|l| l.numero == lettura);
        let cosa = letta.and_then(|l| l.righe.into_iter().nth(riga)).and_then(|(posto, t)| Some((&self.attrezzi[posto?], t.azione.clone()?, t)));
        let Some((attrezzo, azione, trovata)) = cosa else {
            return Err("L’elenco è di prima: va riletto, perché intanto qualcosa può essere cambiato. Orbita non ha tolto niente.".into());
        };
        let _mio = apri(&self.lavoro);
        let fatto = usa(&trovata, &*attrezzo.strumento, &self.diario, quando, liberi, pazienza(&azione)).map_err(|e| senza_diario(&e))?;
        let andata = |esito, perche: Option<&Rifiutata>| Andata { esito, perche: perche.map(Rifiutata::chiave), parole: perche.map_or("", Rifiutata::parole).into(), liberati: fatto.liberati };
        Ok(match &fatto.esito {
            Esito::Fatta => andata("tolta", None),
            Esito::Rifiutata(perche) => andata("rimasta", Some(perche)),
            Esito::NonSo => andata("non-so", None),
        })
    }

    /// Vero finché uno strumento sta togliendo qualcosa.
    pub fn al_lavoro(&self) -> bool {
        matches!(self.lavoro.try_lock(), Err(TryLockError::WouldBlock))
    }

    /// Quello che c'è scritto nel diario, subito.
    pub fn storia(&self) -> Result<StoriaVista, String> {
        self.diario.con(|d| Ok(StoriaVista { ricominciato: d.ricominciato(), voci: d.voci()?.into_iter().map(racconta).collect() })).map_err(|e| senza_diario(&e))
    }

    /// Chiede agli strumenti com'è finito quello che era rimasto a metà. Possono metterci: intanto il diario resta libero.
    pub fn chiarisci(&self, quando: i64) -> Result<StoriaVista, String> {
        let adesso = |a: &Azione| self.attrezzi.iter().map(|x| x.strumento.adesso(a)).find(|x| *x != Adesso::NonSiSa).unwrap_or(Adesso::NonSiSa);
        let fai = || {
            // Quella che si sta togliendo in questo momento non è rimasta a metà.
            let sospese = if self.al_lavoro() { vec![] } else { self.diario.con(|d| d.sospese())? };
            for v in sospese {
                let ora = adesso(&v.azione);
                self.diario.con(|d| d.chiarisci(&v, ora, quando))?;
            }
            Ok(())
        };
        fai().map_err(|e| senza_diario(&e))?;
        self.storia()
    }
}

/// Quanto si aspetta che lo spazio torni. Un sistema simulato pesa parecchi giga, e macOS lo smonta con calma.
pub fn pazienza(azione: &Azione) -> Duration {
    Duration::from_secs(if let Azione::SistemaSimulato(_) = azione { 20 } else { 3 })
}

const SENZA_DIARIO: &str = "Orbita non riesce a usare il suo registro, e senza non toglie niente. Controlla che sul disco ci sia un po’ di spazio, poi riprova.";

fn senza_diario(e: &Guasto) -> String {
    eprintln!("registro degli strumenti non disponibile: {e:?}");
    match e {
        Guasto::VersioneNuova(_) => "Il registro l’ha scritto una Orbita più nuova: questa non lo può usare. Aggiorna Orbita e riprova.",
        Guasto::Rovinato => "Il registro di quello che non passa dal Cestino si era rovinato: Orbita l’ha messo da parte e ne ha cominciato uno nuovo. Riprova.",
        _ => SENZA_DIARIO,
    }
    .into()
}

/// Una riga senza la sua regola non si mostra: non si saprebbe dire cosa succede togliendola.
fn vista(id: usize, t: &Trovata) -> Option<RigaVista> {
    let r = regola(t.regola)?;
    Some(RigaVista {
        id,
        regola: &r.id,
        toglie: t.azione.as_ref().map(tipo),
        nota: t.nota.map(|n| match n {
            Nota::Acceso => "acceso",
            Nota::PiuNomi => "piu-nomi",
        }),
        livello: r.livello,
        nome: Some(t.nome.clone()).filter(|n| !n.is_empty()),
        cosa: &r.nome,
        chi: &r.chi,
        se_tolgo: &r.se_tolgo,
        consiglio: r.consiglio,
        perche: &r.perche,
        quante: t.quante,
        peso: t.peso.byte(),
        stima: stima(t.peso),
        quando: t.quando,
    })
}

fn stima(peso: Peso) -> Option<&'static str> {
    match peso {
        Peso::Almeno(_) => Some("almeno"),
        Peso::AlMassimo(_) => Some("fino-a"),
        Peso::Esatto(_) | Peso::NonSiSa => None,
    }
}

fn tipo(a: &Azione) -> &'static str {
    match a {
        Azione::Simulatore(_) => "simulatore",
        Azione::SistemaSimulato(_) => "sistema",
        Azione::ImmagineDocker(..) => "immagine",
        Azione::CacheDocker(_) => "cache",
    }
}

fn racconta(v: orbita_core::strumenti::Fatta) -> VoceStoria {
    let r = regola(&v.regola);
    let (perche, parole) = v.perche.unzip();
    VoceStoria {
        numero: v.numero,
        quando: v.quando,
        toglie: tipo(&v.azione),
        nome: if v.nome.is_empty() { r.map_or(String::new(), |r| r.nome.clone()) } else { v.nome },
        chi: r.map_or("", |r| &r.chi),
        peso: v.peso.byte(),
        stima: stima(v.peso),
        stato: match v.stato {
            Stato::Previsto => "non-so",
            Stato::Fatta => "tolta",
            Stato::Rifiutata => "rimasta",
        },
        perche,
        parole: parole.unwrap_or_default(),
        liberati: v.liberati,
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use orbita_core::strumenti::Strumento;
    use std::sync::{Arc, Barrier};

    const IMMAGINE: &str = "immagine-docker:sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef@uno";

    /// Un Docker finto: una cache, un'immagine e i volumi. Ricorda cosa gli si è chiesto.
    struct Finto {
        lettura: Lettura,
        chieste: Arc<Mutex<Vec<String>>>,
        /// Si ferma qui mentre lavora: la prima volta per dire che ha cominciato, la seconda finché non lo si lascia finire.
        lento: Option<Arc<Barrier>>,
    }

    impl Strumento for Finto {
        fn guarda(&self) -> Lettura {
            self.lettura.clone()
        }

        fn adesso(&self, a: &Azione) -> Adesso {
            if apri(&self.chieste).contains(&a.to_string()) { Adesso::NonCePiu } else { Adesso::CE(String::new()) }
        }

        fn fai(&self, a: &Azione) -> Result<(), Rifiutata> {
            if let Some(b) = &self.lento {
                b.wait();
                b.wait();
            }
            apri(&self.chieste).push(a.to_string());
            Ok(())
        }
    }

    fn trovate() -> Vec<Trovata> {
        let t = |azione: Option<&str>, regola, nome: &str, peso| Trovata { azione: azione.map(|a| a.parse().unwrap()), nota: None, regola, nome: nome.into(), quante: 1, peso, quando: None, segno: String::new() };
        vec![
            t(Some("cache-docker:@uno"), "docker-cache", "", Peso::Almeno(700)),
            t(Some(IMMAGINE), "docker-immagine", "nginx:latest", Peso::AlMassimo(500)),
            t(None, "docker-volumi", "", Peso::NonSiSa),
        ]
    }

    struct Prova {
        _dove: tempfile::TempDir,
        s: Strumenti,
        chieste: Arc<Mutex<Vec<String>>>,
    }

    fn prova(lettura: Lettura) -> Prova {
        prova_con(lettura, None)
    }

    fn prova_con(lettura: Lettura, lento: Option<Arc<Barrier>>) -> Prova {
        let dove = tempfile::tempdir().unwrap();
        let chieste = Arc::default();
        let finto = Finto { lettura, chieste: Arc::clone(&chieste), lento };
        let spento = Finto { lettura: Lettura::Spento, chieste: Arc::default(), lento: None };
        let attrezzi = vec![Attrezzo { chi: "Docker", strumento: Box::new(finto) }, Attrezzo { chi: "Xcode", strumento: Box::new(spento) }];
        Prova { s: Strumenti::nuovi(dove.path().join("dati/strumenti.db"), attrezzi), _dove: dove, chieste }
    }

    impl Prova {
        fn usa(&self, lettura: u64, riga: usize) -> Result<Andata, String> {
            self.s.usa(lettura, riga, 9, &|| Some(0), |_| Duration::ZERO)
        }

        fn chieste(&self) -> Vec<String> {
            apri(&self.chieste).clone()
        }
    }

    #[test]
    fn la_finestra_vede_solo_quello_che_c_e_e_il_rosso_senza_tasto() {
        let p = prova(Lettura::Fatta(trovate()));
        let backup = Trovata { regola: "backup-telefoni", quante: 2, peso: Peso::Esatto(40), ..trovate().remove(2) };
        let v = p.s.guarda(Some(backup));
        assert_eq!(v.gruppi.iter().map(|g| (g.chi, g.stato, g.righe.len())).collect::<Vec<_>>(), [("Docker", "letto", 3), ("Xcode", "spento", 0), ("Finder", "letto", 1)]);
        let righe: Vec<_> = v.gruppi.iter().flat_map(|g| &g.righe).collect();
        assert_eq!(righe.iter().map(|r| (r.id, r.toglie, r.peso, r.stima)).collect::<Vec<_>>(), [
            (0, Some("cache"), Some(700), Some("almeno")),
            (1, Some("immagine"), Some(500), Some("fino-a")),
            (2, None, None, None),
            (3, None, Some(40), None),
        ]);
        assert!(righe.iter().all(|r| (r.livello == Livello::Rosso) == r.toglie.is_none()));
        assert_eq!(righe[1].nome.as_deref(), Some("nginx:latest"));
        // Dove non c'è niente non si mostra niente.
        assert!(prova(Lettura::NonCe).s.guarda(None).gruppi.iter().all(|g| g.chi != "Docker"));
    }

    #[test]
    fn una_lettura_vale_una_volta_sola() {
        let p = prova(Lettura::Fatta(trovate()));
        let vecchia = p.s.guarda(None).lettura;
        let nuova = p.s.guarda(None).lettura;
        for (lettura, riga) in [(vecchia, 1), (nuova + 1, 1), (0, 0)] {
            assert!(p.usa(lettura, riga).is_err());
        }
        assert!(p.chieste().is_empty());
        assert_eq!(p.usa(nuova, 1).unwrap(), Andata { esito: "tolta", perche: None, parole: String::new(), liberati: Some(0) });
        assert_eq!(p.chieste(), [IMMAGINE]);
        // Due clic non chiedono due volte.
        assert!(p.usa(nuova, 1).is_err() && p.usa(nuova, 0).is_err());
        assert_eq!(p.chieste().len(), 1);
    }

    #[test]
    fn chiedere_quello_che_si_vede_e_basta_non_fa_niente() {
        for riga in [2, 3, 4, usize::MAX] {
            let p = prova(Lettura::Fatta(trovate()));
            let backup = Trovata { regola: "backup-telefoni", ..trovate().remove(2) };
            let lettura = p.s.guarda(Some(backup)).lettura;
            assert!(p.usa(lettura, riga).is_err());
            assert!(p.chieste().is_empty() && p.s.storia().unwrap().voci.is_empty());
        }
    }

    #[test]
    fn la_storia_dice_cosa_si_e_tolto() {
        let p = prova(Lettura::Fatta(trovate()));
        for riga in [0, 1] {
            let lettura = p.s.guarda(None).lettura;
            p.usa(lettura, riga).unwrap();
        }
        let voci = p.s.storia().unwrap().voci;
        assert_eq!(
            voci.iter().map(|v| (v.nome.as_str(), v.toglie, v.chi, v.stato, v.peso, v.stima)).collect::<Vec<_>>(),
            [("nginx:latest", "immagine", "Docker", "tolta", Some(500), Some("fino-a")), ("Cache delle compilazioni", "cache", "Docker", "tolta", Some(700), Some("almeno"))]
        );
    }

    #[test]
    fn mentre_docker_lavora_il_registro_si_apre_lo_stesso() {
        let passo = Arc::new(Barrier::new(2));
        let p = prova_con(Lettura::Fatta(trovate()), Some(Arc::clone(&passo)));
        let lettura = p.s.guarda(None).lettura;
        thread::scope(|s| {
            let toglie = s.spawn(|| p.usa(lettura, 1));
            passo.wait();
            let al_lavoro = p.s.al_lavoro();
            let viste = [p.s.storia(), p.s.chiarisci(9 + 3600)].map(|s| s.map(|s| s.voci.iter().map(|v| v.stato).collect::<Vec<_>>()));
            // Prima si lascia finire: un controllo fallito qui sopra lascerebbe il test appeso.
            passo.wait();
            assert_eq!(toglie.join().unwrap().unwrap().esito, "tolta");
            assert!(al_lavoro);
            // Non è rimasta a metà: è in corso. Neanche dopo un'ora si dice che è finita.
            assert_eq!(viste, [Ok(vec!["non-so"]), Ok(vec!["non-so"])]);
        });
        assert!(!p.s.al_lavoro());
        assert_eq!(p.s.storia().unwrap().voci[0].stato, "tolta");
    }

    #[test]
    fn quello_che_era_rimasto_a_meta_si_chiarisce_solo_quando_lo_si_chiede() {
        let p = prova(Lettura::Fatta(trovate()));
        p.s.diario.con(|d| d.annota(&IMMAGINE.parse().unwrap(), &trovate()[1], 9)).unwrap();
        apri(&p.chieste).push(IMMAGINE.into());
        assert_eq!(p.s.storia().unwrap().voci[0].stato, "non-so");
        assert_eq!(p.s.chiarisci(10).unwrap().voci[0].stato, "tolta");
        assert_eq!(p.s.storia().unwrap().voci[0].stato, "tolta");
    }

    #[test]
    fn senza_diario_non_si_toglie_niente() {
        let p = prova(Lettura::Fatta(trovate()));
        // Al posto della cartella dei dati c'è un file.
        std::fs::write(p._dove.path().join("dati"), "x").unwrap();
        let lettura = p.s.guarda(None).lettura;
        assert!(p.usa(lettura, 1).unwrap_err().contains("registro"));
        assert!(p.chieste().is_empty());
    }
}
