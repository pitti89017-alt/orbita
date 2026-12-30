//! L'analisi del disco: la fa partire, tiene l'ultima buona, la salva, e risponde alla finestra un pezzo alla volta.

use orbita_core::{
    Analisi, ContoVista, Controllo, Disco, Guasto, Indice, LetteMale, Luoghi, Progresso, Punto, Ramo, Vista, analizza, cambiamenti, conto, dettagli_del_disco, lavoratori,
};
use orbita_platform::Lettore;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    io,
    path::PathBuf,
    sync::{Arc, Mutex, atomic::Ordering::Relaxed, mpsc::RecvTimeoutError, mpsc::channel},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::apri;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Situazione {
    pub sistema: &'static str,
    pub nome: String,
    pub capienza: u64,
    pub liberi: u64,
    pub usati: u64,
    pub analisi: Option<AnalisiVista>,
    pub avviso: Option<Avviso>,
}

/// Qualcosa da dire sull'archivio. Il testo lo sceglie la finestra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Avviso {
    /// L'archivio non si capiva: è stato messo da parte e si ricomincia.
    Rovinato,
    /// L'ha scritto una Orbita più nuova: questa non lo tocca e non salva.
    VersioneNuova,
    /// Disco pieno o permessi: l'analisi c'è ma alla chiusura si perde.
    NonSalvata,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalisiVista {
    pub quando: i64,
    pub radice: u32,
    pub capienza: u64,
    pub liberi: u64,
    pub conto: ContoVista,
    pub file: u64,
    pub cartelle: u64,
    pub solo_cloud: u64,
    pub lette_male: LetteMale,
}

/// Quanto si elenca di quello che è cresciuto e di quello che è calato.
const CRESCIUTE: usize = 10;
const CALATE: usize = 5;
/// Quanti giorni di spazio libero si disegnano.
const GIORNI: usize = 90;

/// Cosa è cambiato da un'analisi di prima.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cambiamenti {
    /// Quando è stata fatta l'analisi con cui si confronta.
    pub da: i64,
    /// Prima le cartelle cresciute, poi quelle calate, ognuna dalla differenza più grande.
    pub righe: Vec<CambioVisto>,
    /// Lo spazio libero giorno per giorno, dal più vecchio.
    pub liberi: Vec<(i64, u64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CambioVisto {
    /// Il numero per aprire la cartella: manca se non c'è più.
    pub id: Option<u32>,
    /// Vuota: cambiamenti sparsi per il disco.
    pub via: String,
    pub delta: i64,
    pub peso: u64,
    /// Vero se le cartelle che contiene hanno già le loro righe: questa è quello che resta.
    pub resto: bool,
}

/// L'ultima analisi di ogni giorno.
fn per_giorno(storico: &[Punto]) -> Vec<(i64, u64)> {
    let giorni: BTreeMap<i64, (i64, u64)> = storico.iter().map(|p| (p.quando.div_euclid(86_400), (p.quando, p.liberi))).collect();
    giorni.values().skip(giorni.len().saturating_sub(GIORNI)).copied().collect()
}

/// Quello che si è letto finora. Sono i numeri veri del motore, non una stima.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Avanzamento {
    pub file: u64,
    pub cartelle: u64,
    pub occupata: u64,
    pub illeggibili: u64,
    pub dove: String,
    pub gruppi: Vec<(&'static str, u64)>,
}

#[derive(Default)]
struct Dentro {
    caricata: bool,
    indice: Option<Indice>,
    vista: Option<Arc<Vista>>,
    avviso: Option<Avviso>,
}

pub struct Analista {
    archivio: PathBuf,
    dentro: Mutex<Dentro>,
}

impl Analista {
    pub fn nuovo(archivio: PathBuf) -> Analista {
        Analista { archivio, dentro: Mutex::default() }
    }

    /// Com'è il disco adesso, e l'ultima analisi se c'è. La prima volta la legge dall'archivio.
    pub fn situazione(&self, disco: &Disco, luoghi: &Luoghi) -> Situazione {
        let mut d = apri(&self.dentro);
        if !d.caricata {
            d.caricata = true;
            self.carica(&mut d, luoghi);
        }
        Situazione {
            sistema: std::env::consts::OS,
            nome: disco.volumi()[0].nome.clone(),
            capienza: disco.capienza,
            liberi: disco.liberi,
            usati: disco.usati(),
            analisi: d.vista.as_deref().map(racconta),
            avviso: d.avviso,
        }
    }

    fn carica(&self, d: &mut Dentro, luoghi: &Luoghi) {
        d.indice = None;
        let letta = || -> Result<(Indice, Option<Analisi>, bool), Guasto> {
            if let Some(cartella) = self.archivio.parent() {
                std::fs::create_dir_all(cartella)?;
            }
            let indice = Indice::apri(&self.archivio)?;
            match indice.ultima() {
                Err(Guasto::Rovinato) => {
                    drop(indice);
                    Indice::metti_da_parte(&self.archivio)?;
                    Ok((Indice::apri(&self.archivio)?, None, true))
                }
                letta => {
                    let ricominciato = indice.ricominciato();
                    Ok((indice, letta?, ricominciato))
                }
            }
        };
        match letta() {
            Ok((indice, ultima, rovinato)) => {
                d.indice = Some(indice);
                d.vista = ultima.map(|a| Arc::new(Vista::nuova(a, luoghi)));
                d.avviso = rovinato.then_some(Avviso::Rovinato);
            }
            Err(Guasto::VersioneNuova(_)) => d.avviso = Some(Avviso::VersioneNuova),
            Err(e) => {
                eprintln!("archivio non disponibile: {e:?}");
                d.avviso = Some(Avviso::NonSalvata);
            }
        }
    }

    /// Legge tutto il disco. `None` se è stata annullata: in quel caso resta l'analisi di prima.
    pub fn analizza(
        &self,
        chiedi_disco: &dyn Fn() -> io::Result<Disco>,
        luoghi: &Luoghi,
        lettore: &dyn Lettore,
        controllo: &Controllo,
        avanza: impl Fn(Avanzamento) -> bool + Send + Sync,
    ) -> io::Result<Option<AnalisiVista>> {
        let prima = chiedi_disco()?;
        let progresso = Progresso::nuovo(luoghi);
        let esito = con_avanzamento(|| avanza(a_che_punto(&progresso, &prima)), || analizza(prima.da_leggere(), lettore, lavoratori(), controllo, &progresso))?;
        if esito.annullata {
            return Ok(None);
        }
        let disco = chiedi_disco()?;
        let conto = conto(&prima, &disco, &esito.totale, dettagli_del_disco(&disco));
        let quando = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let vista = Arc::new(Vista::nuova(Analisi { quando, disco, conto, albero: esito.albero }, luoghi));

        let mut d = apri(&self.dentro);
        d.vista = Some(vista.clone());
        d.caricata = true;
        if let Some(indice) = &mut d.indice {
            let salvata = indice.salva(vista.analisi(), &vista.pesi());
            if let Err(e) = &salvata {
                eprintln!("analisi non salvata: {e:?}");
            }
            d.avviso = salvata.is_err().then_some(Avviso::NonSalvata);
        }
        Ok(Some(racconta(&vista)))
    }

    /// La finestra è chiusa: l'analisi resta solo nell'archivio, e si rilegge quando serve.
    /// Se non si è potuta salvare resta in memoria, altrimenti andrebbe persa.
    pub fn riposa(&self) {
        let mut d = apri(&self.dentro);
        if d.indice.is_some() && d.avviso.is_none() {
            // L'archivio resta aperto: un'analisi ancora in corso deve potersi salvare.
            d.vista = None;
            d.caricata = false;
        }
    }

    pub fn vista(&self) -> Option<Arc<Vista>> {
        apri(&self.dentro).vista.clone()
    }

    /// L'analisi fatta in quel momento, se è ancora l'ultima: i numeri delle voci valgono solo per lei.
    fn vista_di(&self, analisi: i64) -> Option<Arc<Vista>> {
        self.vista().filter(|v| v.analisi().quando == analisi)
    }

    pub fn ramo(&self, analisi: i64, id: u32, strati: u32) -> Option<Ramo> {
        self.vista_di(analisi)?.ramo(id, strati)
    }

    pub fn via(&self, analisi: i64, id: u32) -> Option<String> {
        self.vista_di(analisi)?.via(id)
    }

    /// `None` se non c'è niente con cui confrontare: la prima analisi, o una che non si è potuta salvare.
    pub fn cambiamenti(&self, analisi: i64) -> Option<Cambiamenti> {
        let vista = self.vista_di(analisi)?;
        let d = apri(&self.dentro);
        let indice = d.indice.as_ref()?;
        let letto = || -> Result<Option<Cambiamenti>, Guasto> {
            let storico = indice.storico()?;
            if storico.last().is_none_or(|p| p.quando != analisi) {
                return Ok(None);
            }
            let Some((da, prima)) = indice.di_prima()? else { return Ok(None) };
            let (cresciute, calate): (Vec<_>, Vec<_>) = cambiamenti(&prima, &indice.ultime_cartelle()?).into_iter().partition(|c| c.delta > 0);
            let righe = cresciute.into_iter().take(CRESCIUTE).chain(calate.into_iter().take(CALATE)).map(|c| {
                let (id, via) = vista.cartella(&c.via);
                CambioVisto { id, via, delta: c.delta, peso: c.peso, resto: c.resto }
            });
            Ok(Some(Cambiamenti { da, righe: righe.collect(), liberi: per_giorno(&storico) }))
        };
        letto().unwrap_or_else(|e| {
            eprintln!("storico non leggibile: {e:?}");
            None
        })
    }
}

fn racconta(v: &Vista) -> AnalisiVista {
    let a = v.analisi();
    let t = a.albero.nodo(a.albero.radice()).map(|n| n.totali).unwrap_or_default();
    AnalisiVista {
        quando: a.quando,
        radice: v.radice(),
        capienza: a.disco.capienza,
        liberi: a.disco.liberi,
        conto: (&a.conto).into(),
        file: t.file,
        cartelle: t.cartelle,
        solo_cloud: t.solo_cloud,
        lette_male: v.lette_male(),
    }
}

fn a_che_punto(p: &Progresso, disco: &Disco) -> Avanzamento {
    Avanzamento {
        file: p.file.load(Relaxed),
        cartelle: p.cartelle.load(Relaxed),
        occupata: p.occupata.load(Relaxed),
        illeggibili: p.illeggibili.load(Relaxed),
        dove: disco.da_fuori(&p.dove()).to_string_lossy().into_owned(),
        gruppi: p.gruppi().into_iter().map(|(g, peso)| (g.chiave(), peso)).collect(),
    }
}

/// Fa `lavoro` e intanto chiama `avanza` dieci volte al secondo: bastano all'occhio e non pesano sulla finestra.
/// Smette di chiamarla se risponde falso. L'ultima chiamata arriva a lavoro finito.
pub fn con_avanzamento<T>(avanza: impl Fn() -> bool + Send, lavoro: impl FnOnce() -> T) -> T {
    thread::scope(|s| {
        let (fine, finita) = channel::<()>();
        s.spawn(move || {
            while finita.recv_timeout(Duration::from_millis(100)) == Err(RecvTimeoutError::Timeout) {
                if !avanza() {
                    return;
                }
            }
            avanza();
        });
        let esito = lavoro();
        drop(fine);
        esito
    })
}

#[cfg(test)]
mod prove {
    use super::*;
    use orbita_core::{Ruolo, Volume};
    use orbita_platform::{Tipo, Voce};
    use std::{
        path::Path,
        sync::atomic::{AtomicBool, AtomicU64},
        time::Instant,
    };

    const MB: u64 = 1 << 20;

    /// Un disco finto che, se glielo si chiede, si annulla da solo a metà.
    #[derive(Default)]
    struct Finto<'a> {
        pesa: AtomicU64,
        annulla: Option<&'a Controllo>,
    }
    impl Lettore for Finto<'_> {
        fn nome(&self) -> &'static str {
            "finto"
        }
        fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
            let peso = self.pesa.load(Relaxed) * MB;
            let voce = |nome: &str, tipo, peso| Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata: 0, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
            if c.components().count() < 4 {
                f(voce("dentro", Tipo::Cartella, 0));
            }
            f(voce("file.bin", Tipo::File, peso));
            if let Some(c) = self.annulla {
                c.annulla();
            }
            Ok(())
        }
    }

    fn disco() -> io::Result<Disco> {
        Ok(Disco::nuovo(1000 * MB, 400 * MB, Volume { nome: "Prova".into(), punto: "/dati".into(), usati: 600 * MB, ruolo: Ruolo::Dati }, vec![]))
    }

    fn fai(a: &Analista, l: &Finto, c: &Controllo) -> Option<AnalisiVista> {
        a.analizza(&disco, &Luoghi::default(), l, c, |_| true).unwrap()
    }

    fn situazione(a: &Analista) -> Situazione {
        a.situazione(&disco().unwrap(), &Luoghi::default())
    }

    #[test]
    fn annullare_tiene_l_analisi_di_prima() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("dati/analisi.db"));
        assert_eq!(situazione(&a).analisi, None);
        let prima = fai(&a, &Finto { pesa: 10.into(), annulla: None }, &Controllo::default()).unwrap();
        assert_eq!(prima.conto.file, 30 * MB);

        let c = Controllo::default();
        assert_eq!(fai(&a, &Finto { pesa: 99.into(), annulla: Some(&c) }, &c), None);
        assert_eq!(situazione(&a).analisi.as_ref(), Some(&prima));
        assert_eq!(a.ramo(prima.quando, prima.radice, 1).unwrap().nodo.peso, 600 * MB);
        // Anche dopo aver chiuso e riaperto.
        let riaperta = Analista::nuovo(d.path().join("dati/analisi.db"));
        assert_eq!(situazione(&riaperta).analisi, Some(prima));
    }

    /// Dopo un'eliminazione il disco si rilegge mentre la mappa resta aperta: un clic partito prima e arrivato dopo non deve aprire un'altra cartella.
    #[test]
    fn i_numeri_di_un_altra_analisi_non_aprono_niente() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        situazione(&a);
        let fatta = fai(&a, &Finto { pesa: 3.into(), annulla: None }, &Controllo::default()).unwrap();
        let dentro = a.ramo(fatta.quando, fatta.radice, 5).unwrap().nodo.figli[0].id.unwrap();
        assert!(a.ramo(fatta.quando, dentro, 1).is_some());
        assert!(a.ramo(fatta.quando - 1, dentro, 1).is_none());
        let prima = a.via(fatta.quando - 1, dentro);
        assert_eq!(prima, None);
    }

    /// Due analisi: fra l'una e l'altra `dentro/dentro/file.bin` cresce e nasce niente altro.
    fn due_analisi(a: &Analista) -> (AnalisiVista, AnalisiVista) {
        situazione(a);
        let prima = fai(a, &Finto { pesa: 100.into(), annulla: None }, &Controllo::default()).unwrap();
        // Le analisi hanno l'ora vera: perché non siano la stessa serve che passi un secondo.
        thread::sleep(Duration::from_millis(1100));
        let dopo = fai(a, &Finto { pesa: 900.into(), annulla: None }, &Controllo::default()).unwrap();
        (prima, dopo)
    }

    #[test]
    fn dice_cosa_e_cresciuto_dall_analisi_di_prima() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        let (prima, dopo) = due_analisi(&a);
        let c = a.cambiamenti(dopo.quando).unwrap();
        assert_eq!(c.da, prima.quando);
        // Tre file, uno per livello, tutti cresciuti di 800 MB: ognuno si dice alla sua cartella, senza contare due volte.
        assert_eq!(c.righe.iter().map(|r| r.delta).sum::<i64>(), 3 * 800 * MB as i64);
        let in_fondo = c.righe.iter().find(|r| r.via.ends_with("dentro/dentro") || r.via.ends_with("dentro\\dentro")).unwrap();
        assert!(a.ramo(dopo.quando, in_fondo.id.unwrap(), 1).is_some(), "la riga apre la sua cartella");
        assert_eq!(c.liberi.last(), Some(&(dopo.quando, dopo.liberi)));
        assert_eq!(c.liberi.len(), 1, "un punto al giorno");
    }

    #[test]
    fn i_cambiamenti_di_un_altra_analisi_non_ci_sono() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        let (prima, _) = due_analisi(&a);
        assert_eq!(a.cambiamenti(prima.quando), None);
    }

    #[test]
    fn senza_un_punto_di_prima_non_c_e_confronto() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        situazione(&a);
        let prima = fai(&a, &Finto { pesa: 10.into(), annulla: None }, &Controllo::default()).unwrap();
        assert_eq!(a.cambiamenti(prima.quando), None);
    }

    #[test]
    fn un_archivio_rovinato_si_dice_e_si_ricomincia() {
        let d = tempfile::tempdir().unwrap();
        let dove = d.path().join("analisi.db");
        std::fs::write(&dove, "non sono un archivio").unwrap();
        let a = Analista::nuovo(dove.clone());
        let s = situazione(&a);
        assert_eq!((s.analisi, s.avviso), (None, Some(Avviso::Rovinato)));
        fai(&a, &Finto { pesa: 1.into(), annulla: None }, &Controllo::default()).unwrap();
        assert_eq!(situazione(&a).avviso, None, "dopo un'analisi salvata non c'è più niente da dire");
        assert!(situazione(&Analista::nuovo(dove)).analisi.is_some());
    }

    #[test]
    fn se_non_si_puo_salvare_l_analisi_si_vede_lo_stesso() {
        let d = tempfile::tempdir().unwrap();
        // Dove dovrebbe stare l'archivio c'è una cartella.
        std::fs::create_dir(d.path().join("analisi.db")).unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        assert_eq!(situazione(&a).avviso, Some(Avviso::NonSalvata));
        assert!(fai(&a, &Finto { pesa: 1.into(), annulla: None }, &Controllo::default()).is_some());
        let s = situazione(&a);
        assert!(s.analisi.is_some() && s.avviso == Some(Avviso::NonSalvata));
    }

    #[test]
    fn a_riposo_l_analisi_salvata_non_occupa_memoria() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        situazione(&a);
        let fatta = fai(&a, &Finto { pesa: 3.into(), annulla: None }, &Controllo::default()).unwrap();
        let prima = format!("{:?}", a.ramo(fatta.quando, fatta.radice, 5));
        a.riposa();
        assert!(a.vista().is_none());
        // Quando la finestra torna, tutto è come prima, numeri delle voci compresi.
        assert_eq!(situazione(&a).analisi, Some(fatta.clone()));
        assert_eq!(format!("{:?}", a.ramo(fatta.quando, fatta.radice, 5)), prima);
    }

    #[test]
    fn a_riposo_un_analisi_non_salvata_non_si_perde() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("analisi.db")).unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        situazione(&a);
        let fatta = fai(&a, &Finto { pesa: 3.into(), annulla: None }, &Controllo::default());
        a.riposa();
        let s = situazione(&a);
        assert_eq!((s.analisi, s.avviso), (fatta, Some(Avviso::NonSalvata)));
    }

    #[test]
    fn un_analisi_che_finisce_a_riposo_si_salva_lo_stesso() {
        let d = tempfile::tempdir().unwrap();
        let archivio = d.path().join("analisi.db");
        let a = Analista::nuovo(archivio.clone());
        situazione(&a);
        fai(&a, &Finto { pesa: 3.into(), annulla: None }, &Controllo::default()).unwrap();
        a.riposa();
        let nuova = fai(&a, &Finto { pesa: 5.into(), annulla: None }, &Controllo::default());
        assert_eq!(situazione(&a).analisi, nuova);
        assert_eq!(situazione(&Analista::nuovo(archivio)).analisi, nuova);
    }

    #[test]
    fn un_analisi_che_finisce_a_riposo_resta_anche_se_non_si_salva() {
        let d = tempfile::tempdir().unwrap();
        let archivio = d.path().join("analisi.db");
        let a = Analista::nuovo(archivio.clone());
        situazione(&a);
        a.riposa();
        std::fs::write(&archivio, [7; 9000]).unwrap();
        let nuova = fai(&a, &Finto { pesa: 5.into(), annulla: None }, &Controllo::default());
        let s = situazione(&a);
        assert_eq!((s.analisi, s.avviso), (nuova, Some(Avviso::NonSalvata)));
    }

    #[test]
    fn l_avanzamento_finisce_con_i_numeri_veri() {
        let d = tempfile::tempdir().unwrap();
        let a = Analista::nuovo(d.path().join("analisi.db"));
        situazione(&a);
        let visti = Mutex::new(Vec::new());
        let l = Finto { pesa: 5.into(), annulla: None };
        let fine = a.analizza(&disco, &Luoghi::default(), &l, &Controllo::default(), |v| {
            apri(&visti).push(v);
            true
        });
        let (fine, visti) = (fine.unwrap().unwrap(), visti.into_inner().unwrap());
        let ultimo = visti.last().unwrap();
        assert_eq!((ultimo.occupata, ultimo.file), (fine.conto.file, fine.file));
        assert_eq!(ultimo.gruppi.iter().map(|g| g.1).sum::<u64>(), fine.conto.file);
    }

    #[test]
    fn l_avanzamento_smette_se_la_finestra_non_c_e_piu() {
        let chiamate = AtomicU64::new(0);
        let finito = AtomicBool::new(false);
        let inizio = Instant::now();
        con_avanzamento(
            || {
                chiamate.fetch_add(1, Relaxed);
                false
            },
            || {
                thread::sleep(Duration::from_millis(350));
                finito.store(true, Relaxed);
            },
        );
        assert_eq!(chiamate.load(Relaxed), 1);
        assert!(finito.load(Relaxed) && inizio.elapsed() < Duration::from_secs(2));
    }
}
