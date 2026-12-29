//! Il Cestino di Linux serve solo dove si sviluppa. Qui si provano anche le prove degli altri due.
#![cfg(target_os = "linux")]

use orbita_core::CestinoDiSistema;
use orbita_platform::guarda_normale as guarda;

#[path = "../../platform/tests/comune/cestino.rs"]
mod prove;
