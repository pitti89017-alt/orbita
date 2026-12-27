use orbita_platform::{Lettore, LettoreNormale, Tipo, Voce};
use std::{collections::BTreeMap, fs, path::Path};

fn leggi(cartella: &Path) -> BTreeMap<String, Voce> {
    let mut voci = BTreeMap::new();
    LettoreNormale.leggi(cartella, &mut |v| { voci.insert(v.nome.to_string_lossy().into_owned(), v); }).unwrap();
    voci
}

#[test]
fn distingue_file_e_cartelle_e_ne_legge_la_dimensione() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("perché 🪐.txt"), [7u8; 5000]).unwrap();
    fs::create_dir(d.path().join("dentro")).unwrap();
    let v = leggi(d.path());
    assert_eq!(v.len(), 2);
    assert_eq!((v["perché 🪐.txt"].tipo, v["perché 🪐.txt"].logica), (Tipo::File, 5000));
    assert_eq!(v["dentro"].tipo, Tipo::Cartella);
    assert!(!v["perché 🪐.txt"].solo_cloud);
}

#[test]
fn la_data_di_modifica_e_quella_del_file() {
    let d = tempfile::tempdir().unwrap();
    let f = fs::File::create(d.path().join("a")).unwrap();
    f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000)).unwrap();
    assert_eq!(leggi(d.path())["a"].modificata, 1_600_000_000);
}

#[test]
fn una_cartella_che_non_esiste_da_errore() {
    let d = tempfile::tempdir().unwrap();
    assert!(LettoreNormale.leggi(&d.path().join("manca"), &mut |_| panic!()).is_err());
}

#[cfg(unix)]
#[test]
fn i_collegamenti_non_si_seguono() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("vero"), [1u8; 9000]).unwrap();
    std::os::unix::fs::symlink(d.path().join("vero"), d.path().join("finto")).unwrap();
    let v = leggi(d.path());
    assert_eq!(v["finto"].tipo, Tipo::Collegamento);
    assert!(v["finto"].logica < 1000);
}

#[test]
fn due_nomi_dello_stesso_file_hanno_la_stessa_identita() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a"), "ciao").unwrap();
    fs::hard_link(d.path().join("a"), d.path().join("b")).unwrap();
    fs::write(d.path().join("c"), "ciao").unwrap();
    let v = leggi(d.path());
    #[cfg(unix)]
    {
        assert_eq!(v["a"].id, v["b"].id);
        assert_eq!(v["a"].nomi, 2);
        assert_eq!(v["c"].nomi, 1);
    }
    assert!(v["a"].id != v["c"].id || v["a"].id.is_none());
}

#[cfg(unix)]
#[test]
fn un_file_sparso_occupa_meno_di_quanto_dichiara() {
    let d = tempfile::tempdir().unwrap();
    fs::File::create(d.path().join("sparso")).unwrap().set_len(50_000_000).unwrap();
    let v = &leggi(d.path())["sparso"];
    assert_eq!(v.logica, 50_000_000);
    assert!(v.occupata < 1_000_000, "occupa {}", v.occupata);
}

#[cfg(target_os = "linux")]
#[test]
fn un_altro_disco_montato_non_si_attraversa() {
    assert_eq!(leggi(Path::new("/"))["proc"].tipo, Tipo::Collegamento);
}
