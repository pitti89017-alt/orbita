//! Quello che si toglie con gli strumenti dei sistemi. Solo [`usa`] cambia qualcosa: rilegge, scrive nel diario, e poi chiede allo strumento.

mod backup;
mod diario;
mod esecuzione;
mod regole;

pub use backup::{apri_backup, backup_dei_telefoni};
pub use diario::{Diario, Fatta, Stato, Taccuino};
pub use esecuzione::{Esito, Provata, usa};
pub use orbita_platform::strumento::{Adesso, Azione, Lettura, Nota, Peso, Rifiutata, Strumento, Trovata};
pub use regole::{Consigliato, RegolaStrumento, regola, regole};

/// Uno strumento, con il nome di chi l'ha fatto.
pub struct Attrezzo {
    pub chi: &'static str,
    pub strumento: Box<dyn Strumento>,
}

/// Quelli di questo sistema. Non ne accende nessuno.
pub fn attrezzi() -> Vec<Attrezzo> {
    vec![
        Attrezzo { chi: "Docker", strumento: Box::new(docker()) },
        #[cfg(target_os = "macos")]
        Attrezzo { chi: "Xcode", strumento: Box::new(orbita_platform_macos::simulatori::Simulatori::del_sistema()) },
    ]
}

fn docker() -> orbita_platform::docker::Docker {
    #[cfg(target_os = "macos")]
    let (socket, installato) = {
        let suo = std::env::home_dir().filter(|c| c.is_absolute()).map(|c| c.join(".docker/run/docker.sock"));
        (suo.into_iter().chain(["/var/run/docker.sock".into()]).collect(), orbita_platform_macos::installata("com.docker.docker"))
    };
    #[cfg(windows)]
    let (socket, installato) = {
        let programmi = std::env::var_os("ProgramFiles").map(std::path::PathBuf::from);
        (vec![r"\\.\pipe\docker_engine".into()], programmi.is_some_and(|p| p.join(r"Docker\Docker\Docker Desktop.exe").is_file()))
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let (socket, installato) = (vec!["/var/run/docker.sock".into()], std::path::Path::new("/usr/bin/dockerd").is_file());
    orbita_platform::docker::Docker::nuovo(socket, installato)
}
