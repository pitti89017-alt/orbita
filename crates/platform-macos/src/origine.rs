//! Da dove viene un file: quello che il browser, la posta e AirDrop scrivono accanto al file.

use objc2_foundation::{NSArray, NSData, NSPropertyListMutabilityOptions, NSPropertyListSerialization, NSString};
use std::{ffi::CString, os::unix::ffi::OsStrExt, path::Path, ptr::null_mut};

const DA_DOVE: &std::ffi::CStr = c"com.apple.metadata:kMDItemWhereFroms";
/// Più di così non è un indirizzo.
const GRANDE: usize = 64 * 1024;

/// Il sito da cui è stato scaricato. `None` se non è scritto.
pub fn sito(via: &Path) -> Option<String> {
    let via = CString::new(via.as_os_str().as_bytes()).ok()?;
    let mut dati = vec![0u8; GRANDE];
    // SAFETY: i due testi finiscono con zero, e il sistema scrive al massimo la lunghezza che gli si dice.
    let lunghi = unsafe { libc::getxattr(via.as_ptr(), DA_DOVE.as_ptr(), dati.as_mut_ptr().cast(), dati.len(), 0, libc::XATTR_NOFOLLOW) };
    let dati = NSData::with_bytes(dati.get(..usize::try_from(lunghi).ok()?)?);
    // SAFETY: il formato non serve, e il puntatore può essere vuoto.
    let letto = unsafe { NSPropertyListSerialization::propertyListWithData_options_format_error(&dati, NSPropertyListMutabilityOptions::Immutable, null_mut()) };
    let elenco = letto.ok()?.downcast::<NSArray>().ok()?;
    let testi: Vec<String> = elenco.to_vec().into_iter().take(2).map(|v| v.downcast::<NSString>().map(|t| t.to_string()).unwrap_or_default()).collect();
    orbita_platform::sito_di_elenco(&testi)
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::{fs, process::Command};

    /// Scrive accanto al file l'elenco come lo scrive Safari: in formato binario di Apple.
    fn segna(file: &Path, dentro: &str) {
        let elenco = file.with_extension("plist");
        fs::write(&elenco, format!("<?xml version=\"1.0\"?><plist version=\"1.0\">{dentro}</plist>")).unwrap();
        assert!(Command::new("/usr/bin/plutil").args(["-convert", "binary1"]).arg(&elenco).status().unwrap().success());
        let dati = fs::read(&elenco).unwrap();
        let via = CString::new(file.as_os_str().as_bytes()).unwrap();
        // SAFETY: i due testi finiscono con zero, e la lunghezza è quella dei dati.
        assert_eq!(unsafe { libc::setxattr(via.as_ptr(), DA_DOVE.as_ptr(), dati.as_ptr().cast(), dati.len(), 0, 0) }, 0);
    }

    #[test]
    fn legge_il_sito_da_quello_che_scrive_il_browser() {
        let dove = tempfile::tempdir().unwrap();
        let file = dove.path().join("app.dmg");
        fs::write(&file, b"x").unwrap();
        assert_eq!(sito(&file), None);
        segna(&file, "<array><string>https://dl.example.com/app.dmg?token=segreto</string><string>https://example.com/</string></array>");
        assert_eq!(sito(&file).as_deref(), Some("dl.example.com"));
        segna(&file, "<string>https://example.com/non-e-un-elenco</string>");
        assert_eq!(sito(&file), None);
    }
}
