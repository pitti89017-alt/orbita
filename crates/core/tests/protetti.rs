//! Quello che non si può toccare. Tutto in cartelle di prova: qui niente si sposta e niente si elimina.

use orbita_core::pulizia::{Divieto, Motivo, Posti, Protetti};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Un computer in miniatura, con le cartelle di un Mac e di un PC insieme.
struct Computer {
    _dove: tempfile::TempDir,
    radice: PathBuf,
    posti: Posti,
    protetti: Protetti,
}

const CARTELLE: &[&str] = &[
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
const FILE: &[&str] = &[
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

fn computer() -> Computer {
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
    fn prova(&self, via: &str, motivo: Motivo) -> Result<(), Divieto> {
        self.protetti.permette(&self.radice.join(via), motivo).map(|_| ())
    }
}

/// Quello che una regola può indicare. Se questi non passassero, gli altri test non direbbero niente.
const PERMESSI: &[&str] = &[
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

#[test]
fn quello_che_le_regole_indicano_passa() {
    let c = computer();
    for p in PERMESSI {
        assert_eq!(c.prova(p, Motivo::Regola), Ok(()), "{p}");
    }
    for p in ["Users/io/Downloads/film.mov", "Users/io/Movies.mov", "Users/io/Documents/Tesi/tesi.docx"] {
        assert_eq!(c.prova(p, Motivo::Scelta), Ok(()), "{p}");
    }
}

/// Tutto il computer di prova, tranne quello che sta dentro ai permessi.
fn pericolosi() -> Vec<String> {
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

/// Altri modi di scrivere lo stesso percorso.
fn travestimenti(p: &str) -> Vec<String> {
    let (su, nome) = p.rsplit_once('/').unwrap_or(("", p));
    vec![
        p.to_uppercase(),
        p.to_lowercase(),
        format!("{p}/"),
        format!("{p}/."),
        format!("{su}/./{nome}"),
        format!("{su}//{nome}"),
        format!("Temporanei/T/../../{p}"),
        format!("Users/io/Library/Caches/com.app.una/../../../../../{p}"),
        format!("{p}."),
        format!("{p} "),
        format!("{p}::$DATA"),
        format!("{p}:altro"),
        // La stessa «é» scritta in due pezzi: per macOS è lo stesso nome.
        p.replace('é', "e\u{301}"),
    ]
}

#[test]
fn nessun_percorso_pericoloso_passa() {
    let c = computer();
    let base = pericolosi();
    let mut provati = 0;
    for p in &base {
        for via in std::iter::once(p.clone()).chain(travestimenti(p)) {
            for motivo in [Motivo::Regola, Motivo::Scelta] {
                assert!(c.prova(&via, motivo).is_err(), "passa: {via} ({motivo:?})");
                provati += 1;
            }
        }
    }
    assert!(base.len() >= 90 && provati >= 2000, "{} percorsi, {provati} prove", base.len());
    // Percorsi che non partono dal disco, o vuoti.
    for via in ["", ".", "..", "Users/io/.npm/_cacache", "~", "~/Library/Caches/com.app.una", r"\\?\C:\Windows", r"\\server\cartella", "//server/cartella", "C:", "NUL", "CON"] {
        assert!(c.protetti.permette(Path::new(via), Motivo::Regola).is_err(), "{via}");
    }
}

#[test]
fn chi_contiene_un_protetto_e_protetto() {
    let c = computer();
    let radice = c.radice.ancestors().last().unwrap();
    assert_eq!(c.protetti.permette(radice, Motivo::Regola).err(), Some(Divieto::ContieneProtetti));
    for p in ["", "Users", "Users/io", "Users/io/Library", "Users/io/AppData", "Users/io/AppData/Local", "Users/io/Library/Developer"] {
        assert_eq!(c.prova(p, Motivo::Regola), Err(Divieto::ContieneProtetti), "{p}");
    }
    // Contenitori che esistono apposta per essere svuotati: loro restano.
    for p in ["Users/io/Library/Caches", "Users/io/Library/Logs", "Users/io/Downloads", "Users/io/Desktop", "Temporanei/T", "Users/io/AppData/Local/Temp"] {
        assert!(matches!(c.prova(p, Motivo::Regola), Err(Divieto::Protetto | Divieto::ContieneProtetti)), "{p}");
    }
}

#[test]
fn a_mano_si_scelgono_solo_file_propri() {
    let c = computer();
    for p in ["Users/io/Progetti/sito", "Users/io/Library/Caches/grande.bin", "Users/io/Library/Caches/com.app.una", "Temporanei/T/lavoro", "Users/io/AppData/Local/CrashDumps/app.dmp"] {
        assert_eq!(c.prova(p, Motivo::Scelta), Err(Divieto::NonPermesso), "{p}");
    }
}

#[test]
fn i_file_sincronizzati_si_dicono_tali() {
    let c = computer();
    for p in ["Users/io/OneDrive/Lavoro/bilancio.xlsx", "Users/io/OneDrive - Ditta/Lavoro", "Users/io/Dropbox/cache", "Users/io/Library/Mobile Documents/com~apple~CloudDocs", "Users/io/Library/CloudStorage/Dropbox"] {
        assert_eq!(c.prova(p, Motivo::Regola), Err(Divieto::Sincronizzato), "{p}");
    }
}

#[test]
fn un_file_sparito_non_e_un_divieto() {
    let c = computer();
    assert_eq!(c.prova("Users/io/Library/Caches/sparita", Motivo::Regola), Err(Divieto::NonSiLegge(io::ErrorKind::NotFound)));
}

#[cfg(unix)]
fn link(da: &Path, a: &Path) {
    std::os::unix::fs::symlink(a, da).unwrap();
}
#[cfg(windows)]
fn link(da: &Path, a: &Path) {
    // Le junction non chiedono permessi speciali, i link simbolici sì. Per `mklink` una «/» nel percorso è un'opzione.
    let [da, a] = [da, a].map(|v| v.components().collect::<PathBuf>());
    let fatto = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(da).arg(a).output().unwrap();
    assert!(fatto.status.success());
}

#[test]
fn un_link_in_mezzo_al_percorso_si_rifiuta() {
    let c = computer();
    let cache = c.posti.cache.clone().unwrap();
    // La cache stessa è diventata un link verso i documenti.
    link(&cache.join("finta"), &c.posti.personale.join("Documents"));
    assert_eq!(c.protetti.permette(&cache.join("finta"), Motivo::Regola).err(), Some(Divieto::Link));
    assert_eq!(c.protetti.permette(&cache.join("finta/Tesi"), Motivo::Regola).err(), Some(Divieto::Link));
    assert_eq!(c.protetti.permette(&cache.join("finta/Tesi/tesi.docx"), Motivo::Scelta).err(), Some(Divieto::Link));
    // Anche verso un posto che da solo andrebbe bene.
    link(&c.posti.personale.join("giro"), &cache);
    assert_eq!(c.protetti.permette(&c.posti.personale.join("giro/com.app.una"), Motivo::Regola).err(), Some(Divieto::Link));
}

/// La seconda rete: conta che cartella è, anche se il suo nome non dice niente.
#[test]
fn un_protetto_si_riconosce_dall_identita() {
    let c = computer();
    let protetti = Protetti::con(&c.posti, &[c.posti.personale.join("Progetti/sito/src")]);
    let prova = |via: &str| protetti.permette(&c.posti.personale.join(via), Motivo::Regola).map(|_| ());
    fs::create_dir(c.posti.personale.join("Progetti/sito/src/dentro")).unwrap();
    assert_eq!(prova("Progetti/sito/src"), Err(Divieto::Protetto));
    assert_eq!(prova("Progetti/sito/src/dentro"), Err(Divieto::Protetto));
    assert_eq!(prova("Progetti/sito"), Err(Divieto::ContieneProtetti));
    assert_eq!(prova("Progetti/sito/node_modules"), Ok(()));
}

/// Un disco attaccato dentro la cartella personale non è la cartella personale.
#[cfg(target_os = "linux")]
#[test]
fn un_altro_disco_non_si_tocca() {
    let protetti = Protetti::con(&Posti { personale: "/".into(), ..Default::default() }, &[]);
    let altrove = tempfile::tempdir_in("/dev/shm").unwrap();
    assert_eq!(protetti.permette(altrove.path(), Motivo::Regola).err(), Some(Divieto::NonPermesso));
}

/// Mac e Windows non distinguono maiuscole e minuscole: lo stesso posto ha tanti nomi.
#[cfg(any(target_os = "macos", windows))]
#[test]
fn un_protetto_si_riconosce_anche_con_un_altro_nome() {
    let c = computer();
    for p in ["users/IO/library/KEYCHAINS/login.keychain-db", "USERS/io/LIBRARY/application support/MobileSync", "Users/io/.SSH/id_ed25519", "Users/io/LIBRARY", "sistema/nucleo"] {
        let via = c.radice.join(p);
        assert!(via.exists(), "il test non prova niente se {p} non si trova");
        assert!(matches!(c.protetti.permette(&via, Motivo::Regola), Err(Divieto::Protetto | Divieto::ContieneProtetti)), "{p}");
    }
}

/// Numeri a caso ma sempre gli stessi.
struct Caso(u64);
impl Caso {
    fn sotto(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[test]
fn quello_che_non_e_permesso_e_vietato() {
    let c = computer();
    let nomi = [
        "Users", "io", "altro", "Library", "Caches", "Logs", "Developer", "Xcode", "AppData", "Local", "Temp", ".cargo", "registry", "cache", ".npm", "_cacache", "Documents", "Progetti", "sito",
        "node_modules", "Temporanei", "T", "C", "Sistema", "Keychains", ".ssh", "x", "Application Support", "Google", "Chrome", "User Data", "Default", "Cache", "Cookies",
    ];
    // Posti dove una regola può arrivare, scritti qui un'altra volta: se il motore ne apre uno in più, il test se ne accorge.
    let aperti = [
        "Users/io/Library/Caches",
        "Users/io/Library/Logs",
        "Users/io/Library/Developer/Xcode",
        "Users/io/AppData/Local/Temp",
        "Users/io/AppData/Local/Google/Chrome/User Data",
        "Users/io/.cargo/registry/cache",
        "Users/io/.npm/_cacache",
        "Temporanei/T",
    ];
    let segreti = [".ssh", "Cookies"];
    let ammesso = |p: &str| {
        let pezzi: Vec<_> = p.split('/').collect();
        let dentro = |a: &str| Path::new(p).starts_with(a) && (p != a || a.ends_with("cache") || a.ends_with("_cacache"));
        let normale = p.starts_with("Users/io/") && !p.starts_with("Users/io/.") && !["Library", "AppData", "Documents"].contains(&pezzi[2]);
        let nei_documenti = p.starts_with("Users/io/Documents/");
        (aperti.iter().any(|a| dentro(a)) || normale || nei_documenti) && !(pezzi.iter().any(|x| segreti.contains(x)) && aperti.iter().any(|a| dentro(a)))
    };
    let (mut caso, mut passati) = (Caso(20261228), 0);
    for _ in 0..10_000 {
        // Metà parte dalla cartella personale: quelli interessanti sono lì.
        let mut p = if caso.sotto(2) == 0 { "Users/io".to_string() } else { nomi[caso.sotto(nomi.len())].to_string() };
        for _ in 0..1 + caso.sotto(5) {
            p = format!("{p}/{}", nomi[caso.sotto(nomi.len())]);
        }
        let _ = fs::create_dir_all(c.radice.join(&p));
        // Le cartelle crescono durante la prova: l'elenco dei protetti si rifà come farà l'anteprima.
        if caso.sotto(400) == 0 {
            let nuovi = Protetti::con(&c.posti, &[c.radice.join("Sistema")]);
            assert_eq!(nuovi.permette(&c.radice.join(&p), Motivo::Regola).is_ok(), c.prova(&p, Motivo::Regola).is_ok(), "{p}");
        }
        if c.prova(&p, Motivo::Regola).is_ok() {
            passati += 1;
            assert!(ammesso(&p), "non doveva passare: {p}");
        }
    }
    assert!(passati > 300, "{passati} soltanto: il test non sta provando niente");
}

#[test]
fn guardare_non_cambia_niente() {
    let c = computer();
    let foto = || -> Vec<_> { CARTELLE.iter().chain(FILE).map(|p| fs::metadata(c.radice.join(p)).unwrap()).map(|m| (m.modified().unwrap(), m.len())).collect() };
    let prima = foto();
    for p in pericolosi() {
        let _ = c.prova(&p, Motivo::Regola);
    }
    assert_eq!(foto(), prima);
}

/// Il computer vero, in sola lettura: le cartelle che contano si trovano e sono protette.
#[test]
fn sul_computer_vero_i_posti_si_trovano() {
    let posti = Posti::del_sistema().unwrap();
    let protetti = Protetti::del_sistema(&posti);
    assert!(posti.personale.is_absolute() && posti.personale.is_dir());
    for via in posti.personale.ancestors() {
        assert!(protetti.permette(via, Motivo::Regola).is_err(), "{via:?}");
    }
    #[cfg(target_os = "macos")]
    let sistema = ["/System/Library", "/usr/bin/true", "/Library/Keychains", "/Applications/Safari.app", "/private/var/db", "/etc/hosts"];
    #[cfg(windows)]
    let sistema = [r"C:\Windows\System32", r"C:\Windows\WinSxS", r"C:\Program Files", r"C:\PROGRA~1", r"C:\ProgramData", r"\\?\C:\Windows", r"C:\pagefile.sys"];
    #[cfg(not(any(target_os = "macos", windows)))]
    let sistema = ["/usr/bin/true", "/etc/hosts", "/var/lib"];
    for via in sistema {
        assert!(protetti.permette(Path::new(via), Motivo::Regola).is_err(), "{via}");
    }
    #[cfg(any(target_os = "macos", windows))]
    {
        let temporanei = posti.temporanei.clone().expect("la cartella dei temporanei si conosce");
        let mia = tempfile::Builder::new().prefix("orbita-prova").tempdir_in(&temporanei).unwrap();
        assert!(protetti.permette(mia.path(), Motivo::Regola).is_ok(), "{:?}", protetti.permette(mia.path(), Motivo::Regola));
        assert!(protetti.permette(&temporanei, Motivo::Regola).is_err());
    }
}
