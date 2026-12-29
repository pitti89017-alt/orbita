//! Il Cestino del sistema, visto da Orbita: ci sposta qualcosa, lo rimette a posto, o lo elimina da lì.

use crate::IdFile;
#[cfg(unix)]
use std::fs;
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
    /// Dentro c'è un altro disco collegato. Non si è toccato niente.
    AltroDisco,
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

    /// Cerca nel Cestino una cosa che prima stava in `via`, anche se era prima di un riavvio. `None` se non la trova.
    fn cerca(&self, id: IdFile, via: &Path) -> Option<PathBuf>;
}

/// Elimina per sempre un file o una cartella: non segue collegamenti, e non esce dal disco in cui si trova.
#[cfg(unix)]
pub fn elimina_da_qui(dove: &Path) -> Result<(), Rifiuto> {
    elimina_con(dove, &std::os::unix::fs::MetadataExt::dev)
}

/// `disco` dice su quale disco sta una cosa: nelle prove si può far finta.
#[cfg(unix)]
fn elimina_con(dove: &Path, disco: &dyn Fn(&fs::Metadata) -> u64) -> Result<(), Rifiuto> {
    if !fs::symlink_metadata(dove)?.is_dir() {
        return Ok(fs::remove_file(dove)?);
    }
    // `remove_dir_all` non segue i collegamenti, ma nei dischi collegati lì dentro ci entra. Si guarda tutto prima di cominciare.
    su_un_disco_solo(dove, disco)?;
    Ok(fs::remove_dir_all(dove)?)
}

#[cfg(unix)]
fn su_un_disco_solo(cartella: &Path, disco: &dyn Fn(&fs::Metadata) -> u64) -> Result<(), Rifiuto> {
    let suo = disco(&fs::symlink_metadata(cartella)?);
    let mut da_vedere = vec![cartella.to_path_buf()];
    while let Some(cartella) = da_vedere.pop() {
        for v in fs::read_dir(cartella)? {
            let v = v?;
            if v.file_type()?.is_dir() {
                if disco(&fs::symlink_metadata(v.path())?) != suo {
                    return Err(Rifiuto::AltroDisco);
                }
                da_vedere.push(v.path());
            }
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod prove {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// `sotto/disco` fa finta di stare su un altro disco: lo svuoterebbe, e non è quello che l'utente ha scelto.
    #[test]
    fn non_si_entra_in_un_altro_disco() {
        let d = tempfile::tempdir().unwrap();
        let cosa = d.path().join("cosa");
        let altro = cosa.join("sotto/disco");
        fs::create_dir_all(&altro).unwrap();
        fs::write(cosa.join("primo"), "x").unwrap();
        fs::write(altro.join("foto"), "importante").unwrap();
        let suo = fs::metadata(&altro).unwrap().ino();
        let esito = elimina_con(&cosa, &|m| if m.ino() == suo { m.dev() + 1 } else { m.dev() });
        assert!(matches!(esito, Err(Rifiuto::AltroDisco)), "{esito:?}");
        assert!(altro.join("foto").exists() && cosa.join("primo").exists(), "o tutto o niente");
        elimina_da_qui(&cosa).unwrap();
        assert!(!cosa.exists());
    }

    /// I dischi veri del sistema, guardando soltanto.
    #[test]
    fn un_disco_collegato_davvero_si_vede() {
        let cartella = Path::new(if cfg!(target_os = "macos") { "/System/Volumes" } else { "/dev" });
        let esito = su_un_disco_solo(cartella, &MetadataExt::dev);
        assert!(matches!(esito, Err(Rifiuto::AltroDisco)), "{esito:?}");
    }

    #[test]
    fn dove_porta_un_collegamento_non_si_elimina() {
        let d = tempfile::tempdir().unwrap();
        let (cosa, fuori, file) = (d.path().join("cosa"), d.path().join("fuori"), d.path().join("file"));
        fs::create_dir_all(cosa.join("a/b")).unwrap();
        fs::create_dir(&fuori).unwrap();
        fs::write(fuori.join("foto"), "importante").unwrap();
        fs::write(&file, "x").unwrap();
        std::os::unix::fs::symlink(&fuori, cosa.join("a/porta")).unwrap();
        elimina_da_qui(&cosa).unwrap();
        assert!(!cosa.exists() && fuori.join("foto").exists());
        elimina_da_qui(&file).unwrap();
        assert!(matches!(elimina_da_qui(&file), Err(Rifiuto::Sparito)));
    }
}
