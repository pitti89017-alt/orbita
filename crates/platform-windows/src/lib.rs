//! Lettura veloce delle cartelle su Windows: una richiesta per centinaia di file.
#![cfg_attr(not(windows), allow(dead_code))]

mod blocco;
#[cfg(windows)]
mod disco;

#[cfg(windows)]
pub use disco::disco_di_sistema;
#[cfg(windows)]
pub use win::LettoreBlocco;

#[cfg(windows)]
mod win {
    use crate::blocco::interpreta;
    use orbita_platform::{Lettore, LettoreNormale, Voce};
    use std::{
        cell::RefCell,
        fs::OpenOptions,
        io,
        os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
        path::Path,
    };
    use windows_sys::Win32::{
        Foundation::{ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, ERROR_NOT_SUPPORTED},
        Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY, FileIdExtdDirectoryInfo, GetFileInformationByHandleEx},
    };

    /// Usa `FileIdExtdDirectoryInfo`. Se il disco non la supporta (per esempio alcune chiavette) passa alla lettura normale.
    pub struct LettoreBlocco;

    const GRANDEZZA: usize = 128 * 1024;
    thread_local! {
        // Numeri da 64 bit perché Windows allinea ogni voce a 8 byte.
        static SPAZIO: RefCell<Vec<u64>> = RefCell::new(vec![0; GRANDEZZA / 8]);
    }

    impl Lettore for LettoreBlocco {
        fn nome(&self) -> &'static str {
            "a blocchi (FileIdExtdDirectoryInfo)"
        }

        fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
            // Permesso di solo elenco. FILE_FLAG_BACKUP_SEMANTICS serve ad aprire una cartella, non dà poteri in più.
            // La libreria standard gestisce da sola i percorsi oltre i 260 caratteri.
            let aperta = OpenOptions::new().access_mode(FILE_LIST_DIRECTORY).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(cartella)?;
            SPAZIO.with_borrow_mut(|spazio| {
                let mut prima = true;
                loop {
                    // SAFETY: la cartella è aperta e il sistema scrive al massimo GRANDEZZA byte dentro `spazio`, che è nostro.
                    let riuscita = unsafe {
                        GetFileInformationByHandleEx(aperta.as_raw_handle(), FileIdExtdDirectoryInfo, spazio.as_mut_ptr().cast(), GRANDEZZA as u32)
                    };
                    if riuscita == 0 {
                        let errore = io::Error::last_os_error();
                        return match errore.raw_os_error().map(|n| n as u32) {
                            Some(ERROR_NO_MORE_FILES) => Ok(()),
                            Some(ERROR_INVALID_PARAMETER | ERROR_NOT_SUPPORTED | ERROR_INVALID_FUNCTION) if prima => LettoreNormale.leggi(cartella, per_ogni),
                            _ => Err(errore),
                        };
                    }
                    // SAFETY: ogni sequenza di byte è valida, e la zona è tutta inizializzata.
                    let dati = unsafe { std::slice::from_raw_parts(spazio.as_ptr().cast::<u8>(), GRANDEZZA) };
                    interpreta(dati, per_ogni).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "risposta di Windows non riconosciuta"))?;
                    prima = false;
                }
            })
        }
    }
}
