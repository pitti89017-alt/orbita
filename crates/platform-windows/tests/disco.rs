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
