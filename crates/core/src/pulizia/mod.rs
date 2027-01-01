//! Cosa si può togliere, e come. Solo tre funzioni toccano il disco: [`esegui`] porta nel Cestino, [`rimetti`] riporta indietro,
//! [`elimina`] toglie per sempre quello che nel Cestino ce l'ha messo Orbita. Tutto il resto guarda.

mod candidati;
mod consiglio;
mod esecuzione;
mod grandi;
mod piano;
mod posti;
mod protetti;
mod registro;
mod regole;
mod ritorno;

pub use candidati::{Candidato, candidati};
pub use consiglio::{Consiglio, Cosa, Perche, consiglia};
pub use esecuzione::{Esito, Riepilogo, VoceFatta, esegui};
pub use grandi::{Grande, Grandi, grandi};
pub(crate) use candidati::{NON_SI_SA, recenti};
pub(crate) use protetti::{Nomi, di_chi_e};
pub use piano::{Adesso, CopiaCheResta, NientePiano, Piani, Piano, Salto, VocePiano, prepara, si_puo_togliere};
pub(crate) use piano::{Legati, controlla};
pub use posti::{Posti, percorso_vero};
pub use protetti::{Divieto, Identita, Motivo, Protetti};
pub use registro::{CambioAvvio, Nuova, Operazione, Registro, Stato, VoceRegistro};
pub use ritorno::{Eliminazione, Resta, Ritorno, VoceTornata, elimina, rimetti};
pub use regole::{Lette, Livello, Regola, Sistema, leggi_regole, regole, tutte_le_regole};

use orbita_platform::{Aperta, Guardata, IdFile, Lettore};
use std::{io, path::Path};

/// Chi c'è adesso in quel posto. `None` se non c'è niente, o se per arrivarci si passa da un collegamento.
pub fn chi_c_e(via: &Path) -> io::Result<Option<IdFile>> {
    match guarda(via) {
        Ok(g) => Ok(g.and_then(|g| g.voce.id)),
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Il percorso come lo scrive il disco, con le sue maiuscole. `None` se non c'è, o se per arrivarci si passa da un collegamento.
pub fn nome_sul_disco(via: &Path) -> Option<std::path::PathBuf> {
    guarda(via).ok().flatten().map(|g| g.via)
}

/// Un file com'è adesso, senza seguire collegamenti. `None` se nel percorso ce n'è uno.
pub(crate) fn guarda(via: &Path) -> io::Result<Option<Guardata>> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::guarda(via);
    #[cfg(windows)]
    return orbita_platform_windows::guarda(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    orbita_platform::guarda_normale(via)
}

/// Sta in una cartella uguale su più computer? Toglierlo da qui lo toglierebbe da tutti.
fn sincronizzato(via: &Path) -> io::Result<bool> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::sincronizzato(via);
    #[cfg(windows)]
    return orbita_platform_windows::sincronizzato(via);
    #[cfg(not(any(target_os = "macos", windows)))]
    via.symlink_metadata().map(|_| false)
}

/// I programmi aperti. `None` se il sistema non lo dice.
fn aperte() -> Option<Vec<Aperta>> {
    #[cfg(target_os = "macos")]
    return Some(orbita_platform_macos::aperte());
    #[cfg(windows)]
    return orbita_platform_windows::aperte().ok();
    #[cfg(not(any(target_os = "macos", windows)))]
    Some(Vec::new())
}

/// C'è un'app con questo nome interno? `None` se il sistema non lo dice.
pub fn installata(chi: &str) -> Option<bool> {
    #[cfg(target_os = "macos")]
    return Some(orbita_platform_macos::installata(chi));
    #[cfg(not(target_os = "macos"))]
    {
        // Le uniche cartelle con il nome di un'app che le regole riconoscono sono quelle del Mac.
        let _ = chi;
        None
    }
}

/// Più lento di quello dell'analisi: dice anche quanto spazio torna togliendo ogni file.
fn lettore_preciso() -> &'static dyn Lettore {
    #[cfg(target_os = "macos")]
    return &orbita_platform_macos::LettorePreciso;
    #[cfg(windows)]
    return &orbita_platform_windows::LettorePreciso;
    #[cfg(not(any(target_os = "macos", windows)))]
    &orbita_platform::LettoreNormale
}
