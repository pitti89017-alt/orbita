use std::{fs::File, io, path::Path, time::SystemTime};

/// La data di una cartella, da rimettere com'era: togliere o rimettere una cosa la cambia, e sembrerebbe che qualcuno ci abbia lavorato.
pub struct DataCartella {
    /// Sempre la stessa cartella, anche se intanto il suo posto lo prende un'altra.
    cartella: File,
    quando: SystemTime,
}

impl DataCartella {
    /// Quella della cartella dove sta `via`. `None` se non si può leggere o cambiare: allora resta la data nuova, che è solo più prudente.
    pub fn di(via: &Path) -> Option<DataCartella> {
        let cartella = apri(via.parent()?).ok()?;
        let quando = cartella.metadata().ok().filter(|m| m.is_dir())?.modified().ok()?;
        Some(DataCartella { cartella, quando })
    }

    pub fn rimetti(self) {
        let _ = self.cartella.set_modified(self.quando);
    }
}

#[cfg(windows)]
fn apri(via: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    // Solo gli attributi, da leggere e da scrivere. Senza l'altra opzione Windows non apre una cartella.
    const FILE_READ_ATTRIBUTES: u32 = 0x80;
    const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    File::options().access_mode(FILE_READ_ATTRIBUTES | FILE_WRITE_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(via)
}

#[cfg(not(windows))]
fn apri(via: &Path) -> io::Result<File> {
    File::open(via)
}
