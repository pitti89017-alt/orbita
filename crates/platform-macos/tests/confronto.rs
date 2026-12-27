#![cfg(target_os = "macos")]
//! La lettura veloce deve dare gli stessi numeri di quella normale.
use orbita_bench::{Ricetta, genera};
use orbita_core::{Controllo, Progresso, analizza};
use orbita_platform::{Lettore, LettoreNormale, Voce};
use orbita_platform_macos::{LettoreBlocco, mai_scaricare_dal_cloud};
use std::{collections::BTreeMap, ffi::OsString, path::Path};

#[test]
fn stessi_totali_su_una_cartella_generata() {
    let d = tempfile::tempdir().unwrap();
    let atteso = genera(d.path(), Ricetta { file: 3000, seme: 9 }).unwrap();
    let conta = |l: &dyn Lettore| analizza(d.path(), l, 4, &Controllo::default(), &Progresso::default()).unwrap();
    let (veloce, normale) = (conta(&LettoreBlocco), conta(&LettoreNormale));
    assert_eq!(veloce.totale, normale.totale);
    assert_eq!((veloce.totale.file, veloce.totale.logica), (atteso.file, atteso.logica));
    assert_eq!(veloce.illeggibili, 0);
}

fn voci(l: &dyn Lettore, d: &Path) -> BTreeMap<OsString, Voce> {
    let mut m = BTreeMap::new();
    l.leggi(d, &mut |v| {
        m.insert(v.nome.clone(), v);
    })
    .unwrap();
    m
}

#[test]
fn stesse_voci_nelle_cartelle_di_sistema() {
    for d in ["/usr/bin", "/System/Library/CoreServices", "/Applications"] {
        let (a, b) = (voci(&LettoreBlocco, Path::new(d)), voci(&LettoreNormale, Path::new(d)));
        assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "{d}");
        for (n, v) in &a {
            assert_eq!((v.tipo, v.modificata, v.solo_cloud), (b[n].tipo, b[n].modificata, b[n].solo_cloud), "{d}/{n:?}");
        }
    }
}

#[test]
fn macos_accetta_la_regola_sul_cloud() {
    mai_scaricare_dal_cloud().unwrap();
}
