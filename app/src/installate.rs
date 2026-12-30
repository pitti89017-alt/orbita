//! La pagina «App»: l'elenco, quanto pesano, e cosa si toglierebbe. La finestra manda solo numeri.

use crate::apri;
use orbita_core::{
    Controllo,
    app::{Cosa, DaTogliere, Installata, anteprima, apri as apri_via, avvia_rimozione, cartelle_app, comando_di_rimozione, da_togliere, disinstallatore, firma, icona, pesa, pesa_via, ultimo_uso},
    pulizia::{Adesso, NientePiano, Piano, Protetti, percorso_vero},
};
use orbita_platform::Lettore;
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Un elenco di prima, o un numero che la finestra non ha avuto.
const VECCHIO: &str = "L’elenco delle app è di prima: va riaperto.";

#[derive(Debug, Serialize)]
pub struct ElencoApp {
    /// Il numero da rimandare con ogni richiesta.
    pub elenco: u64,
    pub sistema: &'static str,
    pub app: Vec<AppRiga>,
}

#[derive(Debug, Serialize)]
pub struct AppRiga {
    pub id: usize,
    pub nome: String,
    pub versione: String,
    pub editore: String,
    /// Windows lo dice subito; sul Mac arriva dopo, con [`Pesata`].
    pub peso: Option<u64>,
}

/// Quello che di un'app si sa solo guardandola.
#[derive(Debug, Clone, Serialize)]
pub struct Pesata {
    pub id: usize,
    pub peso: Option<u64>,
    /// Pesa almeno così: qualcosa non si è potuto leggere.
    pub parziale: bool,
    /// Quando è stata aperta l'ultima volta, in secondi dal 1970.
    pub usata: Option<i64>,
    pub editore: Option<String>,
    /// PNG in base64.
    pub icona: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Scheda {
    pub nome: String,
    pub via: String,
    /// Sul Mac: l'app e quello che ha lasciato, spuntabili.
    pub voci: Vec<SchedaVoce>,
    /// Altre app con lo stesso nome interno: finché ci sono, i file restano.
    pub altre: Vec<String>,
    /// Sul Mac: il programma di rimozione che l'app porta con sé.
    pub disinstallatore: Option<String>,
    /// Su Windows: il comando che verrà avviato.
    pub comando: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SchedaVoce {
    /// Zero è l'app.
    pub n: u32,
    pub cosa: &'static str,
    pub via: String,
    pub peso: u64,
    pub parziale: bool,
    /// Già spuntata.
    pub proposto: bool,
}

/// Dopo il programma di rimozione.
#[derive(Debug, Serialize)]
pub struct Rimasta {
    pub rimossa: bool,
    /// Windows: la cartella di installazione, se c’è ancora.
    pub cartella: Option<String>,
    /// Orbita può spostare nel Cestino quello che è rimasto.
    pub si_puo: bool,
    /// Sul Mac: i numeri delle voci della scheda che ci sono ancora.
    pub restano: Vec<u32>,
}

#[derive(Default)]
struct Visto {
    elenco: u64,
    app: Vec<Installata>,
    /// L'ultima scheda mostrata: l'anteprima parla di quella, anche se intanto sul disco è comparso altro.
    scelta: Option<(usize, Arc<DaTogliere>)>,
}

/// Le app dell'ultimo elenco chiesto.
#[derive(Default)]
pub struct Installate {
    visto: Mutex<Visto>,
    /// Il conto dei pesi in corso.
    pesando: Mutex<Arc<Controllo>>,
}

impl Installate {
    /// Un elenco nuovo: quello di prima non vale più, e il suo conto si ferma.
    pub fn elenco(&self, app: Vec<Installata>) -> ElencoApp {
        self.basta();
        let righe = app.iter().enumerate().map(|(id, a)| AppRiga { id, nome: a.nome.clone(), versione: a.versione.clone(), editore: a.editore.clone(), peso: (a.peso > 0).then_some(a.peso) }).collect();
        let mut visto = apri(&self.visto);
        *visto = Visto { elenco: visto.elenco + 1, app, scelta: None };
        ElencoApp { elenco: visto.elenco, sistema: std::env::consts::OS, app: righe }
    }

    /// Smette di pesare, per lasciare il disco a chi serve.
    pub fn basta(&self) {
        apri(&self.pesando).annulla();
    }

    /// Quella app, e tutte le altre dello stesso elenco.
    fn lei(&self, elenco: u64, id: usize) -> Result<(Installata, Vec<Installata>), String> {
        let visto = apri(&self.visto);
        let lei = visto.app.get(id).filter(|_| visto.elenco == elenco).ok_or(VECCHIO)?;
        Ok((lei.clone(), visto.app.clone()))
    }

    /// Pesa le app una alla volta, e di ognuna dice quello che ha trovato. Si ferma se chi ascolta se ne va.
    pub fn pesa(&self, elenco: u64, personale: &Path, lettore: &dyn Lettore, manda: &dyn Fn(Pesata) -> bool) {
        let controllo = Arc::new(Controllo::default());
        let tutte = {
            let visto = apri(&self.visto);
            if visto.elenco != elenco {
                return;
            }
            std::mem::replace(&mut *apri(&self.pesando), controllo.clone()).annulla();
            visto.app.clone()
        };
        for (id, a) in tutte.iter().enumerate() {
            // Su Windows il peso lo dice il registro, e le altre cose non si sanno.
            if a.rimozione.is_some() || a.peso > 0 {
                continue;
            }
            let (d, _) = da_togliere(personale, a, &tutte);
            let peso = match &d {
                Some(d) => pesa(d, lettore, &controllo),
                None => pesa_via(&a.via, lettore, &controllo),
            };
            let Some(peso) = peso else { return };
            let pesata = Pesata { id, peso: Some(peso.byte), parziale: peso.parziale, usata: ultimo_uso(&a.via), editore: firma(&a.via), icona: icona(&a.via) };
            if !manda(pesata) || !controllo_vivo(&controllo, &self.pesando) {
                return;
            }
        }
    }

    /// Cosa si toglierebbe.
    pub fn scheda(&self, elenco: u64, id: usize, personale: &Path, lettore: &dyn Lettore) -> Result<Scheda, String> {
        let (a, tutte) = self.lei(elenco, id)?;
        let testo = |v: &Path| v.to_string_lossy().into_owned();
        let mut scheda = Scheda { nome: a.nome.clone(), via: testo(&a.via), voci: Vec::new(), altre: Vec::new(), disinstallatore: None, comando: a.rimozione.as_ref().and_then(comando_di_rimozione) };
        if a.rimozione.is_some() {
            return Ok(scheda);
        }
        let (d, altre) = da_togliere(personale, &a, &tutte);
        scheda.altre = altre.iter().map(|v| testo(v)).collect();
        scheda.disinstallatore = disinstallatore(&a.via, &cartelle_app(personale)).map(|v| testo(&v));
        let Some(d) = d.map(Arc::new) else { return Ok(scheda) };
        let voci = std::iter::once((d.app(), Cosa::App)).chain(d.residui().iter().map(|(v, c)| (v.as_path(), *c)));
        scheda.voci = voci.enumerate().map(|(n, (via, cosa))| {
            // Un controllo mai annullato: qui si tratta di poche cartelle.
            let peso = pesa_via(via, lettore, &Controllo::default()).map_or((0, true), |p| (p.byte, p.parziale));
            SchedaVoce { n: n as u32, cosa: cosa.chiave(), via: testo(via), peso: peso.0, parziale: peso.1, proposto: cosa.proposto() }
        }).collect();
        apri(&self.visto).scelta = Some((id, d));
        Ok(scheda)
    }

    /// L'anteprima dell'app con le voci `scelti` della sua scheda. L'app c'è sempre. `None` se è stata annullata.
    pub fn anteprima(&self, elenco: u64, id: usize, scelti: &[u32], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Option<Piano>, String> {
        self.lei(elenco, id)?;
        let d = apri(&self.visto).scelta.as_ref().filter(|(di, _)| *di == id).map(|(_, d)| d.clone()).ok_or(VECCHIO)?;
        let residui: Vec<usize> = scelti.iter().filter(|n| **n > 0).map(|n| *n as usize - 1).collect();
        match anteprima(&d, &residui, protetti, adesso, controllo) {
            Ok(piano) => Ok(Some(piano)),
            Err(NientePiano::Annullato) => Ok(None),
            Err(NientePiano::NumeroInventato) => Err(VECCHIO.into()),
        }
    }

    /// La cartella da far vedere: quella in cui sta l'app del Mac, o quella in cui Windows l'ha installata.
    pub fn cartella(&self, elenco: u64, id: usize) -> Result<PathBuf, String> {
        let (a, _) = self.lei(elenco, id)?;
        let cartella = if a.rimozione.is_some() { Some(a.via.as_path()) } else { a.via.parent() };
        cartella.filter(|c| c.is_dir()).map(Path::to_path_buf).ok_or_else(|| "Di quest’app non si sa la cartella.".into())
    }

    /// Avvia il programma di rimozione: quello di Windows, o quello che l'app del Mac porta con sé.
    pub fn rimozione(&self, elenco: u64, id: usize, personale: &Path) -> Result<(), String> {
        let (a, _) = self.lei(elenco, id)?;
        let esito = match &a.rimozione {
            Some(r) => avvia_rimozione(r),
            None => disinstallatore(&a.via, &cartelle_app(personale)).map_or_else(|| Err(std::io::ErrorKind::NotFound.into()), |p| apri_via(&p)),
        };
        esito.map_err(|e| {
            eprintln!("programma di rimozione non partito: {e}");
            "Il programma di rimozione non è partito.".into()
        })
    }

    /// Dopo il programma di rimozione. `ora` è l'elenco riletto adesso, `programmi` è «AppData\Local\Programs» su Windows.
    pub fn controlla(&self, elenco: u64, id: usize, personale: &Path, ora: &[Installata], programmi: Option<&Path>) -> Result<Rimasta, String> {
        let (a, _) = self.lei(elenco, id)?;
        if a.rimozione.is_none() {
            return Ok(self.controlla_il_mac(id, &a, personale, ora));
        }
        let rimossa = !ora.iter().any(|altra| altra.id.eq_ignore_ascii_case(&a.id));
        // Il nome come lo scrive il disco: nel registro le maiuscole possono essere altre.
        let cartella = percorso_vero(&a.via).ok().filter(|v| !a.via.as_os_str().is_empty() && v.is_dir());
        let d = cartella.as_deref().filter(|_| rimossa).and_then(|c| DaTogliere::rimasta(programmi?, c));
        let si_puo = d.is_some();
        apri(&self.visto).scelta = d.map(|d| (id, Arc::new(d)));
        Ok(Rimasta { rimossa, cartella: cartella.map(|c| c.to_string_lossy().into_owned()), si_puo, restano: Vec::new() })
    }

    /// L'app c'è ancora? Se no, quello che la scheda aveva trovato si può togliere senza di lei.
    fn controlla_il_mac(&self, id: usize, a: &Installata, personale: &Path, ora: &[Installata]) -> Rimasta {
        let rimossa = a.via.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        let (_, altre) = da_togliere(personale, a, ora);
        let mut visto = apri(&self.visto);
        let dopo = visto.scelta.as_ref().filter(|(di, _)| *di == id).and_then(|(_, d)| d.senza_app(&altre));
        let restano: Vec<u32> = dopo.iter().flat_map(|d| d.residui().iter().enumerate()).filter(|(_, (v, _))| v.symlink_metadata().is_ok()).map(|(i, _)| i as u32 + 1).collect();
        if let Some(d) = dopo {
            visto.scelta = Some((id, Arc::new(d)));
        }
        Rimasta { rimossa, cartella: None, si_puo: !restano.is_empty(), restano }
    }
}

/// Il conto è ancora quello che vale: nessuno l'ha fermato o ne ha cominciato un altro.
fn controllo_vivo(mio: &Arc<Controllo>, pesando: &Mutex<Arc<Controllo>>) -> bool {
    Arc::ptr_eq(mio, &apri(pesando)) && !mio.annullato()
}

#[cfg(all(test, unix))]
mod prove {
    use super::*;
    use orbita_core::{app::Rimozione, lettore_del_sistema, pulizia::Posti};
    use std::fs;

    const ID: &str = "com.ditta.prova";

    struct Computer {
        d: tempfile::TempDir,
        casa: PathBuf,
        app: PathBuf,
        protetti: Protetti,
        i: Installate,
    }

    fn scrivi(via: &Path) {
        fs::create_dir_all(via.parent().unwrap()).unwrap();
        fs::write(via, vec![7; 5000]).unwrap();
    }

    fn computer() -> Computer {
        let d = tempfile::tempdir().unwrap();
        let casa = orbita_core::pulizia::percorso_vero(d.path()).unwrap().join("io");
        let app = casa.join("Applications/Prova.app");
        for via in [app.join("Contents/Info.plist"), casa.join("Library/Caches").join(ID).join("x"), casa.join("Library/Application Support").join(ID).join("x")] {
            scrivi(&via);
        }
        let protetti = Protetti::con(&Posti { personale: casa.clone(), ..Default::default() }, &[]);
        Computer { casa, app, protetti, d, i: Installate::default() }
    }

    fn mac(c: &Computer) -> Vec<Installata> {
        vec![Installata { nome: "Prova".into(), id: ID.into(), versione: "2.0".into(), via: c.app.clone(), ..Default::default() }]
    }

    fn adesso() -> Adesso<'static> {
        Adesso { aperte: Some(Vec::new()), ..Adesso::del_sistema() }
    }

    #[test]
    fn la_scheda_e_l_anteprima_parlano_degli_stessi_posti() {
        let c = computer();
        let n = c.i.elenco(mac(&c)).elenco;
        let s = c.i.scheda(n, 0, &c.casa, lettore_del_sistema()).unwrap();
        assert_eq!(s.voci.iter().map(|v| (v.n, v.cosa, v.proposto)).collect::<Vec<_>>(), [(0, "app", true), (1, "dati", false), (2, "cache", true)]);
        assert!(s.voci.iter().all(|v| v.peso > 0 && !v.parziale));
        // Intanto l'app si crea dei registri: l'elenco delle cose non cambia sotto i piedi.
        scrivi(&c.casa.join("Library/Logs").join(ID).join("x"));
        let piano = c.i.anteprima(n, 0, &[2], &c.protetti, &adesso(), &Controllo::default()).unwrap().unwrap();
        assert_eq!(piano.voci.iter().map(|v| v.via.clone()).collect::<Vec<_>>(), [c.app.clone(), c.casa.join("Library/Caches").join(ID)]);
        // Un numero che la scheda non ha mostrato non vale.
        assert!(c.i.anteprima(n, 0, &[3], &c.protetti, &adesso(), &Controllo::default()).is_err());
        assert!(c.i.anteprima(n, 0, &[0, 2], &c.protetti, &adesso(), &Controllo::default()).is_ok(), "l'app c'è sempre, anche se la si dice");
    }

    #[test]
    fn un_elenco_vecchio_o_un_numero_inventato_non_valgono() {
        let c = computer();
        let vecchio = c.i.elenco(mac(&c)).elenco;
        let nuovo = c.i.elenco(mac(&c)).elenco;
        assert!(c.i.scheda(vecchio, 0, &c.casa, lettore_del_sistema()).is_err());
        assert!(c.i.scheda(nuovo, 7, &c.casa, lettore_del_sistema()).is_err());
        // Senza aver guardato la scheda non c'è anteprima.
        assert!(c.i.anteprima(nuovo, 0, &[], &c.protetti, &adesso(), &Controllo::default()).is_err());
        c.i.scheda(nuovo, 0, &c.casa, lettore_del_sistema()).unwrap();
        c.i.elenco(mac(&c));
        assert!(c.i.anteprima(nuovo, 0, &[], &c.protetti, &adesso(), &Controllo::default()).is_err(), "l'elenco è cambiato");
    }

    #[test]
    fn la_pesata_arriva_app_per_app_e_si_puo_fermare() {
        let c = computer();
        let mut due = mac(&c);
        due.push(Installata { nome: "Seconda".into(), ..due[0].clone() });
        let n = c.i.elenco(due).elenco;
        let arrivate = Mutex::new(Vec::new());
        c.i.pesa(n, &c.casa, lettore_del_sistema(), &|p| {
            arrivate.lock().unwrap().push((p.id, p.peso.is_some_and(|b| b >= 15_000)));
            true
        });
        assert_eq!(*arrivate.lock().unwrap(), [(0, true), (1, true)]);
        // Chi non ascolta più, o chiede un elenco nuovo, ferma il conto.
        let quante = Mutex::new(0);
        c.i.pesa(n, &c.casa, lettore_del_sistema(), &|_| {
            *quante.lock().unwrap() += 1;
            c.i.basta();
            true
        });
        assert_eq!(*quante.lock().unwrap(), 1);
    }

    #[test]
    fn su_windows_quello_che_resta_si_propone_solo_se_il_programma_non_c_e_piu() {
        let c = computer();
        let programmi = c.d.path().canonicalize().unwrap().join("io/AppData/Local/Programs");
        let cartella = programmi.join("Prova");
        scrivi(&cartella.join("resto.dat"));
        let app = Installata { nome: "Prova".into(), id: "{chiave}".into(), via: cartella.clone(), peso: 1024, rimozione: Some(Rimozione::Comando("x".into())), ..Default::default() };
        let n = c.i.elenco(vec![app.clone()]).elenco;
        assert_eq!(c.i.elenco(vec![app.clone()]).app[0].peso, Some(1024), "il peso lo dice il registro di Windows");
        let n = n + 1;
        let s = c.i.scheda(n, 0, &c.casa, lettore_del_sistema()).unwrap();
        assert!(s.voci.is_empty());
        // C'è ancora nel registro: non si propone niente.
        let r = c.i.controlla(n, 0, &c.casa, std::slice::from_ref(&app), Some(&programmi)).unwrap();
        assert!(!r.rimossa && !r.si_puo);
        assert!(c.i.anteprima(n, 0, &[], &c.protetti, &adesso(), &Controllo::default()).is_err());
        let r = c.i.controlla(n, 0, &c.casa, &[], Some(&programmi)).unwrap();
        assert!(r.rimossa && r.si_puo, "{r:?}");
        let piano = c.i.anteprima(n, 0, &[], &c.protetti, &adesso(), &Controllo::default()).unwrap().unwrap();
        assert_eq!(piano.voci.iter().map(|v| (v.via.clone(), v.salto.is_none())).collect::<Vec<_>>(), [(cartella.clone(), true)]);
        // Una cartella altrove si può solo guardare.
        let r = c.i.controlla(n, 0, &c.casa, &[], Some(&c.casa)).unwrap();
        assert!(r.rimossa && !r.si_puo && r.cartella.is_some());
    }

    #[test]
    fn sul_mac_dopo_il_programma_di_rimozione_restano_le_sue_cose() {
        let c = computer();
        let n = c.i.elenco(mac(&c)).elenco;
        c.i.scheda(n, 0, &c.casa, lettore_del_sistema()).unwrap();
        // C'è ancora: la scheda resta com'era.
        let r = c.i.controlla(n, 0, &c.casa, &mac(&c), None).unwrap();
        assert!(!r.rimossa && !r.si_puo && r.restano.is_empty(), "{r:?}");
        fs::remove_dir_all(&c.app).unwrap();
        let r = c.i.controlla(n, 0, &c.casa, &[], None).unwrap();
        assert!(r.rimossa && r.si_puo, "{r:?}");
        assert_eq!(r.restano, [1, 2]);
        let piano = c.i.anteprima(n, 0, &[2], &c.protetti, &adesso(), &Controllo::default()).unwrap().unwrap();
        assert_eq!(piano.voci.iter().map(|v| (v.via.clone(), v.salto.is_none())).collect::<Vec<_>>(), [(c.casa.join("Library/Caches").join(ID), true)]);
    }
}
