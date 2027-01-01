//! Lettura veloce delle cartelle su Windows: una richiesta per centinaia di file.
#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(windows)]
mod aperte;
pub mod avvio;
mod blocco;
#[cfg(windows)]
mod cestino;
#[cfg(windows)]
mod disco;
#[cfg(windows)]
mod identita;
#[cfg(windows)]
mod origine;
pub mod installate;
#[cfg(windows)]
mod spento;

#[cfg(windows)]
pub use aperte::aperte;
#[cfg(windows)]
pub use cestino::{CestinoDiSistema, apri_cartella, apri_cestino};
#[cfg(windows)]
pub use disco::{cartelle_note, disco_di_sistema};
#[cfg(windows)]
pub use identita::{cartella_download, cartelle_dei_file, cartelle_utente, guarda, sincronizzato};
#[cfg(windows)]
pub use origine::sito;
#[cfg(windows)]
pub use spento::computer_in_spegnimento;
#[cfg(windows)]
pub use win::{LettoreBlocco, LettorePreciso};

#[cfg(windows)]
mod win {
    use crate::{blocco::interpreta, identita::nomi};
    use orbita_platform::{Lettore, LettoreNormale, Tipo, Voce};
    use std::{
        cell::RefCell,
        fs::OpenOptions,
        io,
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
        path::{Component, Path, Prefix},
    };
    use windows_sys::Win32::{
        Foundation::{ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, ERROR_NOT_SUPPORTED, GetLastError, NO_ERROR, SetLastError},
        Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY, FileIdExtdDirectoryInfo, GetCompressedFileSizeW, GetFileInformationByHandleEx, INVALID_FILE_SIZE,
        },
    };

    /// Usa `FileIdExtdDirectoryInfo`. Se il disco non la supporta (per esempio alcune chiavette) passa alla lettura normale.
    pub struct LettoreBlocco;

    /// Come [`LettoreBlocco`], ma chiede anche quanti nomi ha ogni file: con un altro nome altrove, toglierlo non libera niente.
    /// Windows non lo dice nell'elenco, e serve una domanda per file.
    pub struct LettorePreciso;

    impl Lettore for LettorePreciso {
        fn nome(&self) -> &'static str {
            "a blocchi, con il numero di nomi"
        }

        fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
            LettoreBlocco.leggi(cartella, &mut |mut v| {
                if v.tipo == Tipo::File && !v.solo_cloud {
                    // Se non risponde resta zero, cioè non si sa.
                    v.nomi = nomi(&cartella.join(&v.nome)).unwrap_or(0);
                }
                per_ogni(v);
            })
        }
    }

    const GRANDEZZA: usize = 128 * 1024;
    thread_local! {
        // Numeri da 64 bit perché Windows allinea ogni voce a 8 byte.
        static SPAZIO: RefCell<Vec<u64>> = RefCell::new(vec![0; GRANDEZZA / 8]);
    }

    /// I file compressi con CompactOS hanno i dati in un flusso a parte, e l'elenco della cartella dice che occupano zero byte.
    /// Sotto i 4 KB può essere vero: i file piccoli stanno dentro la tabella del disco.
    fn dice_zero_ma_non_e_vuoto(v: &Voce) -> bool {
        v.tipo == Tipo::File && v.occupata == 0 && v.logica >= 4096 && !v.solo_cloud
    }

    /// Legge solo gli attributi: il contenuto non si apre.
    fn occupata_davvero(file: &Path) -> Option<u64> {
        // Con questo prefisso Windows accetta percorsi più lunghi di 260 caratteri. Vale solo per quelli con la lettera del disco.
        let col_disco = matches!(file.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)));
        let prefisso = if col_disco { r"\\?\" } else { "" };
        let via: Vec<u16> = prefisso.encode_utf16().chain(file.as_os_str().encode_wide()).chain([0]).collect();
        let mut alta = 0_u32;
        // SAFETY: il percorso finisce con zero e `alta` è nostra. L'errore si azzera prima perché il valore restituito da solo non basta.
        let (bassa, errore) = unsafe {
            SetLastError(NO_ERROR);
            let bassa = GetCompressedFileSizeW(via.as_ptr(), &mut alta);
            (bassa, GetLastError())
        };
        (bassa != INVALID_FILE_SIZE || errore == NO_ERROR).then_some(u64::from(alta) << 32 | u64::from(bassa))
    }

    impl Lettore for LettoreBlocco {
        fn nome(&self) -> &'static str {
            "a blocchi (FileIdExtdDirectoryInfo)"
        }

        fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
            // Permesso di solo elenco. FILE_FLAG_BACKUP_SEMANTICS serve ad aprire una cartella, non dà poteri in più.
            // La libreria standard gestisce da sola i percorsi oltre i 260 caratteri.
            let per_ogni: &mut dyn FnMut(Voce) = &mut |mut v| {
                if dice_zero_ma_non_e_vuoto(&v) {
                    v.occupata = occupata_davvero(&cartella.join(&v.nome)).unwrap_or(v.occupata);
                }
                per_ogni(v);
            };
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

/// Un percorso di cartella con la barra in fondo. Senza, «aprendo» `C:\X\Foo` Windows può avviare il `Foo.exe` che sta accanto.
fn scritta_da_cartella(via: &std::path::Path) -> std::ffi::OsString {
    let mut scritta = via.as_os_str().to_os_string();
    if !scritta.to_string_lossy().ends_with('\\') {
        scritta.push("\\");
    }
    scritta
}

#[cfg(test)]
mod prove {
    #[test]
    fn una_cartella_da_aprire_finisce_con_la_barra() {
        // Senza, se accanto c'è «Foo.exe» Windows può avviare quello.
        let scritta = |v: &str| super::scritta_da_cartella(std::path::Path::new(v)).into_string().unwrap();
        assert_eq!(scritta(r"C:\Programmi\Foo"), r"C:\Programmi\Foo\");
        assert_eq!(scritta(r"C:\Programmi\Foo\"), r"C:\Programmi\Foo\");
        assert_eq!(scritta(r"C:\"), r"C:\");
    }
}
