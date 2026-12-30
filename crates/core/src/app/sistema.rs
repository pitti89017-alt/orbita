//! Quello che sulle app si chiede al sistema. Su un sistema che non è né Mac né Windows di app non ce ne sono.

use super::DaTogliere;
use orbita_platform::{Installata, Rimozione};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Le cartelle in cui stanno le app del Mac.
pub fn cartelle_app(personale: &Path) -> [PathBuf; 2] {
    [PathBuf::from("/Applications"), personale.join("Applications")]
}

/// Le app installate, in ordine di nome. Le parti del sistema non ci sono.
pub fn installate(personale: &Path) -> Vec<Installata> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::installate::elenca(&cartelle_app(personale), &orbita_platform_macos::installate::info_app);
    #[cfg(windows)]
    {
        let _ = personale;
        let mut tutte = orbita_platform_windows::installate::installate();
        tutte.sort_by_cached_key(|a| (a.nome.to_lowercase(), a.id.clone()));
        tutte
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = personale;
        Vec::new()
    }
}

/// L'ultima volta che è stata aperta, in secondi dal 1970. Solo sul Mac, e non sempre.
pub fn ultimo_uso(app: &Path) -> Option<i64> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::installate::ultimo_uso(app);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        None
    }
}

/// Chi ha firmato l'app del Mac.
pub fn firma(app: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::installate::firma(app);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        None
    }
}

/// La sua icona, in PNG scritto in base64. Solo sul Mac.
pub fn icona(app: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::installate::icona(app);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        None
    }
}

/// Dove sono le altre app con lo stesso nome interno: nell'elenco, o altrove secondo il sistema (`note`).
/// Quelle nel Cestino non contano, e nemmeno le copie che macOS fa per sé quando apre un'app appena scaricata.
pub fn altre_copie(app: &Path, id: &str, tutte: &[Installata], note: &[PathBuf]) -> Vec<PathBuf> {
    if id.is_empty() {
        return Vec::new();
    }
    let piano = |v: &Path| v.to_string_lossy().to_lowercase();
    let buttata = |v: &str| ["/.trash/", "/.trashes/", "/apptranslocation/"].iter().any(|p| v.contains(p));
    let mut viste = vec![piano(app)];
    let in_elenco = tutte.iter().filter(|a| a.id.eq_ignore_ascii_case(id)).map(|a| &a.via);
    in_elenco.chain(note).filter(|v| {
        let v = piano(v);
        let nuova = !buttata(&v) && !viste.contains(&v);
        viste.push(v);
        nuova
    }).cloned().collect()
}

/// Cosa si apre per disinstallare un'app del Mac, e dove sono le sue altre copie. `None` se non è in una cartella delle app.
pub fn da_togliere(personale: &Path, app: &Installata, tutte: &[Installata]) -> (Option<DaTogliere>, Vec<PathBuf>) {
    #[cfg(target_os = "macos")]
    let (note, agenti) = {
        use orbita_platform_macos::installate::{copie, programma_di};
        let voci = fs::read_dir(personale.join("Library/LaunchAgents")).into_iter().flatten().flatten().map(|v| v.path());
        let agenti: Vec<_> = voci.filter(|v| v.extension().is_some_and(|e| e == "plist")).filter_map(|v| programma_di(&v).map(|p| (v, p))).collect();
        (if app.id.is_empty() { Vec::new() } else { copie(&app.id) }, agenti)
    };
    #[cfg(not(target_os = "macos"))]
    let (note, agenti): (Vec<PathBuf>, Vec<(PathBuf, PathBuf)>) = Default::default();
    let altre = altre_copie(&app.via, &app.id, tutte, &note);
    (DaTogliere::nuova(personale, &app.via, &app.id, &cartelle_app(personale), &altre, &agenti), altre)
}

/// Il programma di rimozione che alcune app del Mac portano con sé, dentro o accanto.
pub fn disinstallatore(app: &Path, cartelle: &[PathBuf]) -> Option<PathBuf> {
    let nome = |v: &Path| v.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let di_rimozione = |v: &Path| v.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) && ["uninstall", "disinstalla"].iter().any(|p| nome(v).contains(p));
    if di_rimozione(app) {
        return None;
    }
    let in_cartella = |dove: PathBuf| fs::read_dir(dove).into_iter().flatten().flatten().filter(|v| v.file_type().is_ok_and(|t| t.is_dir())).map(|v| v.path());
    // Dentro l'app, dove di solito lo mettono.
    let dentro = ["Contents", "Contents/Resources", "Contents/MacOS", "Contents/Helpers"].iter().flat_map(|p| in_cartella(app.join(p))).filter(|v| di_rimozione(v));
    if let Some(trovato) = dentro.min() {
        return Some(trovato);
    }
    let su = app.parent()?;
    // Accanto deve dire di chi è, e il nome dev'essere proprio quello: «Go» non è «Google Drive».
    let senza = |testo: &str| {
        let mut resto: String = testo.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
        for parola in ["disinstallatore", "disinstalla", "uninstaller", "uninstall"] {
            resto = resto.replace(parola, "");
        }
        resto
    };
    let chi = |v: &Path| senza(&v.file_stem().unwrap_or_default().to_string_lossy());
    let (suo, cartella) = (chi(app), senza(&su.file_name().unwrap_or_default().to_string_lossy()));
    // Uno che dice solo «Uninstaller», o il nome della cartella, è suo solo se lì dentro c'è soltanto lei.
    // In «Applicazioni» e in «Utility» le app non c'entrano una con l'altra.
    let di_app = |v: &Path| v.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) && !di_rimozione(v);
    let tutta_sua = !cartelle.iter().any(|c| c == su) && cartella != "utilities" && in_cartella(su.into()).filter(|v| di_app(v)).count() == 1;
    in_cartella(su.into()).filter(|v| {
        let di = chi(v);
        di_rimozione(v) && ((!suo.is_empty() && di == suo) || (tutta_sua && (di.is_empty() || di == cartella)))
    }).min()
}

/// Mostra una cartella nel Finder o in Esplora file. Un'app del Mac, invece, la avvia.
pub fn apri(via: &Path) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::apri_cartella(via);
    #[cfg(windows)]
    return orbita_platform_windows::apri_cartella(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = via;
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Windows: il comando di rimozione come verrà avviato, da mostrare prima. `None` se non si capisce senza indovinare.
pub fn comando_di_rimozione(r: &Rimozione) -> Option<String> {
    #[cfg(windows)]
    {
        use orbita_platform_windows::installate::{comando, system32};
        let (programma, resto) = comando(r, &system32()?)?;
        Some(format!("\"{}\" {resto}", programma.display()).trim_end().to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = r;
        None
    }
}

/// Windows: avvia il programma di rimozione, senza passare da un interprete di comandi. Le domande le fa lui.
pub fn avvia_rimozione(r: &Rimozione) -> io::Result<()> {
    #[cfg(windows)]
    {
        use orbita_platform_windows::installate::{avvia, comando, system32};
        let sistema = system32().ok_or(io::ErrorKind::NotFound)?;
        let (programma, resto) = comando(r, &sistema).ok_or(io::ErrorKind::InvalidInput)?;
        avvia(&programma, &resto)
    }
    #[cfg(not(windows))]
    {
        let _ = r;
        Err(io::ErrorKind::Unsupported.into())
    }
}
