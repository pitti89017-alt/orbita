//! Contratto comune ai due sistemi: come si legge una cartella, senza mai modificarla, e come si usa il Cestino.

mod avvio;
mod cestino;
#[cfg(unix)]
pub mod comando;
mod data;
mod disco;
pub mod docker;
mod identita;
mod installata;
mod origine;
pub mod strumento;

pub use avvio::{Origine, VoceAvvio};
pub use origine::{sito_di, sito_di_elenco, sito_di_zona};
#[cfg(unix)]
pub use cestino::elimina_da_qui;
pub use cestino::{Cestino, Rifiuto};
pub use data::DataCartella;
pub use disco::{Dettagli, Disco, Ruolo, Volume};
pub use identita::{Guardata, guarda_normale};
pub use installata::{InfoApp, Installata, Rimozione};
use std::{ffi::OsString, fs, io, path::Path, time::{Duration, UNIX_EPOCH}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    File,
    Cartella,
    /// Collegamento simbolico o junction: si conta ma non si segue mai.
    Collegamento,
    /// Una cartella su cui è collegato un altro disco: si conta ma non ci si entra mai. Su Windows è una junction.
    Montata,
    Altro,
}

/// Identità di un file sul disco. Due nomi con la stessa identità sono lo stesso file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdFile {
    pub volume: u64,
    pub file: u128,
}

impl IdFile {
    /// È lo stesso file anche se in mezzo il computer si è riavviato? Su Mac il numero del disco vale solo finché il disco
    /// resta collegato: si guarda quello del file, che non viene mai riusato. Su Windows restano tutti e due.
    pub fn e_ancora(self, prima: IdFile) -> bool {
        self.file == prima.file && (cfg!(not(windows)) || self.volume == prima.volume)
    }
}

#[derive(Debug, Clone)]
pub struct Voce {
    pub nome: OsString,
    pub tipo: Tipo,
    /// Dimensione dichiarata dal file.
    pub logica: u64,
    /// Spazio realmente occupato sul disco. Se il sistema non lo dice, è uguale a `logica`.
    pub occupata: u64,
    /// Secondi dal 1970.
    pub modificata: i64,
    pub id: Option<IdFile>,
    /// Quanti nomi ha il file (hard link). 0 se il sistema non lo dice durante la lettura.
    pub nomi: u32,
    /// Il contenuto non è sul computer: aprirlo lo scaricherebbe.
    pub solo_cloud: bool,
    /// Un programma la tiene uguale su più computer. Si vede solo su Windows, e solo leggendo la cartella che la contiene:
    /// aperta da sola, Windows nasconde il segno. Di un percorso lo dice `sincronizzato`.
    pub sincronizzata: bool,
    /// Copie con lo stesso codice, sullo stesso volume, occupano lo spazio una volta sola.
    pub clone: Option<u64>,
    /// Byte che tornano davvero se il file si elimina: quelli divisi con copie e istantanee restano occupati.
    /// Manca se il sistema non lo dice, o se chi legge non l'ha chiesto.
    pub privata: Option<u64>,
}

/// Un programma aperto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aperta {
    /// Come lo chiama chi lo usa.
    pub nome: String,
    /// Su Mac il nome interno, su Windows quello del file.
    pub chi: String,
}

/// Il primo errore incontrato leggendo le voci di una cartella: le altre voci passano lo stesso, e alla fine si dice.
#[derive(Default)]
pub struct PrimoErrore(Option<io::Error>);

impl PrimoErrore {
    /// Un file sparito tra l'elenco e la lettura è normale su un computer acceso, e non conta.
    pub fn segna(&mut self, e: io::Error) {
        if e.kind() != io::ErrorKind::NotFound {
            self.0.get_or_insert(e);
        }
    }

    pub fn esito(self) -> io::Result<()> {
        self.0.map_or(Ok(()), Err)
    }
}

pub trait Lettore: Send + Sync {
    fn nome(&self) -> &'static str;

    /// Passa a `per_ogni` ogni voce di `cartella`, senza entrare nelle sottocartelle.
    ///
    /// L'errore dice che la cartella, o anche una sola sua voce, non si è letta: le voci già passate restano buone.
    fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()>;
}

/// Lettura con la libreria standard: una richiesta al sistema per ogni file. Funziona ovunque.
pub struct LettoreNormale;

impl Lettore for LettoreNormale {
    fn nome(&self) -> &'static str {
        "normale"
    }

    fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let disco = volume(&fs::metadata(cartella)?);
        let mut negate = PrimoErrore::default();
        for voce in fs::read_dir(cartella)? {
            let voce = voce?;
            // `DirEntry::metadata` non segue i collegamenti.
            match voce.metadata() {
                Ok(m) => {
                    let mut v = da_metadati(voce.file_name(), &m);
                    if v.tipo == Tipo::Cartella && volume(&m) != disco {
                        v.tipo = Tipo::Montata;
                    }
                    per_ogni(v);
                }
                Err(e) => negate.segna(e),
            }
        }
        negate.esito()
    }
}

fn da_metadati(nome: OsString, m: &fs::Metadata) -> Voce {
    let t = m.file_type();
    let tipo = if t.is_symlink() {
        Tipo::Collegamento
    } else if t.is_dir() {
        Tipo::Cartella
    } else if t.is_file() {
        Tipo::File
    } else {
        Tipo::Altro
    };
    let modificata = m.modified().map_or(0, |d| match d.duration_since(UNIX_EPOCH) {
        Ok(dopo) => dopo.as_secs() as i64,
        Err(prima) => -(prima.duration().as_secs() as i64),
    });
    let (occupata, id, nomi, solo_cloud) = del_sistema(m);
    Voce { nome, tipo, logica: m.len(), occupata, modificata, id, nomi, solo_cloud, sincronizzata: false, clone: None, privata: None }
}

#[cfg(unix)]
fn volume(m: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::dev(m)
}

/// Su Windows i dischi montati in una cartella sono già riconosciuti come collegamenti.
#[cfg(windows)]
fn volume(_: &fs::Metadata) -> u64 {
    0
}

#[cfg(unix)]
fn del_sistema(m: &fs::Metadata) -> (u64, Option<IdFile>, u32, bool) {
    use std::os::unix::fs::MetadataExt;
    #[cfg(target_os = "macos")]
    let solo_cloud = {
        use std::os::macos::fs::MetadataExt as _;
        m.st_flags() & SF_DATALESS != 0
    };
    #[cfg(not(target_os = "macos"))]
    let solo_cloud = false;
    // `blocks` è sempre in unità da 512 byte, qualunque sia il disco.
    (m.blocks() * 512, Some(IdFile { volume: m.dev(), file: m.ino().into() }), m.nlink() as u32, solo_cloud)
}

/// macOS, `sys/stat.h`: il contenuto del file non è sul disco.
pub const SF_DATALESS: u32 = 0x4000_0000;

#[cfg(windows)]
fn del_sistema(m: &fs::Metadata) -> (u64, Option<IdFile>, u32, bool) {
    use std::os::windows::fs::MetadataExt;
    // La lettura normale di Windows non dà né spazio occupato né identità.
    (m.len(), None, 0, cloud_windows(m.file_attributes()))
}

/// Windows: attributi OFFLINE, RECALL_ON_OPEN e RECALL_ON_DATA_ACCESS.
pub fn cloud_windows(attributi: u32) -> bool {
    attributi & (0x1000 | 0x0004_0000 | 0x0040_0000) != 0
}

/// Quanto pesa un programma, come lo conta il sistema.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Uso {
    /// Byte che il sistema mette in conto al programma: senza le librerie divise con gli altri.
    pub memoria: u64,
    /// Quante volte si è svegliato da quando è partito.
    pub risvegli: u64,
}

/// Un thread di questo programma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filo {
    pub id: u64,
    pub nome: String,
    /// Tempo di processore usato finora.
    pub usato: Duration,
}
