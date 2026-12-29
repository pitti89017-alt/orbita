//! Guardare un file per il suo percorso senza farsi portare altrove da un collegamento.

use crate::{Tipo, Voce, da_metadati};
use std::{fs, io, path::{Path, PathBuf}};

/// Un file o una cartella visti adesso, con il percorso come lo scrive il sistema.
#[derive(Debug, Clone)]
pub struct Guardata {
    pub voce: Voce,
    pub via: PathBuf,
}

/// Con la libreria standard: controlla un pezzo di percorso alla volta. `None` se uno è un collegamento.
///
/// Serve solo dove il sistema non sa farlo in una volta: tra un controllo e l'altro il disco può cambiare.
pub fn guarda_normale(via: &Path) -> io::Result<Option<Guardata>> {
    let mut qui = PathBuf::new();
    let mut ultima = None;
    for pezzo in via.components() {
        qui.push(pezzo);
        let m = fs::symlink_metadata(&qui)?;
        if m.is_symlink() {
            return Ok(None);
        }
        ultima = Some(m);
    }
    let m = ultima.ok_or(io::ErrorKind::InvalidInput)?;
    let voce = da_metadati(via.file_name().unwrap_or_default().into(), &m);
    Ok((voce.tipo != Tipo::Collegamento).then_some(Guardata { voce, via: qui }))
}
