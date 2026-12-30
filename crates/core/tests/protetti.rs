//! Quello che non si può toccare. Tutto in cartelle di prova: qui niente si sposta e niente si elimina.

mod comune;

use comune::computer::{CARTELLE, FILE, PERMESSI, computer, link, pericolosi};
use comune::{Banco, MB, di_sistema};
use orbita_core::pulizia::{Divieto, Motivo, Posti, Protetti, Sistema};
use std::{fs, io, path::Path};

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
fn a_mano_si_sceglie_solo_roba_propria() {
    let c = computer();
    for p in ["Users/io/Progetti", "Users/io/Progetti/sito", "Users/io/Giochi", "Users/io/Documents/Tesi"] {
        assert_eq!(c.prova(p, Motivo::Scelta), Ok(()), "{p}");
    }
    // Le cache e i temporanei li conoscono le regole: a mano no.
    for p in ["Users/io/Library/Caches/grande.bin", "Users/io/Library/Caches/com.app.una", "Temporanei/T/lavoro", "Users/io/AppData/Local/CrashDumps/app.dmp"] {
        assert_eq!(c.prova(p, Motivo::Scelta), Err(Divieto::NonPermesso), "{p}");
    }
}

/// Per chi le usa certe cartelle sono un documento solo: si toglie intero, mai un pezzo. Un'app o una libreria di foto nemmeno intere.
#[test]
fn un_documento_fatto_a_cartella_si_toglie_solo_intero() {
    let c = computer();
    let casa = &c.posti.personale;
    for p in ["Movies/Mare.imovielibrary", "Documents/Relazione.pages", "Lavoro/Windows.utm", "Lavoro/Canzone.band"] {
        fs::create_dir_all(casa.join(p).join("Dati")).unwrap();
        let via = format!("Users/io/{p}");
        assert_eq!(c.prova(&via, Motivo::Scelta), Ok(()), "{p}");
        assert!(c.prova(&format!("{via}/Dati"), Motivo::Scelta).is_err(), "un pezzo di {p}");
        assert!(c.prova(&via, Motivo::Regola).is_err(), "una regola non decide di {p}");
    }
    for p in ["Pictures/Foto.photoslibrary", "Giochi/Gioco.app", "Lavoro/Mac.backupbundle", "Lavoro/.nascosta/Relazione.pages"] {
        fs::create_dir_all(casa.join(p)).unwrap();
        assert!(c.prova(&format!("Users/io/{p}"), Motivo::Scelta).is_err(), "{p}");
    }
}

#[test]
fn i_file_sincronizzati_si_dicono_tali() {
    let c = computer();
    for p in ["Users/io/OneDrive/Lavoro/bilancio.xlsx", "Users/io/OneDrive - Ditta/Lavoro", "Users/io/Dropbox/cache", "Users/io/Library/Mobile Documents/com~apple~CloudDocs", "Users/io/Library/CloudStorage/Dropbox"] {
        assert_eq!(c.prova(p, Motivo::Regola), Err(Divieto::Sincronizzato), "{p}");
    }
}

/// Quasi tutti questi programmi lasciano scegliere dove mettere la cartella.
#[test]
fn una_cartella_sincronizzata_si_riconosce_anche_se_e_stata_spostata() {
    let c = computer();
    let casa = &c.posti.personale;
    for p in ["Documents/Dropbox/a", "Lavoro/OneDrive - Ditta/a", "Lavoro/Dropbox (Personale)/a", "Lavoro/Google Drive/a", "Il mio Drive/a", "My Drive (io)/a", "Lavoro/Nextcloud/x/a", "SynologyDrive/a", "pCloudDrive/a", "Sync/a", "Seafile/a", "MEGA/a"] {
        let via = casa.join(p);
        fs::create_dir_all(via.parent().unwrap()).unwrap();
        fs::write(&via, "x").unwrap();
        assert_eq!(c.prova(&format!("Users/io/{p}"), Motivo::Scelta), Err(Divieto::Sincronizzato), "{p}");
    }
    // Più in fondo, un nome che vuol dire anche altro non basta.
    for p in ["Lavoro/sync/a", "Lavoro/box/a", "Lavoro/dropbox-clone/a", "Lavoro/mega/a", "synchro/a"] {
        let via = casa.join(p);
        fs::create_dir_all(via.parent().unwrap()).unwrap();
        fs::write(&via, "x").unwrap();
        assert_eq!(c.prova(&format!("Users/io/{p}"), Motivo::Scelta), Ok(()), "{p}");
    }
}

/// Il nome può essere qualsiasi: restano i segni che ogni programma lascia nella sua cartella.
#[test]
fn una_cartella_sincronizzata_si_riconosce_dai_segni() {
    for segno in [".stfolder", ".sync", ".sync_1a2b3c.db", "._sync_1a2b3c.db", ".dropbox.cache", ".tmp.driveupload", ".tmp.drivedownload", ".SynologyWorkingDirectory"] {
        let c = computer();
        let casa = &c.posti.personale;
        fs::create_dir_all(casa.join("Lavoro/Foto/2024")).unwrap();
        fs::write(casa.join("Lavoro/Foto/2024/mare.mov"), "x").unwrap();
        fs::write(casa.join("Lavoro/fuori.mov"), "x").unwrap();
        fs::write(casa.join("Lavoro/Foto").join(segno), "").unwrap();
        assert_eq!(c.prova("Users/io/Lavoro/Foto/2024/mare.mov", Motivo::Scelta), Err(Divieto::Sincronizzato), "{segno}");
        assert_eq!(c.prova("Users/io/Lavoro/fuori.mov", Motivo::Scelta), Ok(()), "{segno}");
        // Nella cartella personale certi programmi tengono le loro impostazioni: lì il segno non dice niente.
        fs::remove_file(casa.join("Lavoro/Foto").join(segno)).unwrap();
        fs::write(casa.join(segno), "").unwrap();
        assert_eq!(c.prova("Users/io/Lavoro/Foto/2024/mare.mov", Motivo::Scelta), Ok(()), "{segno}");
    }
}

#[test]
fn un_file_sparito_non_e_un_divieto() {
    let c = computer();
    assert_eq!(c.prova("Users/io/Library/Caches/sparita", Motivo::Regola), Err(Divieto::NonSiLegge(io::ErrorKind::NotFound)));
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

#[test]
fn le_cartelle_nuove_nascoste_si_aprono_solo_fin_li() {
    let casi: [(Sistema, &[&str], &[&str]); 2] = [
        (Sistema::Macos, &["{personale}/.bun/install/cache"], &["{personale}/.bun", "{personale}/.bun/install", "{personale}/.bun/install/global", "{personale}/.bun/bin"]),
        (
            Sistema::Windows,
            &["{locale}/Yarn/Cache", "{locale}/go-build", "{locale}/ms-playwright/chromium-1259", "{personale}/.bun/install/cache"],
            &["{locale}/Yarn", "{locale}/Yarn/Data", "{locale}/ms-playwright", "{locale}/ms-playwright/mcp-chrome-profile", "{locale}/ms-playwright/daemon", "{locale}/Altro"],
        ),
    ];
    for (sistema, aperte, chiuse) in casi {
        let b = Banco::nuovo(sistema);
        for p in aperte.iter().chain(chiuse) {
            b.file(&format!("{p}/x"), 9);
        }
        let protetti = Protetti::con(&b.posti, &[]);
        for p in aperte {
            assert_eq!(protetti.permette(&b.via(p), Motivo::Regola).map(|_| ()), Ok(()), "{p}");
        }
        for p in chiuse {
            assert!(protetti.permette(&b.via(p), Motivo::Regola).is_err(), "{p}");
        }
    }
}

#[test]
fn un_collegamento_al_posto_della_cache_non_si_tocca() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Documents/tesi.docx", 2 * MB);
    b.file("{personale}/.bun/install/x", 9);
    link(&b.via("{personale}/.bun/install/cache"), &b.via("Documents"));
    link(&b.via("{cache}/go-build"), &b.via("Documents"));
    let protetti = Protetti::con(&b.posti, &[]);
    for p in ["{personale}/.bun/install/cache", "{cache}/go-build"] {
        assert_eq!(protetti.permette(&b.via(p), Motivo::Regola).err(), Some(Divieto::Link), "{p}");
    }
    let a = b.analizza();
    assert!(b.trova(&a, &di_sistema(Sistema::Macos), 120).is_empty());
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
