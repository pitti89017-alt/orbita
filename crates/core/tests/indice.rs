use orbita_core::{Analisi, Cartella, Controllo, Dettagli, Disco, FILE_DA_SOLO, Guasto, IdNodo, Indice, Progresso, Ruolo, Volume, analizza, conto};
use orbita_platform::{IdFile, Lettore, Tipo, Voce};
use std::{
    ffi::OsString,
    fs, io,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

/// Un disco finto con `cartelle` cartelle e anche nomi che non sono testo valido.
struct Tante(usize);
impl Lettore for Tante {
    fn nome(&self) -> &'static str { "tante" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let voce = |nome: OsString, tipo, peso| Voce { nome, tipo, logica: peso, occupata: peso, modificata: -7, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
        if c == Path::new("/dati") {
            (0..self.0).for_each(|i| f(voce(format!("cartella {i}").into(), Tipo::Cartella, 0)));
            f(voce(nome_difficile(), Tipo::File, 3 * FILE_DA_SOLO));
        } else {
            f(voce("dentro.txt".into(), Tipo::File, 1000));
            if c.ends_with("cartella 3") {
                return Err(io::Error::from_raw_os_error(13));
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
fn nome_difficile() -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(b"non \xff\xfe valido\n\xe2\x80\xae.mov".to_vec())
}
#[cfg(windows)]
fn nome_difficile() -> OsString {
    std::os::windows::ffi::OsStringExt::from_wide(&[0x61, 0xD800, 0x202E, 0x62])
}

fn analisi(quando: i64, cartelle: usize) -> Analisi {
    let volume = |nome: &str, usati, ruolo| Volume { nome: nome.into(), punto: "/dati".into(), usati, ruolo };
    let disco = |liberi| Disco::nuovo(500_000_000_000, liberi, volume("Data", 200_000_000_000, Ruolo::Dati), vec![volume("macOS", 15_000_000_000, Ruolo::Sistema)]);
    let e = analizza(Path::new("/dati"), &Tante(cartelle), 4, &Controllo::default(), &Progresso::default()).unwrap();
    let conto = conto(&disco(280_000_000_000), &disco(279_000_000_000), &e.totale, Dettagli { istantanee: Some(2), liberabili: None });
    Analisi { quando, disco: disco(279_000_000_000), conto, albero: e.albero }
}

fn gruppi() -> Vec<(String, u64)> {
    vec![("personale".into(), 120), ("app".into(), 30)]
}

#[test]
fn quello_che_salvo_lo_ritrovo_uguale() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let a = analisi(1_798_470_000, 50);
    {
        let mut i = Indice::apri(&dove).unwrap();
        assert_eq!(i.ultima().unwrap(), None);
        i.salva(&analisi(5, 9), &gruppi()).unwrap();
        i.salva(&a, &gruppi()).unwrap();
    }
    let i = Indice::apri(&dove).unwrap();
    let b = i.ultima().unwrap().unwrap();
    assert_eq!(b, a);
    assert!((0..b.albero.nodi() as u32).any(|n| *b.albero.nodo(IdNodo(n)).unwrap().nome == *nome_difficile()));
    let s = i.storico().unwrap();
    assert_eq!(s.iter().map(|p| p.quando).collect::<Vec<_>>(), [5, 1_798_470_000], "lo storico tiene anche le analisi vecchie");
    assert_eq!((s[1].capienza, s[1].liberi, s[1].scarto), (500_000_000_000, 279_000_000_000, a.conto.scarto));
    assert_eq!(s[1].primi, gruppi());
}

#[cfg(unix)]
#[test]
fn solo_l_utente_puo_leggerlo() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let permessi = || fs::metadata(&dove).unwrap().permissions().mode() & 0o777;
    drop(Indice::apri(&dove).unwrap());
    assert_eq!(permessi(), 0o600);
    fs::set_permissions(&dove, fs::Permissions::from_mode(0o644)).unwrap();
    drop(Indice::apri(&dove).unwrap());
    assert_eq!(permessi(), 0o600);
}

fn messi_da_parte(d: &Path) -> Vec<Vec<u8>> {
    fs::read_dir(d).unwrap().map(|f| f.unwrap()).filter(|f| f.file_name().to_string_lossy().contains("rovinato")).map(|f| fs::read(f.path()).unwrap()).collect()
}

#[test]
fn un_file_rovinato_si_mette_da_parte() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    fs::write(&dove, "questo non è un archivio, ma potrebbe servire").unwrap();
    let mut i = Indice::apri(&dove).unwrap();
    assert_eq!(i.ultima().unwrap(), None);
    i.salva(&analisi(1, 3), &gruppi()).unwrap();
    assert_eq!(messi_da_parte(d.path()), ["questo non è un archivio, ma potrebbe servire".as_bytes()]);
}

#[test]
fn se_i_dati_sono_rovinati_dentro_lo_dice() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    Indice::apri(&dove).unwrap().salva(&analisi(1, 2000), &gruppi()).unwrap();
    let mut byte = fs::read(&dove).unwrap();
    let meta = byte.len() / 2 / 4096 * 4096;
    byte[meta..meta + 8 * 4096].fill(0xAA);
    fs::write(&dove, &byte).unwrap();
    assert!(matches!(Indice::apri(&dove).unwrap().ultima(), Err(Guasto::Rovinato)));
    Indice::metti_da_parte(&dove).unwrap();
    assert_eq!(messi_da_parte(d.path()), [byte]);
    assert_eq!(Indice::apri(&dove).unwrap().ultima().unwrap(), None);
}

#[test]
fn una_versione_piu_nuova_non_si_tocca() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    drop(Indice::apri(&dove).unwrap());
    let db = rusqlite::Connection::open(&dove).unwrap();
    db.pragma_update(None, "user_version", 9).unwrap();
    drop(db);
    let prima = fs::read(&dove).unwrap();
    assert!(matches!(Indice::apri(&dove), Err(Guasto::VersioneNuova(9))));
    assert_eq!(fs::read(&dove).unwrap(), prima);
}

const DOVE: &str = "ORBITA_PROVA_INDICE";

/// Non è una prova: è il programma che `interrotta_a_meta_resta_l_analisi_di_prima` avvia e uccide.
#[test]
#[ignore = "lo avvia un'altra prova"]
fn figlio_che_salva_senza_fermarsi() {
    let Some(dove) = std::env::var_os(DOVE) else { return };
    let mut i = Indice::apri(Path::new(&dove)).unwrap();
    let due = [analisi(100, 3000), analisi(200, 5000)];
    for a in due.iter().cycle() {
        i.salva(a, &gruppi()).unwrap();
    }
}

#[test]
fn interrotta_a_meta_resta_l_analisi_di_prima() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let due = [analisi(100, 3000), analisi(200, 5000)];
    Indice::apri(&dove).unwrap().salva(&due[0], &gruppi()).unwrap();
    for giro in 0..8 {
        let mut figlio = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "figlio_che_salva_senza_fermarsi", "--ignored"])
            .env(DOVE, &dove)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(150 + giro * 13));
        assert!(figlio.try_wait().unwrap().is_none(), "il figlio deve stare ancora salvando");
        figlio.kill().unwrap();
        figlio.wait().unwrap();
        let i = Indice::apri(&dove).unwrap();
        let a = i.ultima().unwrap().unwrap();
        assert!(due.contains(&a), "giro {giro}: un'analisi a metà");
        let ultimo = i.storico().unwrap().pop().unwrap();
        assert_eq!(ultimo.quando, a.quando, "storico e analisi vanno insieme");
    }
    assert!(messi_da_parte(d.path()).is_empty());
}

/// Un disco finto fatto di file con un peso: le cartelle vengono da sé. Quelle in `chiuse` non si lasciano leggere.
struct Finto<'a> {
    file: &'a [(&'a str, u64)],
    chiuse: &'a [&'a str],
}
impl Lettore for Finto<'_> {
    fn nome(&self) -> &'static str { "finto" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        if self.chiuse.iter().any(|x| c == Path::new(x)) {
            return Err(io::Error::from_raw_os_error(13));
        }
        let mut viste = std::collections::BTreeSet::new();
        for (dove, peso) in self.file.iter().copied().chain(self.chiuse.iter().map(|x| (*x, u64::MAX))) {
            let Ok(sotto) = Path::new(dove).strip_prefix(c) else { continue };
            let mut pezzi = sotto.components();
            let Some(primo) = pezzi.next() else { continue };
            let cartella = pezzi.next().is_some() || peso == u64::MAX;
            if viste.insert(primo.as_os_str().to_owned()) {
                let (tipo, peso) = if cartella { (Tipo::Cartella, 0) } else { (Tipo::File, peso) };
                f(Voce { nome: primo.as_os_str().into(), tipo, logica: peso, occupata: peso, modificata: 0, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None });
            }
        }
        Ok(())
    }
}

fn di(quando: i64, file: &[(&str, u64)], chiuse: &[&str]) -> Analisi {
    let volume = |nome: &str, usati, ruolo| Volume { nome: nome.into(), punto: "/dati".into(), usati, ruolo };
    let disco = Disco::nuovo(500_000_000_000, 279_000_000_000, volume("Data", 200_000_000_000, Ruolo::Dati), Vec::new());
    let e = analizza(Path::new("/dati"), &Finto { file, chiuse }, 2, &Controllo::default(), &Progresso::default()).unwrap();
    let conto = conto(&disco, &disco, &e.totale, Dettagli::default());
    Analisi { quando, disco, conto, albero: e.albero }
}

/// Nome, peso e cartelle non lette, in ordine di nome.
fn in_breve(c: &[Cartella]) -> Vec<(String, u64, u32)> {
    let mut v: Vec<_> = c.iter().map(|c| (c.nome.to_string_lossy().into_owned(), c.peso, c.chiuse)).collect();
    v.sort();
    v
}

const MILIONI: u64 = 1_000_000;

#[test]
fn salva_tiene_le_cartelle_di_almeno_20_mb() {
    let d = tempfile::tempdir().unwrap();
    let mut i = Indice::apri(&d.path().join("analisi.db")).unwrap();
    let file = [("/dati/Download/Film/a.mov", 50 * MILIONI), ("/dati/Download/b.zip", 5 * MILIONI), ("/dati/Piccola/c.txt", 2 * MILIONI), ("/dati/Segreta/d.bin", 30 * MILIONI)];
    i.salva(&di(100, &file, &["/dati/Segreta/chiusa"]), &gruppi()).unwrap();
    let c = i.ultime_cartelle().unwrap();
    let atteso = [("/dati", 87, 1), ("Download", 55, 0), ("Film", 50, 0), ("Segreta", 30, 1), ("chiusa", 0, 1)];
    assert_eq!(in_breve(&c), atteso.map(|(n, p, ch)| (n.to_string(), p * MILIONI, ch)), "niente file e niente cartelle piccole; quelle chiuse restano anche se pesano zero");
    assert_eq!(c.iter().filter(|x| !x.letta).map(|x| x.nome.to_string_lossy().into_owned()).collect::<Vec<_>>(), ["chiusa"], "solo lei non è stata letta: chi la contiene sì");
    // Ogni cartella sa dove sta, e chi la contiene viene prima di lei.
    let film = c.iter().position(|x| x.nome == "Film").unwrap();
    let su = c[film].su.unwrap() as usize;
    assert!(su < film && c[su].nome == "Download" && c[c[su].su.unwrap() as usize].su.is_none());
}

#[test]
fn con_l_analisi_di_una_versione_di_prima_non_si_confronta() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    Indice::apri(&dove).unwrap().salva(&di(100, &[("/dati/A/x", 40 * MILIONI)], &[]), &gruppi()).unwrap();
    // Un archivio di prima della 0.6.0: i file con più nomi erano contati in una cartella a caso.
    rusqlite::Connection::open(&dove).unwrap().execute_batch("DROP TABLE storico_cartelle").unwrap();
    let mut i = Indice::apri(&dove).unwrap();
    i.salva(&di(100 + 2 * 86_400, &[("/dati/A/x", 90 * MILIONI)], &[]), &gruppi()).unwrap();
    assert_eq!(i.di_prima().unwrap(), None);
    i.salva(&di(100 + 3 * 86_400, &[("/dati/A/x", 90 * MILIONI)], &[]), &gruppi()).unwrap();
    assert_eq!(i.di_prima().unwrap().unwrap().0, 100 + 2 * 86_400);
}

/// Lo stesso file con un nome in «A» e uno in «B»: quale cartella si legge prima non si sa.
struct DueNomi;
impl Lettore for DueNomi {
    fn nome(&self) -> &'static str { "due nomi" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let voce = |nome: &str, tipo, peso, id, nomi| Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata: 1, id, nomi, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
        if c == Path::new("/dati") {
            ["A", "B"].into_iter().for_each(|n| f(voce(n, Tipo::Cartella, 0, None, 1)));
        } else {
            f(voce("grande.bin", Tipo::File, 40 * MILIONI, Some(IdFile { volume: 1, file: 7 }), 2));
        }
        Ok(())
    }
}

#[test]
fn un_file_con_due_nomi_pesa_in_tutte_e_due_le_cartelle() {
    let d = tempfile::tempdir().unwrap();
    let mut i = Indice::apri(&d.path().join("analisi.db")).unwrap();
    let a = analizza(Path::new("/dati"), &DueNomi, 4, &Controllo::default(), &Progresso::default()).unwrap();
    // Il disco lo occupa una volta sola.
    assert_eq!(a.totale.occupata, 40 * MILIONI);
    let v = di(100, &[], &[]);
    i.salva(&Analisi { albero: a.albero, ..v }, &gruppi()).unwrap();
    let atteso = [("/dati", 80, 0), ("A", 40, 0), ("B", 40, 0)];
    assert_eq!(in_breve(&i.ultime_cartelle().unwrap()), atteso.map(|(n, p, ch)| (n.to_string(), p * MILIONI, ch)));
}

/// L'archivio con una prima analisi, e poi qualcosa che rompe solo le cartelle dello storico.
fn guasto_nelle_cartelle(sql: &str) {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    Indice::apri(&dove).unwrap().salva(&di(100, &[("/dati/A/x", 40 * MILIONI)], &[]), &gruppi()).unwrap();
    rusqlite::Connection::open(&dove).unwrap().execute_batch(sql).unwrap();
    let nuova = di(100 + 2 * 86_400, &[("/dati/A/x", 90 * MILIONI)], &[]);
    Indice::apri(&dove).unwrap().salva(&nuova, &gruppi()).unwrap();
    let i = Indice::apri(&dove).unwrap();
    assert_eq!(i.ultima().unwrap().unwrap(), nuova);
    assert_eq!(i.storico().unwrap().len(), 2);
    assert_eq!(i.di_prima().ok().flatten(), None);
}

#[test]
fn se_la_tabella_delle_cartelle_non_si_puo_creare_l_analisi_si_salva() {
    // Come un disco pieno al primo avvio dopo l'aggiornamento.
    guasto_nelle_cartelle("DROP TABLE storico_cartelle; CREATE INDEX storico_cartelle ON storico (quando)");
}

#[test]
fn un_guasto_scrivendo_le_cartelle_non_perde_l_analisi() {
    guasto_nelle_cartelle("CREATE TRIGGER rotto BEFORE INSERT ON storico_cartelle BEGIN SELECT RAISE(ROLLBACK, 'rotto'); END");
}

#[test]
fn una_pagina_rovinata_nelle_cartelle_non_ferma_le_analisi() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let file = |m| [("/dati/A/x", m * MILIONI)];
    Indice::apri(&dove).unwrap().salva(&di(100, &file(40), &[]), &gruppi()).unwrap();
    let pagina: usize = rusqlite::Connection::open(&dove).unwrap().query_row("SELECT rootpage FROM sqlite_schema WHERE name = 'storico_cartelle'", [], |r| r.get(0)).unwrap();
    let mut byte = fs::read(&dove).unwrap();
    byte[(pagina - 1) * 4096..pagina * 4096].fill(0xAA);
    fs::write(&dove, &byte).unwrap();
    let mut i = Indice::apri(&dove).unwrap();
    for giorno in [2, 4] {
        let nuova = di(100 + giorno * 86_400, &file(90), &[]);
        i.salva(&nuova, &gruppi()).unwrap();
        assert_eq!(i.ultima().unwrap().unwrap(), nuova);
    }
    // Lo storico riparte da solo.
    assert_eq!(i.di_prima().unwrap().unwrap().0, 100 + 2 * 86_400);
}

#[test]
fn un_sommario_rovinato_si_apre_e_si_dice_rovinato() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    Indice::apri(&dove).unwrap().salva(&analisi(1, 3), &gruppi()).unwrap();
    let mut byte = fs::read(&dove).unwrap();
    // L'intestazione resta, l'elenco delle tabelle no: chi apre deve arrivare a metterlo da parte.
    byte[100..2000].fill(0xAA);
    fs::write(&dove, &byte).unwrap();
    assert!(matches!(Indice::apri(&dove).unwrap().ultima(), Err(Guasto::Rovinato)));
}

#[test]
fn un_archivio_di_prima_si_apre_e_non_perde_niente() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let a = di(100, &[("/dati/A/x", 40 * MILIONI)], &[]);
    Indice::apri(&dove).unwrap().salva(&a, &gruppi()).unwrap();
    rusqlite::Connection::open(&dove).unwrap().execute_batch("DROP TABLE storico_cartelle").unwrap();
    let i = Indice::apri(&dove).unwrap();
    assert_eq!(i.ultima().unwrap().unwrap(), a);
    assert_eq!(i.storico().unwrap().len(), 1);
    assert_eq!((i.di_prima().unwrap(), i.ultime_cartelle().unwrap()), (None, Vec::new()));
    // La 0.5.1 deve poterlo ancora leggere: il numero di versione non cambia.
    let v: u32 = rusqlite::Connection::open(&dove).unwrap().pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(v, 1);
}

/// I momenti per cui l'archivio tiene ancora le cartelle.
fn tenuti(dove: &Path) -> Vec<i64> {
    let db = rusqlite::Connection::open(dove).unwrap();
    let mut q = db.prepare("SELECT quando FROM storico WHERE id IN (SELECT punto FROM storico_cartelle) ORDER BY id").unwrap();
    q.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
}

#[test]
fn resta_un_punto_al_giorno_e_al_massimo_30() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("analisi.db");
    let mut i = Indice::apri(&dove).unwrap();
    let file = [("/dati/A/x", 40 * MILIONI)];
    let ora = |giorno: i64, ora: i64| giorno * 86_400 + ora * 3600;
    for q in [ora(100, 8), ora(100, 9), ora(100, 10)] {
        i.salva(&di(q, &file, &[]), &gruppi()).unwrap();
    }
    assert_eq!(tenuti(&dove), [ora(100, 8), ora(100, 10)], "oggi restano la prima e l’ultima");
    i.salva(&di(ora(101, 7), &file, &[]), &gruppi()).unwrap();
    assert_eq!(tenuti(&dove), [ora(100, 10), ora(101, 7)], "di un giorno passato resta l’ultima");
    for g in 102..140 {
        i.salva(&di(ora(g, 7), &file, &[]), &gruppi()).unwrap();
    }
    let t = tenuti(&dove);
    assert_eq!((t.len(), t[0], t[29]), (30, ora(110, 7), ora(139, 7)));
    assert_eq!(i.storico().unwrap().len(), 42, "lo storico dello spazio resta intero");
}

#[test]
fn si_confronta_con_almeno_24_ore_prima() {
    let d = tempfile::tempdir().unwrap();
    let mut i = Indice::apri(&d.path().join("analisi.db")).unwrap();
    let file = [("/dati/A/x", 40 * MILIONI)];
    let ora = |giorno: i64, ora: i64| giorno * 86_400 + ora * 3600;
    let mut con = |q: i64| {
        i.salva(&di(q, &file, &[]), &gruppi()).unwrap();
        i.di_prima().unwrap().map(|p| p.0)
    };
    assert_eq!(con(ora(100, 10)), None, "la prima volta non c’è niente");
    assert_eq!(con(ora(101, 9)), Some(ora(100, 10)), "meno di un giorno: la più vecchia");
    assert_eq!(con(ora(102, 12)), Some(ora(101, 9)), "la più recente di almeno 24 ore prima");
    assert_eq!(con(ora(200, 0)), Some(ora(102, 12)));
    assert_eq!(con(ora(103, 13)), Some(ora(102, 12)), "con l’ora spostata indietro non si sbaglia");
}

/// 100.000 cartelle, ognuna con un file da 30 MB.
struct Grosse;
impl Lettore for Grosse {
    fn nome(&self) -> &'static str { "grosse" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let voce = |nome: OsString, tipo, peso| Voce { nome, tipo, logica: peso, occupata: peso, modificata: 0, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
        if c == Path::new("/dati") {
            (0..100_000).for_each(|i| f(voce(format!("c{i}").into(), Tipo::Cartella, 0)));
        } else {
            f(voce("x".into(), Tipo::File, 30 * MILIONI));
        }
        Ok(())
    }
}

/// Non è una prova ma una misura: `cargo test --release -p orbita-core --test indice misura -- --ignored --nocapture`.
#[test]
#[ignore = "misura"]
fn misura_100_000_cartelle() {
    let d = tempfile::tempdir().unwrap();
    let mut i = Indice::apri(&d.path().join("analisi.db")).unwrap();
    let mut a = analisi(1, 0);
    a.albero = analizza(Path::new("/dati"), &Grosse, 4, &Controllo::default(), &Progresso::default()).unwrap().albero;
    for giro in 0..3 {
        a.quando += 86_400;
        let inizio = std::time::Instant::now();
        i.salva(&a, &gruppi()).unwrap();
        let ci_ha_messo = inizio.elapsed();
        println!("giro {giro}: {} ms, {} cartelle", ci_ha_messo.as_millis(), i.ultime_cartelle().unwrap().len());
        assert!(ci_ha_messo < Duration::from_secs(1));
    }
}
