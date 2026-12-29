//! Cosa si può togliere. Questa parte guarda soltanto: non sposta e non elimina niente.

mod candidati;
mod piano;
mod posti;
mod protetti;
mod regole;

pub use candidati::{Candidato, candidati};
pub(crate) use protetti::di_chi_e;
pub use piano::{Adesso, NientePiano, Piani, Piano, Salto, VocePiano, prepara};
pub use posti::{Posti, percorso_vero};
pub use protetti::{Divieto, Identita, Motivo, Protetti};
pub use regole::{Lette, Livello, Regola, Sistema, leggi_regole, regole, tutte_le_regole};

use orbita_platform::{Aperta, Guardata, Lettore};
use std::{io, path::Path};

/// Un file com'è adesso, senza seguire collegamenti. `None` se nel percorso ce n'è uno.
fn guarda(via: &Path) -> io::Result<Option<Guardata>> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::guarda(via);
    #[cfg(windows)]
    return orbita_platform_windows::guarda(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    orbita_platform::guarda_normale(via)
}

/// Sta in una cartella uguale su più computer? Toglierlo da qui lo toglierebbe da tutti.
fn sincronizzato(via: &Path) -> io::Result<bool> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::sincronizzato(via);
    #[cfg(windows)]
    return orbita_platform_windows::sincronizzato(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    via.symlink_metadata().map(|_| false)
}

/// I programmi aperti. `None` se il sistema non lo dice.
fn aperte() -> Option<Vec<Aperta>> {
    #[cfg(target_os = "macos")]
    return Some(orbita_platform_macos::aperte());
    #[cfg(windows)]
    return orbita_platform_windows::aperte().ok();
    #[cfg(not(any(target_os = "macos", windows)))]
    Some(Vec::new())
}

/// Più lento di quello dell'analisi: dice anche quanto spazio torna togliendo ogni file.
fn lettore_preciso() -> &'static dyn Lettore {
    #[cfg(target_os = "macos")]
    return &orbita_platform_macos::LettorePreciso;
    #[cfg(windows)]
    return &orbita_platform_windows::LettorePreciso;
    #[cfg(not(any(target_os = "macos", windows)))]
    &orbita_platform::LettoreNormale
}
