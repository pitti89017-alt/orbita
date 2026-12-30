//! I backup di iPhone e iPad sul Mac. Orbita li fa vedere e basta: si tolgono dal Finder, e Apple avverte che poi non si recuperano.

use super::{Peso, Trovata};
use crate::{Genere, Lettura, Vista, pulizia::Posti};
use std::{
    io,
    path::{Path, PathBuf},
};

/// Dove li mette il Finder: <https://support.apple.com/en-us/108809>
const DOVE: &str = "Library/Application Support/MobileSync";
const DENTRO: &str = "Backup";

/// Quanti sono e quanto pesano, secondo l'ultima analisi. Con `quante` a zero non si è potuto guardare: macOS protegge quella cartella.
pub fn backup_dei_telefoni(v: &Vista, posti: &Posti) -> Option<Trovata> {
    let a = v.analisi();
    let riga = |quante, peso| Trovata { azione: None, nota: None, regola: "backup-telefoni", nome: String::new(), quante, peso, quando: None, segno: String::new() };
    let trova = |via: PathBuf| a.albero.trova_vera(&a.disco, &posti.personale.join(via));
    let chiusa = |id| a.albero.nodo(id).is_some_and(|n| matches!(n.lettura, Lettura::Chiusa | Lettura::Protetta));
    if trova(DOVE.into()).is_some_and(chiusa) {
        return Some(riga(0, Peso::NonSiSa));
    }
    let cartella = trova(Path::new(DOVE).join(DENTRO))?;
    if chiusa(cartella) {
        return Some(riga(0, Peso::NonSiSa));
    }
    let quanti = a.albero.figli(cartella).filter(|f| a.albero.nodo(*f).is_some_and(|n| n.genere == Genere::Cartella)).count();
    let peso = a.albero.nodo(cartella)?.totali.occupata;
    (quanti > 0).then(|| riga(quanti as u32, Peso::Esatto(peso)))
}

/// Li mostra nel Finder.
pub fn apri_backup() -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::apri_cartella(&Posti::del_sistema()?.personale.join(DOVE).join(DENTRO));
    #[cfg(not(target_os = "macos"))]
    Err(io::ErrorKind::Unsupported.into())
}
