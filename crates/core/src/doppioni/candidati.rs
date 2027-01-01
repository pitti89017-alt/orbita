//! Dove cercare: i file da un megabyte in su dell'ultima analisi, nelle cartelle dell'utente. Restano fuori i progetti,
//! le raccolte, i programmi, quello che è nascosto e quello che sta solo nel cloud.

use crate::{
    FILE_DA_SOLO, Genere, Lettura, Vista,
    pulizia::{Divieto, Nomi, Posti, percorso_vero},
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Candidato {
    pub via: PathBuf,
    /// Quanto è lungo, in byte: due file uguali lo sono altrettanto.
    pub peso: u64,
    /// Sta in una cartella uguale su più computer: può restare come copia buona, ma non si toglie.
    pub sincronizzato: bool,
}

/// Dove c'è uno di questi c'è un progetto: la storia si fa solo apposta, e vale anche nelle sei cartelle in cima.
const STORIE: &[&str] = &[".git", ".hg", ".svn"];
/// Più in fondo bastano anche questi.
const DI_UN_PROGETTO: &[&str] = &[
    "package.json", "deno.json", "index.html", "cargo.toml", "go.mod", "pom.xml", "build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts", "build.sbt",
    "pyproject.toml", "setup.py", "setup.cfg", "requirements.txt", "pipfile", "pyvenv.cfg", "composer.json", "gemfile", "mix.exs", "pubspec.yaml", "package.swift",
    "cmakelists.txt", "makefile", "node_modules", "projectsettings", "project.godot",
];
/// Cartelle che si rifanno da sole e tengono librerie a migliaia: dentro non si guarda.
const AMBIENTI: &[&str] = &["node_modules", "venv", "site-packages"];
/// Progetti e cataloghi che puntano ai file che hanno accanto, e le librerie dei programmi (`dll`).
const TIPI_ACCANTO: &[&str] = &["sln", "csproj", "vcxproj", "xcodeproj", "xcworkspace", "uproject", "prproj", "aep", "drp", "als", "flp", "indd", "blend", "lrcat", "itl", "musiclibrary", "tvlibrary", "dll", "so", "dylib"];
/// Cartelle che sono un documento solo e che i percorsi protetti non conoscono.
const PACCHETTI: &[&str] = &["scriv"];

/// Le cartelle in cui si cerca, dove le tiene chi usa il computer.
pub fn cartelle(posti: &Posti) -> Vec<PathBuf> {
    #[cfg(windows)]
    let vie = {
        let _ = posti;
        orbita_platform_windows::cartelle_dei_file()
    };
    #[cfg(not(windows))]
    let vie = ["Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures"].map(|n| posti.personale.join(n));
    vie.into_iter().filter_map(|v| percorso_vero(&v).ok()).collect()
}

/// Delle cartelle in cui si cerca, quelle dove non si può guardare: fuori dalla cartella personale, dove non si toglie
/// niente, o fuori dal disco analizzato.
pub fn non_viste(v: &Vista, posti: &Posti, cartelle: &[PathBuf]) -> Vec<PathBuf> {
    let (albero, disco) = (&v.analisi().albero, &v.analisi().disco);
    let personale = percorso_vero(&posti.personale).unwrap_or_else(|_| posti.personale.clone());
    cartelle.iter().filter(|c| !c.starts_with(&personale) || albero.trova_vera(disco, c).is_none()).cloned().collect()
}

/// Dai file dell'ultima analisi: senza un'analisi non si cerca.
pub fn candidati(v: &Vista, posti: &Posti, cartelle: &[PathBuf]) -> Vec<Candidato> {
    candidati_e_chiuse(v, posti, cartelle).0
}

/// Con i candidati, quante cartelle non si sono lasciate leggere.
pub fn candidati_e_chiuse(v: &Vista, posti: &Posti, cartelle: &[PathBuf]) -> (Vec<Candidato>, u64) {
    let (albero, disco) = (&v.analisi().albero, &v.analisi().disco);
    let nomi = Nomi::nuovi(posti);
    let mut da_vedere: Vec<_> = cartelle.iter().filter_map(|c| albero.trova_vera(disco, c)).map(|id| (id, true)).collect();
    // Una cartella dentro un'altra, o arrivata da due strade, si guarda una volta sola.
    let (mut viste, mut sincronizzate, mut trovati, mut chiuse) = (HashSet::new(), HashMap::new(), Vec::new(), 0);
    while let Some((id, in_cima)) = da_vedere.pop() {
        let Some(n) = albero.nodo(id).filter(|n| n.lettura != Lettura::SoloCloud) else { continue };
        // Di una cartella chiusa l'analisi non sa il peso.
        let illeggibile = matches!(n.lettura, Lettura::Chiusa | Lettura::Protetta);
        if n.totali.logica < FILE_DA_SOLO && !illeggibile || !viste.insert(id) {
            continue;
        }
        let Some(via) = albero.via(id).map(|v| disco.da_fuori(&v)) else { continue };
        let nome = n.nome.to_string_lossy().to_lowercase();
        match n.genere {
            Genere::Cartella => {
                if !in_cima && (nome.starts_with('.') || AMBIENTI.contains(&nome.as_str()) || di_tipo(&nome, PACCHETTI)) {
                    continue;
                }
                match (!illeggibile).then(|| da_lasciare(&via, in_cima)).flatten() {
                    Some(false) => da_vedere.extend(albero.figli(id).map(|f| (f, false))),
                    Some(true) => {}
                    None => chiuse += 1,
                }
            }
            Genere::File => {
                let sincronizzato = match nomi.a_mano(&via) {
                    Ok(()) => nomi.sincronizzata(&via, &mut sincronizzate).ok(),
                    Err(Divieto::Sincronizzato) => Some(true),
                    Err(_) => None,
                };
                if let Some(sincronizzato) = sincronizzato {
                    trovati.push(Candidato { via, peso: n.totali.logica, sincronizzato });
                }
            }
            Genere::AltriFile => {}
        }
    }
    (trovati, chiuse)
}

/// Quello che c'è nella cartella dice di non cercarci. I file piccoli nell'analisi non hanno nome: si guarda il disco,
/// e se non si lascia guardare non si cerca: `None`.
fn da_lasciare(cartella: &Path, in_cima: bool) -> Option<bool> {
    for v in fs::read_dir(cartella).ok()? {
        let nome = v.ok()?.file_name().to_string_lossy().to_lowercase();
        if STORIE.contains(&nome.as_str()) || !in_cima && (DI_UN_PROGETTO.contains(&nome.as_str()) || di_tipo(&nome, TIPI_ACCANTO)) {
            return Some(true);
        }
    }
    Some(false)
}

fn di_tipo(nome: &str, tipi: &[&str]) -> bool {
    nome.rsplit_once('.').is_some_and(|(_, e)| tipi.contains(&e))
}
