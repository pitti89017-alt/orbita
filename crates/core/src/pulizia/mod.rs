//! Cosa si può togliere. Questa parte guarda soltanto: non sposta e non elimina niente.

mod candidati;
mod posti;
mod protetti;
mod regole;

pub use candidati::{Candidato, candidati};
pub(crate) use protetti::di_chi_e;
pub use posti::{Posti, percorso_vero};
pub use protetti::{Divieto, Identita, Motivo, Protetti};
pub use regole::{Lette, Livello, Regola, Sistema, leggi_regole, regole, tutte_le_regole};

use orbita_platform::Guardata;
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
