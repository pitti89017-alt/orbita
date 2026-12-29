//! L'app stessa, come cartella sul disco.
use std::{ffi::CString, os::unix::ffi::OsStrExt, path::Path};

/// Chi usa l'app può metterne un'altra al suo posto senza la password di amministratore?
///
/// No, per esempio, se l'app è stata aperta dai Download e macOS la fa girare da una copia in sola lettura.
pub fn si_puo_sostituire(programma: &Path) -> bool {
    let app = programma.ancestors().find(|c| c.extension().is_some_and(|e| e == "app")).unwrap_or(programma);
    [Some(app), app.parent()].into_iter().all(|c| c.is_some_and(si_scrive))
}

fn si_scrive(dove: &Path) -> bool {
    // SAFETY: il percorso finisce con zero e vive fino alla fine della chiamata, che lo legge soltanto.
    CString::new(dove.as_os_str().as_bytes()).is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn si_sostituisce_solo_dove_si_puo_scrivere() {
        let d = tempfile::tempdir().unwrap();
        let app = d.path().join("Prova.app");
        let programma = app.join("Contents/MacOS/prova");
        fs::create_dir_all(programma.parent().unwrap()).unwrap();
        fs::write(&programma, "").unwrap();
        assert!(si_puo_sostituire(&programma));
        for chiusa in [app.as_path(), d.path()] {
            fs::set_permissions(chiusa, fs::Permissions::from_mode(0o555)).unwrap();
            assert!(!si_puo_sostituire(&programma), "{chiusa:?}");
            fs::set_permissions(chiusa, fs::Permissions::from_mode(0o755)).unwrap();
        }
        // Le cartelle di sistema.
        assert!(!si_puo_sostituire(Path::new("/System/Applications/Calculator.app/Contents/MacOS/Calculator")));
    }
}
