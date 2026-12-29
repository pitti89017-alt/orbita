//! Il Cestino vero di macOS. Vedi `ORBITA_CESTINO_VERO` nelle prove comuni.
#![cfg(target_os = "macos")]

use orbita_platform::{Cestino, Rifiuto};
use orbita_platform_macos::{CestinoDiSistema, guarda, in_uso};
use prove::{albero, casa, id, si_puo};
use std::{
    fs::{self, File, OpenOptions},
    os::unix::fs::{OpenOptionsExt, symlink},
    path::Path,
    process::{Child, Command},
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

#[path = "../../platform/tests/comune/cestino.rs"]
mod prove;

#[test]
fn quello_che_l_utente_ha_bloccato_resta() {
    let Some(_solo) = si_puo() else { return };
    let _altre = da_sola();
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

/// Le prove che avviano programmi vanno una alla volta: uno che sta nascendo può avere in mano per un attimo i file aperti di chi lo avvia.
static PROGRAMMI: Mutex<()> = Mutex::new(());

fn da_sola() -> MutexGuard<'static, ()> {
    PROGRAMMI.lock().unwrap_or_else(|e| e.into_inner())
}

/// Un altro programma che tiene aperto questo file.
struct Altro(Child);

impl Altro {
    fn con(f: File) -> Altro {
        Altro(Command::new("sleep").arg("60").stdin(f).spawn().unwrap())
    }
}

impl Drop for Altro {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn si_vede_se_un_altro_programma_tiene_aperto_un_file() {
    let _altre = da_sola();
    let (_d, casa) = casa();
    let (cartella, file) = (casa.join("cartella"), casa.join("cartella/sotto/x"));
    fs::create_dir_all(cartella.join("sotto")).unwrap();
    fs::write(&file, "x").unwrap();
    let vera = |v: &Path| guarda(v).unwrap().unwrap().via;
    let usate = || [&file, &cartella].map(|v| in_uso(&vera(v)).unwrap());
    // Un file appena creato può aprirlo per un attimo anche chi lo controlla, come un antivirus: il «no» può farsi aspettare, il «sì» mai.
    let libere = || {
        let da = Instant::now();
        while usate() != [false, false] {
            assert!(da.elapsed() < Duration::from_secs(3), "risultano in uso: {:?}", usate());
            std::thread::sleep(Duration::from_millis(50));
        }
    };

    // Aperto da noi, o da chi vuole solo sapere se cambia, o la cartella e non il file: non conta.
    let _mio = File::open(&file).unwrap();
    let _guarda = Altro::con(OpenOptions::new().read(true).custom_flags(libc::O_EVTONLY).open(&file).unwrap());
    let _finder = Altro::con(File::open(cartella.join("sotto")).unwrap());
    libere();

    let altro = Altro::con(File::open(&file).unwrap());
    let da = Instant::now();
    assert_eq!(usate(), [true, true]);
    fs::write(casa.join("cartella2"), "x").unwrap();
    assert!(!in_uso(&vera(&casa.join("cartella2"))).unwrap());
    println!("file aperti: tre domande in {:?}", da.elapsed());
    drop(altro);
    libere();
}

#[test]
fn un_programma_in_funzione_non_si_toglie() {
    let _altre = da_sola();
    let (_d, casa) = casa();
    let suo = casa.join("programma");
    fs::copy("/bin/sleep", &suo).unwrap();
    let _altro = Altro(Command::new(&suo).arg("60").spawn().unwrap());
    // Il programma parte quando il sistema ha finito di controllarlo.
    std::thread::sleep(Duration::from_secs(1));
    assert!(in_uso(&guarda(&casa).unwrap().unwrap().via).unwrap());
}

#[test]
fn quello_che_un_programma_sta_usando_resta() {
    let Some(_solo) = si_puo() else { return };
    let _altre = da_sola();
    let (_d, casa) = casa();
    let via = casa.join("cartella");
    fs::create_dir(&via).unwrap();
    fs::write(via.join("x"), "x").unwrap();
    let altro = Altro::con(File::open(via.join("x")).unwrap());
    let esito = CestinoDiSistema.sposta(&via);
    assert!(matches!(esito, Err(Rifiuto::InUso)), "{esito:?}");
    assert!(via.join("x").exists());
    drop(altro);

    let dove = CestinoDiSistema.sposta(&via).unwrap();
    let altro = Altro::con(File::open(dove.join("x")).unwrap());
    let esito = CestinoDiSistema.elimina(&dove);
    assert!(matches!(esito, Err(Rifiuto::InUso)), "{esito:?}");
    assert!(dove.join("x").exists());
    drop(altro);
    CestinoDiSistema.elimina(&dove).unwrap();
}
