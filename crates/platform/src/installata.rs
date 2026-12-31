//! Un'app installata, come la raccontano i due sistemi.

use std::path::PathBuf;

/// Quello che un'app di Mac dice di sé nel suo `Info.plist`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfoApp {
    pub id: String,
    pub versione: String,
    pub editore: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Installata {
    pub nome: String,
    /// Su Mac il nome interno, su Windows quello della sua voce nel registro. Vuoto se l'app non lo dice.
    pub id: String,
    pub versione: String,
    pub editore: String,
    /// Su Mac l'app, su Windows la cartella in cui è installata, se si sa.
    pub via: PathBuf,
    /// Solo Windows: quanto dice di pesare, e come si disinstalla.
    pub peso: u64,
    pub rimozione: Option<Rimozione>,
}

/// Il programma di rimozione di un'app di Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rimozione {
    /// Un pacchetto di Windows Installer, con il suo codice.
    Msi(String),
    /// Il comando scritto da chi l'ha installata.
    Comando(String),
}
