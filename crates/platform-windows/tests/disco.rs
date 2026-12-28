#![cfg(windows)]
use orbita_platform::Ruolo;
use orbita_platform_windows::disco_di_sistema;

#[test]
fn un_solo_volume_e_numeri_sensati() {
    let d = disco_di_sistema().unwrap();
    assert_eq!(d.volumi().len(), 1);
    assert_eq!(d.volumi()[0].ruolo, Ruolo::Dati);
    assert!(d.liberi > 0 && d.liberi < d.capienza, "{d:?}");
    assert!(d.da_leggere().join("Windows").is_dir(), "{d:?}");
}

/// Windows comprime così molti file di sistema (CompactOS) e alcuni giochi.
#[test]
fn un_file_compresso_da_windows_pesa_quanto_occupa() {
    use orbita_platform::Lettore;
    const MB: u64 = 1 << 20;
    let d = tempfile::tempdir().unwrap();
    // Testo che si comprime bene, ma non fino a sparire.
    let testo: String = (0..).map(|i: u64| format!("{} riga {i}\n", i.wrapping_mul(0x9E37_79B9_7F4A_7C15))).take(300_000).collect();
    std::fs::write(d.path().join("programma.exe"), &testo[..8 * MB as usize]).unwrap();
    let esito = std::process::Command::new("compact.exe").args(["/c", "/a", "/i", "/exe:lzx"]).arg(d.path().join("programma.exe")).output().unwrap();
    println!("{}", String::from_utf8_lossy(&esito.stdout));
    let mut trovato = None;
    orbita_platform_windows::LettoreBlocco.leggi(d.path(), &mut |v| trovato = Some(v)).unwrap();
    let v = trovato.unwrap();
    println!("COMPRESSO {v:?}");
    assert_eq!(v.logica, 8 * MB);
    // Lo stesso numero che dice Windows, senza i separatori delle migliaia.
    let detto: String = String::from_utf8_lossy(&esito.stdout).chars().filter(|c| !matches!(c, ',' | '.' | '\u{a0}')).collect();
    assert!(v.occupata > 0 && detto.contains(&format!(" {} ", v.occupata)), "{v:?}");
}

#[test]
fn le_cartelle_note_esistono() {
    let (programmi, sistema) = orbita_platform_windows::cartelle_note().unwrap();
    println!("{programmi:?} {sistema:?}");
    assert!(!programmi.is_empty() && programmi.iter().chain(&sistema).all(|c| c.is_dir()));
}
