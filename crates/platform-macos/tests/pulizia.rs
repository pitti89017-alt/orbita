#![cfg(target_os = "macos")]
//! Quello che serve prima di proporre di togliere qualcosa.

use orbita_platform::{Lettore, Voce};
use orbita_platform_macos::{LettoreBlocco, LettorePreciso, aperte, guarda, installata, sincronizzato};
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path, process::Command};

const MB: u64 = 1 << 20;

fn voci(l: &dyn Lettore, d: &Path) -> BTreeMap<OsString, Voce> {
    let mut m = BTreeMap::new();
    l.leggi(d, &mut |v| {
        m.insert(v.nome.clone(), v);
    })
    .unwrap();
    m
}

#[test]
fn lo_spazio_che_torna_non_conta_le_copie() {
    let d = tempfile::tempdir().unwrap();
    let radice = d.path().canonicalize().unwrap();
    let dati: Vec<u8> = (0..8 * MB).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    fs::write(radice.join("unico"), &dati).unwrap();
    fs::write(radice.join("originale"), &dati).unwrap();
    fs::create_dir(radice.join("cartella")).unwrap();
    assert!(Command::new("/bin/cp").arg("-c").arg(radice.join("originale")).arg(radice.join("copia")).status().unwrap().success());

    let v = voci(&LettorePreciso, &radice);
    println!("{:?}", v.values().map(|v| (&v.nome, v.occupata, v.privata, v.clone)).collect::<Vec<_>>());
    assert_eq!(v[&OsString::from("unico")].privata, Some(8 * MB));
    for divisa in ["originale", "copia"] {
        assert!(v[&OsString::from(divisa)].privata.unwrap() < MB, "{divisa}");
        // Guardando il file da solo la risposta è la stessa.
        assert_eq!(guarda(&radice.join(divisa)).unwrap().unwrap().voce.privata, v[&OsString::from(divisa)].privata);
    }
    // Il lettore veloce non lo chiede, e per il resto dicono le stesse cose.
    let veloce = voci(&LettoreBlocco, &radice);
    assert_eq!(veloce.keys().collect::<Vec<_>>(), v.keys().collect::<Vec<_>>());
    assert!(veloce.iter().all(|(n, a)| a.privata.is_none() && (a.occupata, a.clone, a.id, a.tipo) == (v[n].occupata, v[n].clone, v[n].id, v[n].tipo)));
}

#[test]
fn si_vedono_le_app_aperte() {
    let aperte = aperte();
    // Il Finder c'è sempre, anche se nessuno lo ha aperto.
    assert!(aperte.iter().any(|a| a.chi == "com.apple.finder" && !a.nome.is_empty()), "{aperte:?}");
}

#[test]
fn si_sa_se_un_app_c_e() {
    assert!(installata("com.apple.finder"));
    assert!(installata("com.apple.Safari"));
    for no in ["com.orbita.non.esiste", "", "perché 🪐"] {
        assert!(!installata(no), "{no}");
    }
}

/// Su una macchina di prova non c'è iCloud: qui si controlla che la domanda abbia risposta, e che sia no.
#[test]
fn una_cartella_normale_non_e_in_icloud() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("perché 🪐.txt"), "x").unwrap();
    assert!(!sincronizzato(&d.path().join("perché 🪐.txt")).unwrap());
    assert!(!sincronizzato(d.path()).unwrap());
    assert!(sincronizzato(&d.path().join("non c'è")).is_err());
}
