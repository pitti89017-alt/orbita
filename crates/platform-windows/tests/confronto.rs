#![cfg(windows)]
//! La lettura veloce deve trovare le stesse cose di quella normale, e in più riconoscere gli hard link.
use orbita_bench::{Ricetta, genera};
use orbita_core::{Controllo, Progresso, analizza};
use orbita_platform::{Lettore, LettoreNormale, Tipo, Voce};
use orbita_platform_windows::LettoreBlocco;
use std::{collections::BTreeMap, ffi::OsString, path::Path, process::Command};

fn voci(l: &dyn Lettore, d: &Path) -> BTreeMap<OsString, Voce> {
    let mut m = BTreeMap::new();
    l.leggi(d, &mut |v| {
        m.insert(v.nome.clone(), v);
    })
    .unwrap();
    m
}

#[test]
fn totali_giusti_su_una_cartella_generata() {
    let d = tempfile::tempdir().unwrap();
    let atteso = genera(d.path(), Ricetta { file: 3000, seme: 9 }).unwrap();
    let e = analizza(d.path(), &LettoreBlocco, 4, &Controllo::default(), &Progresso::default()).unwrap();
    assert_eq!((e.totale.file, e.totale.cartelle, e.totale.logica), (atteso.file, atteso.cartelle, atteso.logica));
    assert_eq!(e.illeggibili, 0);
}

#[test]
fn stesse_voci_nelle_cartelle_di_sistema() {
    for d in [r"C:\Windows", r"C:\Program Files"] {
        let (a, b) = (voci(&LettoreBlocco, Path::new(d)), voci(&LettoreNormale, Path::new(d)));
        assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "{d}");
        for (n, v) in &a {
            assert_eq!((v.tipo, v.solo_cloud), (b[n].tipo, b[n].solo_cloud), "{d}\\{n:?}");
        }
    }
}

#[test]
fn una_junction_non_si_segue() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("vera")).unwrap();
    std::fs::write(d.path().join("vera/a"), "ciao").unwrap();
    let ok = Command::new("cmd").args(["/C", "mklink", "/J"]).arg(d.path().join("giro")).arg(d.path()).status().unwrap();
    assert!(ok.success());
    assert_eq!(voci(&LettoreBlocco, d.path())[&OsString::from("giro")].tipo, Tipo::Collegamento);
    let e = analizza(d.path(), &LettoreBlocco, 2, &Controllo::default(), &Progresso::default()).unwrap();
    assert_eq!((e.totale.file, e.totale.cartelle), (1, 1));
}
