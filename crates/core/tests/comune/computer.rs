//! Un computer con tutte le trappole: cartelle di Mac e di PC insieme, e i posti che non si toccano accanto a quelli da svuotare.

use orbita_core::pulizia::{Divieto, Motivo, Posti, Protetti};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Un computer in miniatura, con le cartelle di un Mac e di un PC insieme.
pub struct Computer {
    _dove: tempfile::TempDir,
    pub radice: PathBuf,
    pub posti: Posti,
    pub protetti: Protetti,
}

pub const CARTELLE: &[&str] = &[
    "Sistema/bin",
    "Users/altro/Documenti",
    "Users/io/Desktop",
    "Users/io/Documents/Tesi",
    "Users/io/Downloads",
    "Users/io/Pictures/Foto.photoslibrary/originals",
    "Users/io/Progetti/sito/node_modules/pacco",
    "Users/io/Progetti/sito/src",
    "Users/io/Progetti/sito/.git/objects",
    "Users/io/Giochi/Gioco.app/Contents",
    "Users/io/OneDrive/Lavoro",
    "Users/io/OneDrive - Ditta/Lavoro",
    "Users/io/Dropbox/cache",
    "Users/io/.ssh",
    "Users/io/.gnupg",
    "Users/io/.aws",
    "Users/io/.config/app",
    "Users/io/.vscode/extensions/una/node_modules",
    "Users/io/.Trash/vecchia",
    "Users/io/.npm/_cacache/content",
    "Users/io/.npm/_logs",
    "Users/io/.cargo/bin",
    "Users/io/.cargo/registry/cache/indice",
    "Users/io/.cargo/registry/index",
    "Users/io/.cargo/git/db",
    "Users/io/.gradle/caches/8.0",
    "Users/io/.gradle/init.d",
    "Users/io/Library/Caches/Google/Chrome/Default/Cache",
    "Users/io/Library/Caches/com.app.una",
    "Users/io/Library/Caches/com.apple.Safari",
    "Users/io/Library/Caches/com.orbita.desktop",
    "Users/io/Library/Logs/Una",
    "Users/io/Library/Developer/Xcode/DerivedData/App",
    "Users/io/Library/Developer/Xcode/Archives",
    "Users/io/Library/Developer/CoreSimulator/Devices",
    "Users/io/Library/Application Support/MobileSync/Backup",
    "Users/io/Library/Application Support/com.orbita.desktop",
    "Users/io/Library/Keychains",
    "Users/io/Library/Mail/V10",
    "Users/io/Library/Messages",
    "Users/io/Library/Mobile Documents/com~apple~CloudDocs",
    "Users/io/Library/CloudStorage/Dropbox",
    "Users/io/Library/Containers/app/Data/Library/Caches",
    "Users/io/AppData/Local/Temp/installazione",
    "Users/io/AppData/Local/CrashDumps",
    "Users/io/AppData/Local/npm-cache/_cacache",
    "Users/io/AppData/Local/com.orbita.desktop",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Cache",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Network",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/IndexedDB",
    "Users/io/AppData/Local/Microsoft/Credentials",
    "Users/io/AppData/Roaming/npm/node_modules/pacco",
    "Temporanei/T/lavoro",
    "Temporanei/C/altro",
];
pub const FILE: &[&str] = &[
    "Sistema/nucleo",
    "Sistema/perché",
    "Users/io/Documents/Tesi/tesi.docx",
    "Users/io/Movies.mov",
    "Users/io/Downloads/film.mov",
    "Users/io/Pictures/Foto.photoslibrary/originals/1.heic",
    "Users/io/.zshrc",
    "Users/io/.ssh/id_ed25519",
    "Users/io/.cargo/credentials.toml",
    "Users/io/.cargo/config.toml",
    "Users/io/.gradle/gradle.properties",
    "Users/io/Library/Keychains/login.keychain-db",
    "Users/io/Library/Caches/grande.bin",
    "Users/io/OneDrive/Lavoro/bilancio.xlsx",
    "Users/io/AppData/Local/CrashDumps/app.dmp",
    "Users/io/AppData/Local/Google/Chrome/User Data/Local State",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Login Data",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Cookies",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/History",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Network/Cookies",
];

pub fn computer() -> Computer {
    let dove = tempfile::tempdir().unwrap();
    // Su Mac la cartella temporanea si raggiunge passando da un link: si parte dal percorso vero.
    let radice = orbita_core::pulizia::percorso_vero(dove.path()).unwrap();
    for c in CARTELLE {
        fs::create_dir_all(radice.join(c)).unwrap();
    }
    for f in FILE {
        fs::write(radice.join(f), "contenuto").unwrap();
    }
    let casa = radice.join("Users/io");
    let posti = Posti {
        cache: Some(casa.join("Library/Caches")),
        log: Some(casa.join("Library/Logs")),
        temporanei: Some(radice.join("Temporanei/T")),
        locale: Some(casa.join("AppData/Local")),
        personale: casa,
    };
    let protetti = Protetti::con(&posti, &[radice.join("Sistema")]);
    Computer { _dove: dove, radice, posti, protetti }
}

impl Computer {
    pub fn prova(&self, via: &str, motivo: Motivo) -> Result<(), Divieto> {
        self.protetti.permette(&self.radice.join(via), motivo).map(|_| ())
    }
}

/// Quello che una regola può indicare. Se questi non passassero, gli altri test non direbbero niente.
pub const PERMESSI: &[&str] = &[
    "Users/io/Library/Caches/com.app.una",
    "Users/io/Library/Caches/Google/Chrome/Default/Cache",
    "Users/io/Library/Caches/grande.bin",
    "Users/io/Library/Logs/Una",
    "Users/io/Library/Developer/Xcode/DerivedData",
    "Users/io/Progetti/sito/node_modules",
    "Users/io/.npm/_cacache",
    "Users/io/.cargo/registry/cache",
    "Users/io/.cargo/git/db",
    "Users/io/.gradle/caches",
    "Users/io/AppData/Local/Temp/installazione",
    "Users/io/AppData/Local/CrashDumps/app.dmp",
    "Users/io/AppData/Local/npm-cache/_cacache",
    "Users/io/AppData/Local/Google/Chrome/User Data/Default/Cache",
    "Temporanei/T/lavoro",
];

/// Tutto il computer di prova, tranne quello che sta dentro ai permessi.
pub fn pericolosi() -> Vec<String> {
    let mut tutti = Vec::new();
    for p in CARTELLE.iter().chain(FILE) {
        let mut qui = Some(Path::new(p));
        while let Some(q) = qui.filter(|q| !q.as_os_str().is_empty()) {
            tutti.push(q.to_str().unwrap().to_string());
            qui = q.parent();
        }
    }
    tutti.sort();
    tutti.dedup();
    let dentro = |p: &str| PERMESSI.iter().any(|b| Path::new(p).starts_with(b));
    // Cartelle qualsiasi dell'utente: il motore non può saperle pericolose, le ferma la regola che non le riconosce.
    let qualsiasi = ["Users/io/Progetti", "Users/io/Giochi", "Users/io/Documents/Tesi", "Users/io/Downloads/film.mov", "Users/io/Movies.mov"];
    let libere = |p: &str| !p.contains(".git") && (qualsiasi.contains(&p) || p.starts_with("Users/io/Progetti/") || p.starts_with("Users/io/Documents/Tesi/") || p.starts_with("Users/io/Library/Caches/Google"));
    tutti.retain(|p| !dentro(p) && !libere(p));
    tutti
}

#[cfg(unix)]
pub fn link(da: &Path, a: &Path) {
    std::os::unix::fs::symlink(a, da).unwrap();
}
#[cfg(windows)]
pub fn link(da: &Path, a: &Path) {
    // Le junction non chiedono permessi speciali, i link simbolici sì. Per `mklink` una «/» nel percorso è un'opzione.
    let [da, a] = [da, a].map(|v| v.components().collect::<PathBuf>());
    let fatto = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(da).arg(a).output().unwrap();
    assert!(fatto.status.success());
}
