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
const DI_UN_PROGETTO: &[&str] = &["package.json", "cargo.toml", "go.mod", "pom.xml", "build.gradle", "build.gradle.kts", "pyproject.toml", "composer.json", "gemfile", "package.swift", "cmakelists.txt", "makefile", "node_modules", "projectsettings"];
/// Progetti e cataloghi che puntano ai file che hanno accanto, e le librerie dei programmi (`dll`).
const TIPI_ACCANTO: &[&str] = &["sln", "csproj", "vcxproj", "xcodeproj", "xcworkspace", "uproject", "prproj", "aep", "lrcat", "itl", "musiclibrary", "tvlibrary", "dll"];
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

/// Dai file dell'ultima analisi: senza un'analisi non si cerca.
pub fn candidati(v: &Vista, posti: &Posti, cartelle: &[PathBuf]) -> Vec<Candidato> {
    let (albero, disco) = (&v.analisi().albero, &v.analisi().disco);
    let nomi = Nomi::nuovi(posti);
    let mut da_vedere: Vec<_> = cartelle.iter().filter_map(|c| albero.trova_vera(disco, c)).map(|id| (id, true)).collect();
    // Una cartella dentro un'altra, o arrivata da due strade, si guarda una volta sola.
    let (mut viste, mut sincronizzate, mut trovati) = (HashSet::new(), HashMap::new(), Vec::new());
    while let Some((id, in_cima)) = da_vedere.pop() {
        let Some(n) = albero.nodo(id).filter(|n| n.totali.logica >= FILE_DA_SOLO && n.lettura != Lettura::SoloCloud) else { continue };
        if !viste.insert(id) {
            continue;
        }
        let Some(via) = albero.via(id).map(|v| disco.da_fuori(&v)) else { continue };
        let nome = n.nome.to_string_lossy().to_lowercase();
        match n.genere {
            Genere::Cartella => {
                let chiusa = !in_cima && (nome.starts_with('.') || nome == "node_modules" || di_tipo(&nome, PACCHETTI));
                if !chiusa && !da_lasciare(&via, in_cima) {
                    da_vedere.extend(albero.figli(id).map(|f| (f, false)));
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
    trovati
}

/// Quello che c'è nella cartella dice di non cercarci. I file piccoli nell'analisi non hanno nome: si guarda il disco,
/// e se non si lascia guardare non si cerca.
fn da_lasciare(cartella: &Path, in_cima: bool) -> bool {
    let Ok(voci) = fs::read_dir(cartella) else { return true };
    voci.into_iter().any(|v| {
        let Ok(v) = v else { return true };
        let nome = v.file_name().to_string_lossy().to_lowercase();
        STORIE.contains(&nome.as_str()) || !in_cima && (DI_UN_PROGETTO.contains(&nome.as_str()) || di_tipo(&nome, TIPI_ACCANTO))
    })
}

fn di_tipo(nome: &str, tipi: &[&str]) -> bool {
    nome.rsplit_once('.').is_some_and(|(_, e)| tipi.contains(&e))
}
