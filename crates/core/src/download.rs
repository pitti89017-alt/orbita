//! La cartella Download: cosa c'è, di che tipo, quanto pesa e da quando, e cosa succederebbe togliendone un pezzo.
//! Qui non si tocca niente: si sposta solo con [`crate::pulizia::esegui`].

use crate::{
    Controllo, IdNodo, Progresso, analizza, lavoratori,
    pulizia::{Adesso, Divieto, Identita, Legati, NON_SI_SA, NientePiano, Nomi, Piano, Posti, Protetti, Salto, VocePiano, controlla, guarda, percorso_vero, recenti},
};
use orbita_platform::{Installata, Lettore, Tipo, Voce};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Categoria {
    Cartella,
    Installer,
    Archivio,
    Documento,
    Immagine,
    Video,
    Audio,
    Altro,
}

const ESTENSIONI: &[(Categoria, &[&str])] = &[
    (Categoria::Installer, &["dmg", "pkg", "xip", "exe", "msi", "msix", "appx", "msixbundle", "appxbundle"]),
    (Categoria::Archivio, &["zip", "rar", "7z", "tar", "gz", "tgz", "bz2", "xz", "zst", "iso", "img"]),
    (Categoria::Documento, &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "txt", "rtf", "csv", "md", "epub", "pages", "numbers", "key"]),
    (Categoria::Immagine, &["jpg", "jpeg", "png", "gif", "heic", "heif", "webp", "tif", "tiff", "bmp", "svg", "psd", "raw", "dng", "cr2", "nef", "arw"]),
    (Categoria::Video, &["mp4", "m4v", "mov", "mkv", "avi", "webm", "wmv", "flv", "mpg", "mpeg", "m2ts", "mts"]),
    (Categoria::Audio, &["mp3", "m4a", "wav", "flac", "aac", "ogg", "opus", "aif", "aiff", "wma"]),
];

/// Quello che i sistemi lasciano per conto loro, oltre ai nomi che cominciano col punto.
const DI_SISTEMA: &[&str] = &["desktop.ini", "thumbs.db"];

/// Parole che nel nome di un installer dicono per quale computer è, non di chi è.
const CONTORNO: &[&str] = &[
    "setup", "installer", "install", "mac", "macos", "osx", "darwin", "win", "win32", "win64", "windows", "x64", "x86", "arm64", "aarch64", "amd64", "bit", "universal", "intel", "silicon", "applesilicon",
    "latest", "stable", "offline", "online", "web", "user", "system", "full",
];

pub fn categoria(nome: &str) -> Categoria {
    let Some(estensione) = Path::new(nome).extension().and_then(|e| e.to_str()).map(str::to_lowercase) else { return Categoria::Altro };
    ESTENSIONI.iter().find(|(_, tutte)| tutte.contains(&estensione.as_str())).map_or(Categoria::Altro, |(c, _)| *c)
}

/// Un file o una cartella del primo livello.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scaricato {
    pub via: PathBuf,
    pub categoria: Categoria,
    /// Il sito da cui viene, quando il sistema lo sa.
    pub sito: Option<String>,
    /// Spazio occupato sul disco.
    pub peso: u64,
    /// Qualcosa non si è potuto leggere: pesa almeno così.
    pub parziale: bool,
    /// La data più recente che si conosce, in secondi dal 1970. Zero se non si sa.
    pub arrivato: i64,
    /// Perché da qui non si può togliere, per quello che si vede dal nome. Il resto lo guarda l'anteprima.
    pub fermo: Option<Divieto>,
    /// Chi era quando l'elenco è stato letto. `None` se non si è potuto guardare.
    pub identita: Option<Identita>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elenco {
    /// Dal più pesante.
    pub voci: Vec<Scaricato>,
    /// Qualche voce non si è lasciata leggere.
    pub incompleto: bool,
}

/// La cartella Download di chi usa il computer. Su Windows si può spostare: si chiede al sistema.
pub fn cartella(posti: &Posti) -> Option<PathBuf> {
    #[cfg(windows)]
    let via = {
        let _ = posti;
        orbita_platform_windows::cartella_download()?
    };
    #[cfg(not(windows))]
    let via = posti.personale.join("Downloads");
    percorso_vero(&via).ok()
}

/// L'app installata di cui questo file sembra l'installer. È un indizio dal nome: nel dubbio, niente.
pub fn installer_di<'a>(nome: &str, app: &'a [Installata]) -> Option<&'a str> {
    if categoria(nome) != Categoria::Installer {
        return None;
    }
    let cercata = chiave(Path::new(nome).file_stem()?.to_str()?)?;
    app.iter().find(|a| chiave(&a.nome).as_ref() == Some(&cercata)).map(|a| a.nome.as_str())
}

/// Il nome di un programma senza versione, sistema e parole di contorno. `None` se non resta abbastanza.
fn chiave(nome: &str) -> Option<String> {
    // Windows scrive tra parentesi per chi è: «(x64 it)», «(User)».
    let mut dentro = 0;
    let fuori: String = nome
        .chars()
        .filter(|c| {
            dentro += i32::from(*c == '(') - i32::from(*c == ')');
            dentro <= 0 && *c != ')'
        })
        .collect();
    let di_versione = |p: &str| p.strip_prefix('v').unwrap_or(p).chars().all(|c| c.is_ascii_digit());
    // Un numero in testa fa parte del nome («7-Zip»); dopo una parola è la versione.
    let mut parole = false;
    let mut chiave: String = fuori
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| {
            let versione = di_versione(p);
            parole |= !versione;
            !p.is_empty() && !(versione && parole) && !CONTORNO.contains(p)
        })
        .collect();
    // «ChromeSetup», scritto attaccato.
    while let Some(prima) = ["setup", "installer"].iter().find_map(|f| chiave.strip_suffix(f)) {
        chiave = prima.to_string();
    }
    (chiave.chars().count() >= 3).then_some(chiave)
}

/// Quello che c'è nel primo livello di `cartella`, senza i collegamenti. `None` se è stata annullata.
pub fn elenco(cartella: &Path, posti: &Posti, lettore: &dyn Lettore, controllo: &Controllo) -> io::Result<Option<Elenco>> {
    let mut lette: Vec<Voce> = Vec::new();
    let esito = lettore.leggi(cartella, &mut |v| lette.push(v));
    let incompleto = match esito {
        Err(e) if lette.is_empty() => return Err(e),
        esito => esito.is_err(),
    };
    let nomi = Nomi::nuovi(posti);
    let mut viste = HashMap::new();
    let mut voci = Vec::new();
    for v in lette {
        if !controllo.si_continua() {
            return Ok(None);
        }
        let nome = v.nome.to_string_lossy().into_owned();
        let di_sistema = nome.starts_with('.') || DI_SISTEMA.iter().any(|d| d.eq_ignore_ascii_case(&nome));
        if di_sistema || !matches!(v.tipo, Tipo::File | Tipo::Cartella) {
            continue;
        }
        let via = cartella.join(&v.nome);
        let (categoria, peso, parziale, dentro) = match v.tipo {
            // Quello che sta solo nel cloud non si apre.
            Tipo::Cartella if !v.solo_cloud => match analizza(&via, lettore, lavoratori(), controllo, &Progresso::default()) {
                Ok(e) => (Categoria::Cartella, e.totale.occupata, e.illeggibili > 0, recenti(&e.albero).first().copied().unwrap_or(NON_SI_SA)),
                Err(_) => (Categoria::Cartella, 0, true, NON_SI_SA),
            },
            Tipo::Cartella => (Categoria::Cartella, 0, false, NON_SI_SA),
            _ => (categoria(&nome), v.occupata, false, v.modificata),
        };
        // Se di quello che c'è dentro non si sa la data, della voce non si sa da quando è ferma.
        let arrivato = if dentro == NON_SI_SA { 0 } else { dentro.max(v.modificata).max(arrivo(&via)) };
        let fermo = if v.solo_cloud || v.sincronizzata {
            Some(Divieto::Sincronizzato)
        } else {
            nomi.a_mano(&via).err().or_else(|| match nomi.sincronizzata(&via, &mut viste) {
                Ok(false) => None,
                Ok(true) => Some(Divieto::Sincronizzato),
                Err(e) => Some(Divieto::NonSiLegge(e.kind())),
            })
        };
        // Di un file rimasto nel cloud non si apre niente, nemmeno il segno di dove viene.
        let sito = if v.solo_cloud { None } else { sito(&via) };
        let identita = guarda(&via).ok().flatten().and_then(|g| Some(Identita { id: g.voce.id?, tipo: g.voce.tipo, logica: g.voce.logica, modificata: g.voce.modificata }));
        voci.push(Scaricato { via, categoria, sito, peso, parziale, arrivato, fermo, identita });
    }
    if !controllo.si_continua() {
        return Ok(None);
    }
    voci.sort_by(|a, b| (Reverse(a.peso), &a.via).cmp(&(Reverse(b.peso), &b.via)));
    Ok(Some(Elenco { voci, incompleto }))
}

/// L'anteprima delle voci `scelti`, che sono posizioni in [`Elenco::voci`]: da fuori non arrivano percorsi.
/// Rilegge il disco adesso, e quello che non è più com'era nell'elenco si salta.
pub fn anteprima(voci: &[Scaricato], scelti: &[usize], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Piano, NientePiano> {
    if scelti.iter().any(|s| *s >= voci.len()) {
        return Err(NientePiano::NumeroInventato);
    }
    let scelti: HashSet<usize> = scelti.iter().copied().collect();
    let mut legati = Legati::default();
    let mut piano = Vec::new();
    for (numero, s) in voci.iter().enumerate().filter(|(i, _)| scelti.contains(i)) {
        // Di una cartella basta che sia la stessa: cosa contiene si rilegge, e l'anteprima lo dice.
        let uguale = |i: &Identita| s.identita.is_some_and(|prima| (i.id, i.tipo) == (prima.id, prima.tipo) && (i.tipo == Tipo::Cartella || *i == prima));
        let esito = controlla(&s.via, None, None, &uguale, protetti, adesso, controllo);
        // Se si è annullato a metà, quello che si è letto non è tutto.
        if !controllo.si_continua() {
            return Err(NientePiano::Annullato);
        }
        let (identita, (peso, libera), salto): (_, _, Option<Salto>) = match esito {
            Ok((identita, pesi)) => (Some(identita), pesi.con(&mut legati), None),
            Err(salto) => (None, (s.peso, 0), Some(salto)),
        };
        let trattenuti = if identita.is_some() { peso - libera } else { 0 };
        piano.push(VocePiano { nodo: IdNodo(numero as u32), via: s.via.clone(), regola: None, identita, peso, libera, trattenuti, salto, resta: None });
    }
    Ok(Piano { numero: 0, quando: adesso.quando, voci: piano, app: None })
}

/// Il sito da cui è stato scaricato.
fn sito(via: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::sito(via);
    #[cfg(windows)]
    return orbita_platform_windows::sito(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = via;
        None
    }
}

/// Quando è comparso lì: un file può portare una data più vecchia, quella che aveva da un'altra parte.
fn arrivo(via: &Path) -> i64 {
    let secondi = |t: std::time::SystemTime| t.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs() as i64);
    let creata = fs::symlink_metadata(via).ok().and_then(|m| m.created().ok()).and_then(secondi);
    #[cfg(target_os = "macos")]
    let aggiunta = orbita_platform_macos::aggiunto(via);
    #[cfg(not(target_os = "macos"))]
    let aggiunta: Option<i64> = None;
    creata.into_iter().chain(aggiunta).max().unwrap_or(0)
}
