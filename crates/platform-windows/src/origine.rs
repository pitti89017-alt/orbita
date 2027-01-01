//! Da dove viene un file: il «segno» che i browser lasciano nel flusso `Zone.Identifier`.

use std::{fs::File, io::Read, path::Path};

/// Il sito da cui è stato scaricato. `None` se non è scritto.
pub fn sito(via: &Path) -> Option<String> {
    let mut flusso = via.as_os_str().to_os_string();
    flusso.push(":Zone.Identifier");
    let mut testo = Vec::new();
    File::open(flusso).ok()?.take(64 * 1024).read_to_end(&mut testo).ok()?;
    orbita_platform::sito_di_zona(&String::from_utf8_lossy(&testo))
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::fs;

    #[test]
    fn legge_il_sito_da_quello_che_scrive_il_browser() {
        let dove = tempfile::tempdir().unwrap();
        let file = dove.path().join("app.exe");
        fs::write(&file, b"x").unwrap();
        assert_eq!(sito(&file), None);
        let mut flusso = file.as_os_str().to_os_string();
        flusso.push(":Zone.Identifier");
        fs::write(flusso, "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://dl.example.com/app.exe?token=segreto\r\n").unwrap();
        assert_eq!(sito(&file).as_deref(), Some("dl.example.com"));
    }
}
