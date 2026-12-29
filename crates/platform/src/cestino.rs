//! Il Cestino del sistema, visto da Orbita: ci sposta qualcosa, lo rimette a posto, o lo elimina da lì.

use crate::IdFile;
use std::{io, path::{Path, PathBuf}};

/// Perché non si è potuto fare. Quello che si voleva spostare è rimasto intero dov'era.
#[derive(Debug)]
pub enum Rifiuto {
    /// Un programma lo sta usando.
    InUso,
    SenzaPermesso,
    /// Il Cestino è spento, o è più piccolo di così, o su questo disco non c'è.
    NonCiSta,
    /// Dove stava prima adesso c'è altro: non si scrive sopra.
    Occupato,
    Sparito,
    Altro(io::Error),
}

impl From<io::Error> for Rifiuto {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::NotFound => Rifiuto::Sparito,
            io::ErrorKind::PermissionDenied => Rifiuto::SenzaPermesso,
            io::ErrorKind::AlreadyExists | io::ErrorKind::DirectoryNotEmpty => Rifiuto::Occupato,
            io::ErrorKind::ResourceBusy | io::ErrorKind::ExecutableFileBusy => Rifiuto::InUso,
            _ => Rifiuto::Altro(e),
        }
    }
}

impl From<io::ErrorKind> for Rifiuto {
    fn from(e: io::ErrorKind) -> Self {
        io::Error::from(e).into()
    }
}

pub trait Cestino: Send + Sync {
    /// Si può guardare dentro? Se no non si potrebbe nemmeno rimettere a posto: allora non ci si sposta niente.
    fn pronto(&self) -> Result<(), Rifiuto>;

    /// Dice dove si trova adesso. O va tutto, o non si muove niente.
    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto>;

    /// Non scrive mai sopra a qualcosa.
    fn rimetti(&self, dove: &Path, via: &Path) -> Result<(), Rifiuto>;

    /// Solo dentro il Cestino, e senza seguire collegamenti. Può fermarsi a metà: quello che resta è ancora nel Cestino.
    fn elimina(&self, dove: &Path) -> Result<(), Rifiuto>;

    /// Chi c'è in quel posto del Cestino. `None` se non c'è niente.
    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>>;

    /// Cerca nel Cestino una cosa che prima stava in `via`. `None` se non la trova.
    fn cerca(&self, id: IdFile, via: &Path) -> Option<PathBuf>;
}
