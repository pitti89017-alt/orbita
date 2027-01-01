//! Lettura veloce delle cartelle su macOS: una richiesta per centinaia di file invece di una per file.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[cfg(target_os = "macos")]
mod aperte;
#[cfg(target_os = "macos")]
mod app;
pub mod avvio;
mod blocco;
#[cfg(target_os = "macos")]
mod cestino;
#[cfg(target_os = "macos")]
mod consumi;
mod dettagli;
mod disco;
#[cfg(target_os = "macos")]
mod identita;
#[cfg(target_os = "macos")]
mod origine;
#[cfg(target_os = "macos")]
mod in_uso;
pub mod installate;
pub mod simulatori;

#[cfg(target_os = "macos")]
pub use aperte::{aperte, installata};
#[cfg(target_os = "macos")]
pub use app::si_puo_sostituire;
#[cfg(target_os = "macos")]
pub use cestino::{CestinoDiSistema, apri_cartella, apri_cestino};
#[cfg(target_os = "macos")]
pub use consumi::{fili, uso};
#[cfg(target_os = "macos")]
pub use dettagli::{cartelle_delle_app, dettagli};
#[cfg(target_os = "macos")]
pub use disco::disco_di_sistema;
#[cfg(target_os = "macos")]
pub use identita::{aggiunto, guarda, sincronizzato, temporanei};
#[cfg(target_os = "macos")]
pub use origine::sito;
#[cfg(target_os = "macos")]
pub use in_uso::in_uso;
#[cfg(target_os = "macos")]
pub use mac::{LettoreBlocco, LettorePreciso, mai_scaricare_dal_cloud};

#[cfg(target_os = "macos")]
mod mac {
    use crate::blocco::{self, interpreta};
    use orbita_platform::{Lettore, LettoreNormale, PrimoErrore, Voce};
    use std::{
        cell::RefCell,
        fs::OpenOptions,
        io,
        os::{fd::AsRawFd, raw::c_int, unix::fs::OpenOptionsExt},
        path::Path,
    };

    /// Usa `getattrlistbulk`. Se il disco non la supporta passa alla lettura normale.
    pub struct LettoreBlocco;

    /// Come [`LettoreBlocco`], ma chiede anche quanto tornerebbe libero togliendo ogni file.
    pub struct LettorePreciso;

    const GRANDEZZA: usize = 128 * 1024;
    thread_local! {
        // Numeri da 64 bit perché macOS allinea ogni voce a 8 byte.
        static SPAZIO: RefCell<Vec<u64>> = RefCell::new(vec![0; GRANDEZZA / 8]);
    }

    impl Lettore for LettoreBlocco {
        fn nome(&self) -> &'static str {
            "a blocchi (getattrlistbulk)"
        }

        fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
            leggi(cartella, blocco::ESTESI, per_ogni)
        }
    }

    impl Lettore for LettorePreciso {
        fn nome(&self) -> &'static str {
            "a blocchi, con lo spazio che torna"
        }

        fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
            leggi(cartella, blocco::ESTESI | blocco::PRIVATA, per_ogni)
        }
    }

    fn leggi(cartella: &Path, estesi: u32, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
        // Sola lettura, e se nel frattempo la cartella è diventata un collegamento non la apre.
        let aperta = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(cartella)?;
        let mut richiesta = libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: blocco::COMUNI,
            volattr: 0,
            dirattr: blocco::DI_CARTELLA,
            fileattr: blocco::DI_FILE,
            forkattr: estesi,
        };
        SPAZIO.with_borrow_mut(|spazio| {
            let mut prima = true;
            let mut negate = PrimoErrore::default();
            loop {
                // SAFETY: il descrittore è aperto, `richiesta` è inizializzata e il sistema scrive al massimo
                // GRANDEZZA byte dentro `spazio`, che è nostro e abbastanza grande.
                let quante = unsafe {
                    libc::getattrlistbulk(aperta.as_raw_fd(), (&raw mut richiesta).cast(), spazio.as_mut_ptr().cast(), GRANDEZZA, libc::FSOPT_ATTR_CMN_EXTENDED.into())
                };
                match quante {
                    0 => return negate.esito(),
                    1.. => {
                        // SAFETY: ogni sequenza di byte è valida, e la zona è tutta inizializzata.
                        let dati = unsafe { std::slice::from_raw_parts(spazio.as_ptr().cast::<u8>(), GRANDEZZA) };
                        interpreta(dati, quante as usize, per_ogni, &mut negate)
                            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "risposta di macOS non riconosciuta"))?;
                    }
                    _ => {
                        let errore = io::Error::last_os_error();
                        return match errore.raw_os_error() {
                            Some(libc::ENOTSUP) if prima => LettoreNormale.leggi(cartella, per_ogni),
                            Some(libc::EINTR) => continue,
                            _ => Err(errore),
                        };
                    }
                }
                prima = false;
            }
        })
    }

    // <sys/resource.h>
    const IOPOL_TYPE_VFS_MATERIALIZE_DATALESS_FILES: c_int = 3;
    const IOPOL_SCOPE_PROCESS: c_int = 0;
    const IOPOL_MATERIALIZE_DATALESS_FILES_OFF: c_int = 1;
    unsafe extern "C" {
        fn setiopolicy_np(tipo: c_int, ambito: c_int, regola: c_int) -> c_int;
    }

    /// Chiede a macOS di non scaricare mai i file di iCloud per conto di questo programma, nemmeno per errore.
    pub fn mai_scaricare_dal_cloud() -> io::Result<()> {
        // SAFETY: la funzione prende solo numeri.
        match unsafe { setiopolicy_np(IOPOL_TYPE_VFS_MATERIALIZE_DATALESS_FILES, IOPOL_SCOPE_PROCESS, IOPOL_MATERIALIZE_DATALESS_FILES_OFF) } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }
}
