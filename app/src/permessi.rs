//! Il permesso «Accesso completo al disco» di macOS.

use std::{fs::File, io::ErrorKind, path::Path};

/// Vero se il permesso c'è, falso se manca, `None` se non si può dire (anche perché il sistema non è macOS).
///
/// Apple non offre una domanda diretta. Si prova ad aprire in sola lettura, senza leggerlo, un file che macOS
/// apre solo a chi ha il permesso.
pub fn accesso_completo(casa: &Path) -> Option<bool> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    si_apre(&casa.join("Library/Application Support/com.apple.TCC/TCC.db"))
}

fn si_apre(file: &Path) -> Option<bool> {
    match File::open(file) {
        Ok(_) => Some(true),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Some(false),
        Err(_) => None,
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn se_il_file_non_c_e_non_si_puo_dire() {
        assert_eq!(si_apre(Path::new("/non/esiste/TCC.db")), None);
    }

    #[test]
    fn se_il_file_si_apre_il_permesso_c_e() {
        assert_eq!(si_apre(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml").as_path()), Some(true));
    }
}
