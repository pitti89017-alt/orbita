//! Linux non è tra i sistemi di Orbita: serve a provare il resto dove si sviluppa.

use orbita_platform::{Cestino, Disco, IdFile, Rifiuto, Ruolo, Volume, guarda_normale};
use std::{
    ffi::CString,
    fs, io,
    mem::MaybeUninit,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

pub fn disco_di_sistema() -> io::Result<Disco> {
    let mut v = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: il percorso finisce con zero e `v` è grande quanto serve.
    if unsafe { libc::statvfs(c"/".as_ptr(), v.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: la chiamata è riuscita, e in ogni caso la zona partiva da zeri.
    let v = unsafe { v.assume_init() };
    let (capienza, liberi) = (v.f_blocks * v.f_frsize, v.f_bfree * v.f_frsize);
    let dati = Volume { nome: "Disco".into(), punto: PathBuf::from("/"), usati: capienza - liberi, ruolo: Ruolo::Dati };
    Ok(Disco::nuovo(capienza, liberi, dati, Vec::new()))
}

/// La cartella di freedesktop.org, senza le schede che dicono da dove viene ogni cosa: quello lo sa il registro.
pub struct CestinoDiSistema;

impl CestinoDiSistema {
    fn cartella() -> io::Result<PathBuf> {
        let dati = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")));
        let cestino = dati.ok_or(io::ErrorKind::NotFound)?.join("Trash/files");
        fs::create_dir_all(&cestino)?;
        cestino.canonicalize()
    }

    fn dentro(dove: &Path) -> Result<(), Rifiuto> {
        if dove.parent() == Some(&Self::cartella()?) && dove.file_name().is_some() { Ok(()) } else { Err(Rifiuto::Altro(io::ErrorKind::InvalidInput.into())) }
    }
}

impl Cestino for CestinoDiSistema {
    fn pronto(&self) -> Result<(), Rifiuto> {
        Ok(fs::read_dir(Self::cartella()?).map(|_| ())?)
    }

    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto> {
        let (cestino, nome) = (Self::cartella()?, via.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        for i in 0.. {
            let mut altro = nome.to_os_string();
            if i > 0 {
                altro.push(format!(" {i}"));
            }
            match rinomina(via, &cestino.join(&altro)) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) if e.kind() == io::ErrorKind::CrossesDevices => return Err(Rifiuto::NonCiSta),
                fatto => return Ok(fatto.map(|()| cestino.join(altro))?),
            }
        }
        unreachable!()
    }

    fn rimetti(&self, dove: &Path, via: &Path) -> Result<(), Rifiuto> {
        Self::dentro(dove)?;
        Ok(rinomina(dove, via)?)
    }

    fn elimina(&self, dove: &Path) -> Result<(), Rifiuto> {
        Self::dentro(dove)?;
        Ok(if dove.symlink_metadata()?.is_dir() { fs::remove_dir_all(dove) } else { fs::remove_file(dove) }?)
    }

    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>> {
        crate::pulizia::chi_c_e(dove)
    }

    fn cerca(&self, id: IdFile, _: &Path) -> Option<PathBuf> {
        fs::read_dir(Self::cartella().ok()?).ok()?.flatten().map(|v| v.path()).find(|v| guarda_normale(v).ok().flatten().and_then(|g| g.voce.id) == Some(id))
    }
}

/// Non scrive mai sopra a qualcosa.
fn rinomina(da: &Path, a: &Path) -> io::Result<()> {
    let (da, a) = (CString::new(da.as_os_str().as_bytes())?, CString::new(a.as_os_str().as_bytes())?);
    // SAFETY: i due percorsi finiscono con zero.
    match unsafe { libc::renameat2(libc::AT_FDCWD, da.as_ptr(), libc::AT_FDCWD, a.as_ptr(), libc::RENAME_NOREPLACE) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}
