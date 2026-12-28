//! Quanto è grande il disco e quali volumi se lo dividono.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ruolo {
    /// I file dell'utente e delle app: è l'unico che si percorre.
    Dati,
    /// Il sistema operativo, quando sta in un volume suo.
    Sistema,
    /// Avvio, memoria virtuale, ripristino e simili.
    Servizio,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub nome: String,
    pub punto: PathBuf,
    /// Byte occupati da questo volume.
    pub usati: u64,
    pub ruolo: Ruolo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disco {
    pub capienza: u64,
    pub liberi: u64,
    /// Il volume dei dati c'è sempre, ed è il primo.
    volumi: Vec<Volume>,
}

/// Quello che il sistema sa dire in più, ma con calma: si chiede solo a fine analisi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dettagli {
    /// Istantanee locali di Time Machine. Quanto pesano non si può sapere con un'API pubblica.
    pub istantanee: Option<u32>,
    /// Quanto spazio in più il Finder dà per disponibile, perché macOS può liberarlo da solo.
    pub liberabili: Option<u64>,
}

impl Disco {
    /// `dati` è il volume da percorrere, `altri` quelli che dividono lo stesso spazio.
    pub fn nuovo(capienza: u64, liberi: u64, dati: Volume, altri: Vec<Volume>) -> Disco {
        let mut volumi = vec![Volume { ruolo: Ruolo::Dati, ..dati }];
        volumi.extend(altri);
        Disco { capienza, liberi, volumi }
    }

    pub fn volumi(&self) -> &[Volume] {
        &self.volumi
    }

    /// Lo spazio usato secondo il sistema: è il numero con cui deve tornare ogni conto.
    pub fn usati(&self) -> u64 {
        self.capienza.saturating_sub(self.liberi)
    }

    /// Un percorso come lo conosce chi usa il computer, visto da [`Disco::da_leggere`].
    ///
    /// Su macOS «/Users/anna» e «/System/Volumes/Data/Users/anna» sono la stessa cartella: qui si usa la seconda.
    pub fn da_dentro(&self, via: &Path) -> PathBuf {
        match via.strip_prefix("/") {
            Ok(dentro) if cfg!(unix) => self.da_leggere().join(dentro),
            _ => via.into(),
        }
    }

    /// Il contrario di [`Disco::da_dentro`].
    pub fn da_fuori(&self, via: &Path) -> PathBuf {
        match via.strip_prefix(self.da_leggere()) {
            Ok(dentro) if cfg!(unix) => Path::new("/").join(dentro),
            _ => via.into(),
        }
    }

    /// Da dove comincia l'analisi.
    pub fn da_leggere(&self) -> &Path {
        &self.volumi[0].punto
    }
}
