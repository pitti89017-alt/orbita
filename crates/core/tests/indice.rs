use orbita_core::{Analisi, Controllo, Dettagli, Disco, FILE_DA_SOLO, Guasto, IdNodo, Indice, Progresso, Ruolo, Volume, analizza, conto};
use orbita_platform::{Lettore, Tipo, Voce};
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
