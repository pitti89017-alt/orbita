#![cfg(target_os = "macos")]
use orbita_bench::{Ricetta, genera};
use orbita_core::{Controllo, Progresso, analizza};
use orbita_platform::{Lettore, Ruolo, Tipo};
use orbita_platform_macos::{LettoreBlocco, dettagli, disco_di_sistema};
use std::path::{Path, PathBuf};

#[test]
fn la_cartella_personale_si_trova_una_volta_sola() {
    let d = tempfile::Builder::new().prefix("prova").tempdir_in(std::env::home_dir().unwrap()).unwrap();
    let atteso = genera(d.path(), Ricetta { file: 300, seme: 4 }).unwrap();
    let disco = disco_di_sistema().unwrap();
    let dai_dati = disco.da_leggere().join(d.path().strip_prefix("/").unwrap());
    let conta = |p: &Path| analizza(p, &LettoreBlocco, 4, &Controllo::default(), &Progresso::default()).unwrap().totale;
    assert_eq!(conta(d.path()), conta(&dai_dati));
    assert_eq!(conta(&dai_dati).file, atteso.file);
    // Il volume dei dati, visto dal sistema, è un altro disco montato: non ci si entra una seconda volta.
    let mut trovato = None;
    LettoreBlocco.leggi(Path::new("/System/Volumes"), &mut |v| if v.nome == "Data" { trovato = Some(v.tipo) }).unwrap();
    assert_eq!(trovato, Some(Tipo::Collegamento));
}

#[test]
fn i_volumi_non_superano_lo_spazio_usato() {
    let d = disco_di_sistema().unwrap();
    println!("DISCO {d:#?}");
    assert_eq!(d.da_leggere(), PathBuf::from("/System/Volumes/Data"));
    assert!(d.volumi().iter().map(|v| v.usati).sum::<u64>() <= d.usati(), "{d:#?}");
    assert_eq!(d.volumi().iter().filter(|v| v.ruolo == Ruolo::Sistema).count(), 1);
    assert!(d.volumi().iter().all(|v| v.usati > 0), "{d:#?}");
}

#[test]
fn una_copia_del_finder_non_occupa_altro_spazio() {
    const MB: u64 = 1 << 20;
    let d = tempfile::tempdir().unwrap();
    let qui = |n: &str| d.path().join(n);
    let clona = |a: &str, b: &str| assert!(std::process::Command::new("/bin/cp").arg("-c").arg(qui(a)).arg(qui(b)).status().unwrap().success());
    std::fs::write(qui("originale"), vec![7_u8; 8 * MB as usize]).unwrap();
    clona("originale", "copia");
    let conta = || analizza(d.path(), &LettoreBlocco, 2, &Controllo::default(), &Progresso::default()).unwrap().totale;
    let t = conta();
    assert_eq!((t.file, t.logica, t.occupata, t.condivisa), (2, 16 * MB, 8 * MB, 8 * MB));

    // Modificata, la copia non è più uguale: si conta per intero, anche se in parte divide ancora lo spazio.
    use std::io::Write;
    std::fs::OpenOptions::new().write(true).open(qui("copia")).unwrap().write_all(&[9; 4096]).unwrap();
    let t = conta();
    println!("COPIA MODIFICATA {t:?}");
    assert_eq!((t.file, t.condivisa), (2, 0));
}

#[test]
fn i_dettagli_arrivano_dal_sistema() {
    let disco = disco_di_sistema().unwrap();
    let d = dettagli(&disco);
    assert_eq!(orbita_platform_macos::cartelle_delle_app(), [PathBuf::from("/Applications")]);
    println!("DETTAGLI {d:?} liberi {}", disco.liberi);
    assert!(d.istantanee.is_some());
    assert!(d.liberabili.is_some_and(|l| l < disco.usati()));
}
