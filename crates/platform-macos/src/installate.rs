//! Le app installate, e quello che ciascuna dice di sé. Qui si guarda soltanto.

use orbita_platform::{InfoApp, Installata};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Le cartelle in cui si cercano le app.
pub fn cartelle_app(personale: &Path) -> [PathBuf; 2] {
    [PathBuf::from("/Applications"), personale.join("Applications")]
}

/// Le app in quelle cartelle, e in una sottocartella di un livello. Un collegamento non si segue.
pub fn trova(cartelle: &[PathBuf]) -> Vec<PathBuf> {
    let mut trovate = Vec::new();
    for cartella in cartelle {
        for via in cartelle_vere(cartella) {
            if e_un_app(&via) {
                trovate.push(via);
            } else {
                trovate.extend(cartelle_vere(&via).filter(|v| e_un_app(v)));
            }
        }
    }
    trovate
}

/// `file_type` non segue i collegamenti: uno che porta a una cartella non è una cartella.
fn cartelle_vere(dove: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dove).into_iter().flatten().flatten().filter(|v| v.file_type().is_ok_and(|t| t.is_dir())).map(|v| v.path())
}

fn e_un_app(via: &Path) -> bool {
    via.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))
}

/// L'elenco, per nome. Le app di Apple e Orbita non ci sono: non si toccano.
pub fn elenca(cartelle: &[PathBuf], leggi: &dyn Fn(&Path) -> Option<InfoApp>) -> Vec<Installata> {
    let mut elenco: Vec<Installata> = trova(cartelle)
        .into_iter()
        .filter_map(|via| {
            let info = leggi(&via).unwrap_or_default();
            let id = info.id.to_lowercase();
            if id.starts_with("com.apple.") || id.starts_with("com.orbita.") {
                return None;
            }
            let nome = via.file_stem()?.to_string_lossy().into_owned();
            Some(Installata { nome, id: info.id, versione: info.versione, editore: info.editore, via, ..Default::default() })
        })
        .collect();
    elenco.sort_by_cached_key(|a| (a.nome.to_lowercase(), a.via.clone()));
    elenco
}

/// Chi ha firmato l'app, da quello che scrive `codesign -dvv`. Di quelle dell'App Store non c'è.
pub fn editore_della_firma(uscita: &str) -> Option<String> {
    let nome = uscita.lines().find_map(|r| r.strip_prefix("Authority=Developer ID Application: "))?;
    // In fondo, tra parentesi, c'è il codice della squadra.
    Some(nome.rsplit_once(" (").map_or(nome, |(prima, _)| prima).trim().to_string())
}

/// «2026-12-30 12:30:00 +0000», come lo scrive `mdls`, in secondi dal 1970. `None` se non c'è o non si capisce.
pub fn data_di_spotlight(testo: &str) -> Option<i64> {
    let (giorno, resto) = testo.trim().split_once(' ')?;
    let ora = resto.strip_suffix(" +0000")?;
    let numeri = |t: &str, segno: char| t.split(segno).map(|n| n.parse::<i64>().ok()).collect::<Option<Vec<_>>>();
    let (&[anno, mese, di], &[ore, minuti, secondi]) = (numeri(giorno, '-')?.as_slice(), numeri(ora, ':')?.as_slice()) else { return None };
    if !(1..=12).contains(&mese) || !(1..=31).contains(&di) || !(0..24).contains(&ore) || !(0..60).contains(&minuti) || !(0..61).contains(&secondi) {
        return None;
    }
    // Il conto dei giorni del calendario gregoriano, con l'anno che comincia a marzo.
    let anno = if mese <= 2 { anno - 1 } else { anno };
    let (secolo, nel_secolo) = (anno.div_euclid(400), anno.rem_euclid(400));
    let nel_anno = (153 * ((mese + 9) % 12) + 2) / 5 + di - 1;
    let giorni = secolo * 146_097 + nel_secolo * 365 + nel_secolo / 4 - nel_secolo / 100 + nel_anno - 719_468;
    Some(giorni * 86_400 + ore * 3600 + minuti * 60 + secondi)
}

#[cfg(target_os = "macos")]
pub use di_macos::{copie, firma, icona, info_app, programma_di, ultimo_uso};
#[cfg(target_os = "macos")]
pub(crate) use di_macos::{plist, plist_dice_si};

#[cfg(target_os = "macos")]
mod di_macos {
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
    use objc2_foundation::{NSArray, NSDataBase64EncodingOptions, NSDictionary, NSMutableDictionary, NSNumber, NSObject, NSString, NSURL};
    use orbita_platform::{InfoApp, comando::chiedi};
    use std::{
        path::{Path, PathBuf},
        time::Duration,
    };

    const PAZIENZA: Duration = Duration::from_secs(10);

    /// Il testo scritto sotto ogni voce di un plist, in uno dei due formati. Di un elenco, il primo.
    pub(crate) fn plist(via: &Path) -> Option<impl Fn(&str) -> Option<String> + use<>> {
        let dove = NSURL::from_file_path(via)?;
        // SAFETY: legge il file e basta. Se non è un dizionario risponde niente.
        let d = unsafe { NSMutableDictionary::<NSString, NSObject>::dictionaryWithContentsOfURL(&dove) }?;
        Some(move |chiave: &str| {
            let testo = match d.objectForKey(&NSString::from_str(chiave))?.downcast::<NSString>() {
                Ok(testo) => testo,
                Err(altro) => {
                    let elenco = altro.downcast::<NSArray>().ok()?;
                    (elenco.count() > 0).then(|| elenco.objectAtIndex(0))?.downcast::<NSString>().ok()?
                }
            };
            Some(testo.to_string())
        })
    }

    /// Vero se sotto quella voce c'è scritto «sì».
    pub(crate) fn plist_dice_si(via: &Path, chiave: &str) -> bool {
        let si = || {
            let dove = NSURL::from_file_path(via)?;
            // SAFETY: legge il file e basta.
            let d = unsafe { NSMutableDictionary::<NSString, NSObject>::dictionaryWithContentsOfURL(&dove) }?;
            Some(d.objectForKey(&NSString::from_str(chiave))?.downcast::<NSNumber>().ok()?.as_bool())
        };
        si() == Some(true)
    }

    /// Cosa dice di sé. `None` se il suo `Info.plist` non c'è o non si capisce.
    pub fn info_app(app: &Path) -> Option<InfoApp> {
        let voce = plist(&app.join("Contents/Info.plist"))?;
        Some(InfoApp {
            id: voce("CFBundleIdentifier")?,
            versione: voce("CFBundleShortVersionString").unwrap_or_default(),
            editore: voce("NSHumanReadableCopyright").unwrap_or_default(),
        })
    }

    /// Il programma che una voce di avvio fa partire.
    pub fn programma_di(voce_di_avvio: &Path) -> Option<PathBuf> {
        let voce = plist(voce_di_avvio)?;
        voce("Program").or_else(|| voce("ProgramArguments")).map(PathBuf::from)
    }

    /// Dove sono tutte le app con questo nome interno, secondo macOS.
    pub fn copie(id: &str) -> Vec<PathBuf> {
        let trovate = NSWorkspace::sharedWorkspace().URLsForApplicationsWithBundleIdentifier(&NSString::from_str(id));
        trovate.iter().filter_map(|u| u.to_file_path()).collect()
    }

    /// Chi l'ha firmata. `codesign` la legge soltanto.
    pub fn firma(app: &Path) -> Option<String> {
        let u = chiedi(Path::new("/usr/bin/codesign"), &["-dvv", app.to_str()?], PAZIENZA).ok()?;
        super::editore_della_firma(&String::from_utf8_lossy(&u.errori))
    }

    /// La sua icona, in PNG scritto in base64. La sa il sistema, anche quando l'app non ha un file `.icns`.
    pub fn icona(app: &Path) -> Option<String> {
        let immagine = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(app.to_str()?));
        let misure = NSBitmapImageRep::imageRepsWithData(&*immagine.TIFFRepresentation()?);
        // Ce ne sono di tante grandezze: la più piccola che basta a uno schermo fitto.
        let tutte = misure.iter().filter_map(|m| m.downcast::<NSBitmapImageRep>().ok());
        let scelta = tutte.min_by_key(|m| (m.pixelsWide() < 64, m.pixelsWide().abs_diff(64)))?;
        // SAFETY: nessuna proprietà da passare.
        let png = unsafe { scelta.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.base64EncodedStringWithOptions(NSDataBase64EncodingOptions(0)).to_string())
    }

    /// L'ultima volta che è stata aperta, per Spotlight.
    pub fn ultimo_uso(app: &Path) -> Option<i64> {
        let u = chiedi(Path::new("/usr/bin/mdls"), &["-raw", "-name", "kMDItemLastUsedDate", app.to_str()?], PAZIENZA).ok()?;
        super::data_di_spotlight(&String::from_utf8_lossy(&u.testo))
    }

    #[cfg(test)]
    mod prove {
        use super::*;
        use std::{fs, process::Command};

        const PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.ditta.prova</string>
<key>CFBundleShortVersionString</key><string>2.5</string>
<key>NSHumanReadableCopyright</key><string>Copyright Ditta</string>
<key>ProgramArguments</key><array><string>/Applications/Prova.app/Contents/MacOS/aiuto</string><string>--piano</string></array>
</dict></plist>
"#;

        #[test]
        fn legge_un_plist_scritto_nei_due_modi() {
            let d = tempfile::tempdir().unwrap();
            let app = d.path().join("Prova.app");
            fs::create_dir_all(app.join("Contents")).unwrap();
            let plist = app.join("Contents/Info.plist");
            fs::write(&plist, PLIST).unwrap();
            let attesa = InfoApp { id: "com.ditta.prova".into(), versione: "2.5".into(), editore: "Copyright Ditta".into() };
            assert_eq!(info_app(&app), Some(attesa.clone()));
            assert_eq!(programma_di(&plist), Some("/Applications/Prova.app/Contents/MacOS/aiuto".into()));
            // Le app vere lo hanno quasi sempre in formato binario.
            assert!(Command::new("/usr/bin/plutil").args(["-convert", "binary1"]).arg(&plist).status().unwrap().success());
            assert_eq!(info_app(&app), Some(attesa));
            fs::write(&plist, "non è un plist").unwrap();
            assert_eq!(info_app(&app), None);
        }

        /// Le macchine di GitHub hanno diverse app di altri: qui si vede che l'elenco le legge davvero.
        #[test]
        fn l_elenco_vero_non_ha_app_di_apple() {
            let casa = PathBuf::from(std::env::var_os("HOME").unwrap());
            let trovate = super::super::elenca(&super::super::cartelle_app(&casa), &info_app);
            for a in &trovate {
                println!("{} | {} | {:?} | {:?}", a.nome, a.id, firma(&a.via), ultimo_uso(&a.via));
                assert!(!a.id.to_lowercase().starts_with("com.apple."), "{}", a.nome);
            }
        }

        #[test]
        fn di_un_app_di_sistema_si_leggono_nome_interno_e_copie() {
            let calcolatrice = Path::new("/System/Applications/Calculator.app");
            assert_eq!(info_app(calcolatrice).map(|i| i.id).as_deref(), Some("com.apple.calculator"));
            assert!(copie("com.apple.calculator").iter().any(|c| c.ends_with("Calculator.app")));
            // È firmata da Apple, non con un certificato da sviluppatore.
            assert_eq!(firma(calcolatrice), None);
            let png = icona(calcolatrice).unwrap();
            // «\x89PNG» in base64, e piccola abbastanza da stare in un elenco.
            assert!(png.starts_with("iVBORw0KGgo") && png.len() < 40_000, "{}", png.len());
            // Può non essere mai stata aperta: basta che non si inventi niente.
            assert!(ultimo_uso(calcolatrice).is_none_or(|q| q > 0));
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Un'app finta: nel suo `Info.plist` c'è solo il nome interno.
    fn app(dove: &Path, nome: &str, id: &str) -> PathBuf {
        let via = dove.join(nome);
        fs::create_dir_all(via.join("Contents")).unwrap();
        fs::write(via.join("Contents/Info.plist"), id).unwrap();
        via
    }

    fn leggi(app: &Path) -> Option<InfoApp> {
        let id = fs::read_to_string(app.join("Contents/Info.plist")).ok()?;
        (!id.starts_with('<')).then(|| InfoApp { id, versione: "1.0".into(), editore: "Ditta".into() })
    }

    // Con i collegamenti di Unix: su Windows questa parte non gira mai.
    #[cfg(unix)]
    #[test]
    fn trova_le_app_anche_in_una_sottocartella() {
        let d = tempfile::tempdir().unwrap();
        let (sistema, mie) = (d.path().join("Applications"), d.path().join("casa/Applications"));
        let uno = app(&sistema, "Uno.app", "com.ditta.uno");
        let due = app(&sistema.join("Ditta 2026"), "Due.app", "com.ditta.due");
        let tre = app(&mie, "Tre.APP", "com.ditta.tre");
        // Due livelli sotto, dentro un'altra app e dietro un collegamento: no.
        app(&sistema.join("a/b"), "Fondo.app", "com.ditta.fondo");
        app(&uno.join("Contents"), "Dentro.app", "com.ditta.dentro");
        std::os::unix::fs::symlink(&uno, sistema.join("Scorciatoia.app")).unwrap();
        std::os::unix::fs::symlink(&mie, sistema.join("Altrove")).unwrap();
        fs::write(sistema.join("Finta.app"), "un file, non un'app").unwrap();

        let mut trovate = trova(&[sistema, mie, d.path().join("non c'è")]);
        trovate.sort();
        let mut attese = vec![uno, due, tre];
        attese.sort();
        assert_eq!(trovate, attese);
    }

    #[test]
    fn le_app_di_apple_e_orbita_non_ci_sono() {
        let d = tempfile::tempdir().unwrap();
        app(d.path(), "Safari.app", "com.apple.Safari");
        app(d.path(), "Pages.app", "COM.APPLE.iWork.Pages");
        app(d.path(), "Orbita.app", "com.orbita.desktop");
        app(d.path(), "Mela.app", "com.applesauce.mela");
        let nomi: Vec<_> = elenca(&[d.path().to_path_buf()], &leggi).into_iter().map(|a| a.nome).collect();
        assert_eq!(nomi, ["Mela"]);
    }

    #[test]
    fn un_info_plist_rotto_non_ferma_l_elenco() {
        let d = tempfile::tempdir().unwrap();
        app(d.path(), "Rotta.app", "<non si capisce");
        let buona = app(d.path(), "Buona.app", "com.ditta.buona");
        let trovate = elenca(&[d.path().to_path_buf()], &leggi);
        assert_eq!(trovate.len(), 2);
        assert_eq!(trovate[0], Installata { nome: "Buona".into(), id: "com.ditta.buona".into(), versione: "1.0".into(), editore: "Ditta".into(), via: buona, ..Default::default() });
        // Senza nome interno si vede lo stesso, ma di lei non si toccherà altro che l'app.
        assert_eq!((trovate[1].nome.as_str(), trovate[1].id.as_str()), ("Rotta", ""));
    }

    #[test]
    fn l_editore_si_legge_dalla_firma() {
        let uscita = "Executable=/Applications/X.app/Contents/MacOS/X\nAuthority=Developer ID Application: Spotify AB (2FNC3A47ZF)\nAuthority=Developer ID Certification Authority\nAuthority=Apple Root CA\n";
        assert_eq!(editore_della_firma(uscita).as_deref(), Some("Spotify AB"));
        // Dall'App Store il nome di chi l'ha fatta nella firma non c'è.
        assert_eq!(editore_della_firma("Authority=Apple Mac OS Application Signing\nAuthority=Apple Root CA\n"), None);
        assert_eq!(editore_della_firma("code object is not signed at all"), None);
        assert_eq!(editore_della_firma("Authority=Developer ID Application: Tizio (Caio) Srl (AB12CD34EF)").as_deref(), Some("Tizio (Caio) Srl"));
    }

    #[test]
    fn l_ultimo_utilizzo_si_legge_dalla_data_di_spotlight() {
        assert_eq!(data_di_spotlight("1970-01-02 00:00:01 +0000"), Some(86_401));
        assert_eq!(data_di_spotlight("2026-12-30 12:30:00 +0000"), Some(1_798_633_800));
        assert_eq!(data_di_spotlight("2024-02-29 00:00:00 +0000"), Some(1_709_164_800));
        for no in ["(null)", "", "2026-13-01 00:00:00 +0000", "ieri", "2026-12-30 12:30:00 +0200"] {
            assert_eq!(data_di_spotlight(no), None, "{no}");
        }
    }
}
