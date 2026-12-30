//! Gli strumenti dei sistemi: niente diario, niente azione, e «fatta» vuol dire che la cosa non c'è più davvero.

mod comune;

use comune::{Banco as Computer, MB, vista_con};
use orbita_core::{
    Guasto, lettore_del_sistema,
    pulizia::{Livello, Sistema},
    strumenti::{Adesso, Azione, Consigliato, Diario, Esito, Lettura, Peso, Provata, Rifiutata, Stato, Strumento, Taccuino, Trovata, backup_dei_telefoni, regola, regole, usa},
};
use orbita_platform::{Lettore, Voce};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    fs, io,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant},
};

const UNO: &str = "simulatore:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131";
const DUE: &str = "simulatore:9E5E88EC-EB36-46F0-B865-8CA93ABA668D";
const TRE: &str = "simulatore:23DE9782-1A7A-4A2E-8DCA-A2A2F420BA48";

fn azione(testo: &str) -> Azione {
    testo.parse().unwrap()
}

fn trovata(testo: &str) -> Trovata {
    Trovata { azione: Some(azione(testo)), nota: None, regola: "simulatore", nome: format!("Il {}", &testo[11..13]), quante: 1, peso: Peso::Esatto(1000), quando: None, segno: "com'era".into() }
}

/// Uno strumento finto. Quello che non è in `com_e` non c'è.
#[derive(Default)]
struct Finto {
    com_e: Mutex<HashMap<String, Adesso>>,
    risponde: HashMap<String, Rifiutata>,
    /// Dice di sì ma non toglie.
    bugiardo: bool,
    /// Quante riletture passano prima che sparisca davvero.
    ritardo: Cell<usize>,
    chieste: Mutex<Vec<String>>,
}

// SAFETY: i test lo usano da un thread solo.
unsafe impl Sync for Finto {}

impl Finto {
    fn con(cose: &[&str]) -> Finto {
        Finto { com_e: Mutex::new(cose.iter().map(|c| (c.to_string(), Adesso::CE("com'era".into()))).collect()), ..Default::default() }
    }

    fn chieste(&self) -> Vec<String> {
        self.chieste.lock().unwrap().clone()
    }
}

impl Strumento for Finto {
    fn guarda(&self) -> Lettura {
        Lettura::NonCe
    }

    fn adesso(&self, a: &Azione) -> Adesso {
        let mut com_e = self.com_e.lock().unwrap();
        if !self.chieste.lock().unwrap().is_empty() && self.ritardo.get() > 0 {
            self.ritardo.set(self.ritardo.get() - 1);
            if self.ritardo.get() == 0 {
                com_e.remove(&a.to_string());
            }
        }
        com_e.get(&a.to_string()).cloned().unwrap_or(Adesso::NonCePiu)
    }

    fn fai(&self, a: &Azione) -> Result<(), Rifiutata> {
        self.chieste.lock().unwrap().push(a.to_string());
        if let Some(no) = self.risponde.get(&a.to_string()) {
            return Err(no.clone());
        }
        if !self.bugiardo && self.ritardo.get() == 0 {
            self.com_e.lock().unwrap().remove(&a.to_string());
        }
        Ok(())
    }
}

/// Come nell'app: uno alla volta. Se è già preso, chi arriva lo dice invece di aspettare per sempre.
struct Preso(Mutex<Diario>);

impl Taccuino for Preso {
    fn con<T>(&self, fai: impl FnOnce(&mut Diario) -> Result<T, Guasto>) -> Result<T, Guasto> {
        fai(&mut self.0.try_lock().expect("il diario è già preso"))
    }
}

struct Banco {
    dove: tempfile::TempDir,
}

impl Banco {
    fn nuovo() -> Banco {
        Banco { dove: tempfile::tempdir().unwrap() }
    }

    fn diario(&self) -> Diario {
        Diario::apri(&self.dove.path().join("strumenti.db")).unwrap()
    }

    fn taccuino(&self) -> Preso {
        Preso(Mutex::new(self.diario()))
    }

    fn usa(&self, scelte: &[Trovata], s: &Finto) -> Vec<Provata> {
        let diario = self.taccuino();
        scelte.iter().map(|t| usa(t, s, &diario, 7, &|| Some(0), Duration::ZERO).unwrap()).collect()
    }

    fn stati(&self) -> Vec<Stato> {
        self.diario().voci().unwrap().iter().map(|v| v.stato).collect()
    }
}

fn esiti(p: &[Provata]) -> Vec<Esito> {
    p.iter().map(|p| p.esito.clone()).collect()
}

#[test]
fn fatta_vuol_dire_che_non_c_e_piu() {
    let b = Banco::nuovo();
    assert_eq!(esiti(&b.usa(&[trovata(UNO)], &Finto::con(&[UNO]))), [Esito::Fatta]);
    // Lo strumento ha detto di sì, ma la cosa è ancora lì.
    let bugiardo = Finto { bugiardo: true, ..Finto::con(&[DUE]) };
    assert_eq!(esiti(&b.usa(&[trovata(DUE)], &bugiardo)), [Esito::Rifiutata(Rifiutata::Resta)]);
    // Ha detto di no, ma la cosa non c'è più.
    let mut storto = Finto { risponde: HashMap::from([(TRE.into(), Rifiutata::Altro("boh".into()))]), ..Finto::con(&[TRE]) };
    storto.ritardo = Cell::new(1);
    assert_eq!(esiti(&b.usa(&[trovata(TRE)], &storto)), [Esito::Fatta]);
    assert_eq!(b.stati(), [Stato::Fatta, Stato::Rifiutata, Stato::Fatta]);
}

#[test]
fn se_sparisce_un_attimo_dopo_si_aspetta() {
    let b = Banco::nuovo();
    let s = Finto { ritardo: Cell::new(3), ..Finto::con(&[UNO]) };
    let r = usa(&trovata(UNO), &s, &b.taccuino(), 1, &|| None, Duration::from_secs(20)).unwrap();
    assert_eq!((r, b.stati()), (Provata { esito: Esito::Fatta, liberati: None }, vec![Stato::Fatta]));
}

#[test]
fn se_e_cambiata_dopo_l_anteprima_non_si_tocca() {
    let b = Banco::nuovo();
    let s = Finto::con(&[UNO, DUE]);
    s.com_e.lock().unwrap().insert(UNO.into(), Adesso::InUso);
    s.com_e.lock().unwrap().insert(DUE.into(), Adesso::NonSiSa);
    let r = b.usa(&[trovata(UNO), trovata(DUE), trovata(TRE)], &s);
    assert_eq!(esiti(&r), [Rifiutata::InUso, Rifiutata::NonRisponde, Rifiutata::Sparita].map(Esito::Rifiutata));
    assert!(s.chieste().is_empty() && b.stati().is_empty());
}

#[test]
fn se_non_e_piu_com_era_non_si_tocca() {
    let b = Banco::nuovo();
    let s = Finto::con(&[UNO, DUE]);
    // Qualcuno le ha dato un nome, o l'ha usata, dopo che l'elenco era già sullo schermo.
    s.com_e.lock().unwrap().insert(UNO.into(), Adesso::CE("un altro nome".into()));
    let r = b.usa(&[trovata(UNO), trovata(DUE)], &s);
    assert_eq!(esiti(&r), [Esito::Rifiutata(Rifiutata::Cambiata), Esito::Fatta]);
    assert_eq!((s.chieste(), b.stati()), (vec![DUE.to_string()], vec![Stato::Fatta]));
}

#[test]
fn mentre_lo_strumento_lavora_il_diario_si_puo_leggere() {
    let b = Banco::nuovo();
    struct Guarda<'a>(Finto, &'a Preso, Mutex<Vec<Stato>>);
    impl Strumento for Guarda<'_> {
        fn guarda(&self) -> Lettura {
            Lettura::NonCe
        }
        fn adesso(&self, a: &Azione) -> Adesso {
            self.0.adesso(a)
        }
        fn fai(&self, a: &Azione) -> Result<(), Rifiutata> {
            *self.2.lock().unwrap() = self.1.con(|d| Ok(d.voci()?.iter().map(|v| v.stato).collect())).unwrap();
            self.0.fai(a)
        }
    }
    let diario = b.taccuino();
    let s = Guarda(Finto::con(&[UNO]), &diario, Mutex::default());
    assert_eq!(usa(&trovata(UNO), &s, &diario, 1, &|| Some(0), Duration::ZERO).unwrap().esito, Esito::Fatta);
    assert_eq!(*s.2.lock().unwrap(), [Stato::Previsto]);
}

#[test]
fn quello_che_si_vede_e_basta_non_si_puo_chiedere() {
    let b = Banco::nuovo();
    let s = Finto::con(&[UNO]);
    let volumi = Trovata { azione: None, regola: "docker-volumi", ..trovata(UNO) };
    assert!(matches!(b.usa(&[volumi], &s)[0].esito, Esito::Rifiutata(_)));
    assert!(s.chieste().is_empty());
}

#[test]
fn una_rifiutata_non_ferma_le_altre() {
    let b = Banco::nuovo();
    let s = Finto { risponde: HashMap::from([(DUE.into(), Rifiutata::Altro("perché no".into()))]), ..Finto::con(&[UNO, DUE, TRE]) };
    let r = b.usa(&[trovata(UNO), trovata(DUE), trovata(TRE)], &s);
    assert_eq!(esiti(&r), [Esito::Fatta, Esito::Rifiutata(Rifiutata::Altro("perché no".into())), Esito::Fatta]);
    // Dalla più recente, con il motivo.
    let v = b.diario().voci().unwrap();
    assert_eq!((v[1].perche.clone(), v[1].quando, v[1].nome.as_str(), v[1].peso), (Some(("altro".into(), "perché no".into())), 7, "Il 9E", Peso::Esatto(1000)));
    assert_eq!(v[1].azione, azione(DUE));
}

#[test]
fn diario_bloccato_non_si_lancia_nulla() {
    let b = Banco::nuovo();
    let diario = b.taccuino();
    let altro = rusqlite::Connection::open(b.dove.path().join("strumenti.db")).unwrap();
    altro.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let s = Finto::con(&[UNO]);
    assert!(usa(&trovata(UNO), &s, &diario, 1, &|| Some(0), Duration::ZERO).is_err());
    assert!(s.chieste().is_empty());
}

#[test]
fn chi_e_lento_resta_in_sospeso() {
    let b = Banco::nuovo();
    let s = Finto { risponde: HashMap::from([(UNO.into(), Rifiutata::Lento)]), ..Finto::con(&[UNO]) };
    assert_eq!(esiti(&b.usa(&[trovata(UNO)], &s)), [Esito::NonSo]);
    assert_eq!(b.stati(), [Stato::Previsto]);
}

#[test]
fn se_si_chiude_a_meta_non_si_dice_che_e_rimasta() {
    let b = Banco::nuovo();
    let s = Finto { risponde: HashMap::from([(UNO.into(), Rifiutata::Altro(String::new()))]), ritardo: Cell::new(0), ..Finto::con(&[UNO]) };
    struct PoiMuto(Finto);
    impl Strumento for PoiMuto {
        fn guarda(&self) -> Lettura {
            Lettura::Spento
        }
        fn adesso(&self, a: &Azione) -> Adesso {
            if self.0.chieste().is_empty() { self.0.adesso(a) } else { Adesso::NonSiSa }
        }
        fn fai(&self, a: &Azione) -> Result<(), Rifiutata> {
            self.0.fai(a)
        }
    }
    let r = usa(&trovata(UNO), &PoiMuto(s), &b.taccuino(), 1, &|| Some(0), Duration::ZERO).unwrap();
    assert_eq!((r.esito, b.stati()), (Esito::NonSo, vec![Stato::Previsto]));
}

#[test]
fn lo_spazio_e_quello_misurato() {
    let b = Banco::nuovo();
    let con = |misure: &'static [u64], pazienza| {
        let (s, i) = (Finto::con(&[UNO]), Cell::new(0));
        let liberi = || {
            let m = misure[i.get().min(misure.len() - 1)];
            i.set(i.get() + 1);
            Some(m)
        };
        usa(&trovata(UNO), &s, &b.taccuino(), 1, &liberi, pazienza).unwrap().liberati
    };
    // Mille promessi, settecento tornati.
    assert_eq!(con(&[5000, 5700], Duration::ZERO), Some(700));
    // Zero è una risposta vera. E se intanto un altro programma ha scritto, non diventa un numero enorme.
    assert_eq!(con(&[5000, 5000], Duration::ZERO), Some(0));
    assert_eq!(con(&[5000, 4000], Duration::ZERO), Some(0));
    // Torna un po' dopo: si aspetta, ma solo finché serve.
    let inizio = Instant::now();
    assert_eq!(con(&[5000, 5000, 5000, 6000], Duration::from_secs(20)), Some(1000));
    assert!(inizio.elapsed() < Duration::from_secs(5));
    let v = b.diario().voci().unwrap();
    assert_eq!(v.iter().map(|v| v.liberati).collect::<Vec<_>>(), [Some(1000), Some(0), Some(0), Some(700)]);
}

#[test]
fn interrotto_a_meta_si_guarda_se_c_e_ancora() {
    let b = Banco::nuovo();
    {
        let mut d = b.diario();
        for cosa in [UNO, DUE, TRE] {
            d.annota(&azione(cosa), &trovata(cosa), 5).unwrap();
        }
    }
    let mut d = b.diario();
    let muto = Cell::new(true);
    let adesso = |a: &Azione| match a.to_string().as_str() {
        UNO => Adesso::NonCePiu,
        DUE => Adesso::CE(String::new()),
        _ if muto.get() => Adesso::NonSiSa,
        _ => Adesso::NonCePiu,
    };
    let mut dopo = |minuti: i64| {
        for v in d.sospese().unwrap() {
            d.chiarisci(&v, adesso(&v.azione), 5 + minuti * 60).unwrap();
        }
        d.voci().unwrap().into_iter().map(|v| (v.stato, v.perche.map(|p| p.0))).collect::<Vec<_>>()
    };
    let interrotta = || (Stato::Rifiutata, Some("interrotta".to_string()));
    // C'è ancora, ma lo strumento potrebbe essere al lavoro: è troppo presto per dire che è rimasta.
    assert_eq!(dopo(1), [(Stato::Previsto, None), (Stato::Previsto, None), (Stato::Fatta, None)]);
    assert_eq!(dopo(16), [(Stato::Previsto, None), interrotta(), (Stato::Fatta, None)]);
    // Quando lo strumento torna a rispondere, si chiarisce anche l'ultima.
    muto.set(false);
    assert_eq!(dopo(16), [(Stato::Fatta, None), interrotta(), (Stato::Fatta, None)]);
}

#[test]
fn un_diario_che_non_si_capisce_si_mette_da_parte() {
    let b = Banco::nuovo();
    let dove = b.dove.path().join("strumenti.db");
    fs::write(&dove, "non sono un diario").unwrap();
    assert!(b.diario().ricominciato());
    assert!(!b.diario().ricominciato());
    assert!(Diario::ricomincia(&dove).unwrap().ricominciato());
    // Quello di una Orbita più nuova non si tocca.
    rusqlite::Connection::open(&dove).unwrap().pragma_update(None, "user_version", 9).unwrap();
    assert!(matches!(Diario::apri(&dove), Err(Guasto::VersioneNuova(9))));
}

#[test]
fn ogni_azione_ha_la_sua_regola_e_la_sua_fonte() {
    let tutte = regole();
    assert_eq!(tutte.iter().map(|r| r.id.as_str()).collect::<HashSet<_>>().len(), tutte.len());
    for r in tutte {
        assert!(r.fonte.starts_with("https://") && !r.nome.is_empty() && r.se_tolgo.ends_with('.') && r.perche.ends_with('.'), "{}", r.id);
        // In rosso non si consiglia di togliere, e in verde non c'è da pensarci.
        match r.livello {
            Livello::Verde => assert_eq!(r.consiglio, Consigliato::Togli, "{}", r.id),
            Livello::Rosso => assert_eq!(r.consiglio, Consigliato::Tieni, "{}", r.id),
            Livello::Giallo => {}
            Livello::Bloccato => panic!("{}", r.id),
        }
    }
    // Quelle che gli strumenti nominano ci sono tutte, e quelle che si vedono e basta sono rosse.
    for (id, rossa) in [
        ("docker-cache", false), ("docker-immagine", false), ("docker-immagine-tua", false), ("docker-contenitori", true), ("docker-volumi", true),
        ("simulatore", false), ("simulatore-rotto", false), ("sistema-simulato", false), ("backup-telefoni", true),
    ] {
        assert_eq!(regola(id).unwrap_or_else(|| panic!("{id}")).livello == Livello::Rosso, rossa, "{id}");
    }
}

/// macOS non lascia guardare in questa cartella.
struct Chiuso(&'static str);

impl Lettore for Chiuso {
    fn nome(&self) -> &'static str {
        "chiuso"
    }

    fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
        if cartella.ends_with(self.0) { Err(io::ErrorKind::PermissionDenied.into()) } else { lettore_del_sistema().leggi(cartella, per_ogni) }
    }
}

#[test]
fn i_backup_del_telefono_si_vedono_e_basta() {
    let c = Computer::nuovo(Sistema::Macos);
    let guarda = |c: &Computer, chiusa| backup_dei_telefoni(&vista_con(c, 0, &Chiuso(chiusa)), &c.posti);
    assert_eq!(guarda(&c, "nessuna"), None);
    fs::create_dir_all(c.via("Library/Application Support/MobileSync/Backup")).unwrap();
    assert_eq!(guarda(&c, "nessuna"), None, "la cartella c'è, ma è vuota");
    for telefono in ["00008030-001A", "00008110-000B"] {
        c.file(&format!("Library/Application Support/MobileSync/Backup/{telefono}/Manifest.db"), 2 * MB);
    }
    let r = guarda(&c, "nessuna").unwrap();
    assert!(matches!(r.peso, Peso::Esatto(p) if (4 * MB..5 * MB).contains(&p)), "{r:?}");
    assert_eq!((r.quante, r.regola, r.azione), (2, "backup-telefoni", None));
    // Senza permesso non si sa se ci sono, e non si inventa.
    for chiusa in ["MobileSync", "Backup"] {
        let r = guarda(&c, chiusa).unwrap();
        assert_eq!((r.quante, r.peso), (0, Peso::NonSiSa));
    }
}

#[test]
fn il_diario_ricorda_come_leggere_ogni_peso() {
    let b = Banco::nuovo();
    let mut d = b.diario();
    let pesi = [Peso::Esatto(1), Peso::Almeno(2), Peso::AlMassimo(3), Peso::NonSiSa];
    for peso in pesi {
        d.annota(&azione(UNO), &Trovata { peso, ..trovata(UNO) }, 1).unwrap();
    }
    assert_eq!(d.voci().unwrap().iter().rev().map(|v| v.peso).collect::<Vec<_>>(), pesi);
}
