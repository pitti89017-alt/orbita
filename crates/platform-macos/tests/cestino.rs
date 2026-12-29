//! Il Cestino vero di macOS. Vedi `ORBITA_CESTINO_VERO` nelle prove comuni.
#![cfg(target_os = "macos")]

use orbita_platform::{Cestino, Rifiuto};
use orbita_platform_macos::{CestinoDiSistema, guarda};
use prove::{albero, casa, id, si_puo};
use std::{fs, os::unix::fs::symlink, process::Command};

#[path = "../../platform/tests/comune/cestino.rs"]
mod prove;

#[test]
fn quello_che_l_utente_ha_bloccato_resta() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let via = casa.join("bloccato");
    fs::write(&via, "x").unwrap();
    let blocca = |come: &str| assert!(Command::new("chflags").arg(come).arg(&via).status().unwrap().success());
    blocca("uchg");
    let (chi, prima) = (id(&via), albero(&via));
    let esito = CestinoDiSistema.sposta(&via);
    let dopo = (id(&via), albero(&via));
    blocca("nouchg");
    assert!(matches!(esito, Err(Rifiuto::SenzaPermesso)), "{esito:?}");
    assert_eq!(dopo, (chi, prima));
}

/// La cartella di prima è diventata un collegamento: da lì si finirebbe altrove.
#[test]
fn non_si_rimette_a_posto_passando_da_un_collegamento() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let (qui, altrove) = (casa.join("qui"), casa.join("altrove"));
    fs::create_dir(&qui).unwrap();
    fs::create_dir(&altrove).unwrap();
    fs::write(qui.join("x"), "x").unwrap();
    let dove = CestinoDiSistema.sposta(&qui.join("x")).unwrap();
    fs::remove_dir(&qui).unwrap();
    symlink(&altrove, &qui).unwrap();
    assert!(CestinoDiSistema.rimetti(&dove, &qui.join("x")).is_err());
    assert!(dove.exists() && fs::read_dir(&altrove).unwrap().next().is_none());
    CestinoDiSistema.elimina(&dove).unwrap();
}
