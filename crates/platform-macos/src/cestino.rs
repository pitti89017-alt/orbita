//! Il Cestino di macOS. Ci si va con la funzione di Apple, si torna con una rinomina che non scrive mai sopra.

use crate::{guarda, in_uso};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSCocoaErrorDomain, NSError, NSFileManager, NSOSStatusErrorDomain, NSSearchPathDirectory, NSSearchPathDomainMask, NSURL, NSUnderlyingErrorKey};
use orbita_platform::{Cestino, IdFile, Rifiuto, elimina_da_qui};
use std::{
    ffi::CString,
    fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

pub struct CestinoDiSistema;

const UN_ATTIMO: Duration = Duration::from_millis(400);

/// Rifiuta un percorso con un collegamento in qualunque punto. Manca in `libc`: sta in `sys/stdio.h`, da macOS 12.
const RENAME_NOFOLLOW_ANY: libc::c_uint = 0x10;

impl Cestino for CestinoDiSistema {
    fn pronto(&self) -> Result<(), Rifiuto> {
        // Senza «Accesso completo al disco» macOS non lascia guardare qui dentro.
        Ok(fs::read_dir(cartella()?).map(|_| ())?)
    }

    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto> {
        libero(via)?;
        let cosa = NSURL::from_file_path(via).ok_or(io::ErrorKind::InvalidInput)?;
        let mut arrivo = None;
        NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&cosa, Some(&mut arrivo)).map_err(|e| rifiuto(&e))?;
        let dove = arrivo.and_then(|a| a.to_file_path()).ok_or(io::ErrorKind::InvalidData)?;
        // Un altro disco ha il suo Cestino, e qui non si usa: se è finito lì, chi chiama lo viene a sapere.
        dentro(&dove)?;
        fs::symlink_metadata(&dove)?;
        Ok(dove)
    }

    fn rimetti(&self, dove: &Path, via: &Path) -> Result<(), Rifiuto> {
        dentro(dove)?;
        let testo = |v: &Path| CString::new(v.as_os_str().as_bytes()).map_err(io::Error::from);
        let (da, a) = (testo(dove)?, testo(via)?);
        // SAFETY: i due percorsi finiscono con zero.
        match unsafe { libc::renameatx_np(libc::AT_FDCWD, da.as_ptr(), libc::AT_FDCWD, a.as_ptr(), libc::RENAME_EXCL | RENAME_NOFOLLOW_ANY) } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error().into()),
        }
    }

    fn elimina(&self, dove: &Path) -> Result<(), Rifiuto> {
        dentro(dove)?;
        libero(dove)?;
        elimina_da_qui(dove)
    }

    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>> {
        match guarda(dove) {
            Ok(g) => Ok(g.and_then(|g| g.voce.id)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn cerca(&self, id: IdFile, _: &Path) -> Option<PathBuf> {
        fs::read_dir(cartella().ok()?).ok()?.flatten().map(|v| v.path()).find(|v| matches!(self.chi(v), Ok(Some(chi)) if chi.e_ancora(id)))
    }
}

/// Lo mostra nel Finder.
pub fn apri_cestino() -> io::Result<()> {
    apri_cartella(&cartella().map_err(|_| io::Error::other("Il Finder non risponde."))?)
}

/// Mostra una cartella nel Finder.
pub fn apri_cartella(via: &Path) -> io::Result<()> {
    let aperta = NSURL::from_directory_path(via).is_some_and(|c| NSWorkspace::sharedWorkspace().openURL(&c));
    if aperta { Ok(()) } else { Err(io::Error::other("Il Finder non risponde.")) }
}

/// Quello dell'utente, sul disco della sua cartella personale. Il percorso è quello vero, senza collegamenti.
fn cartella() -> Result<PathBuf, Rifiuto> {
    let trovata = NSFileManager::defaultManager().URLForDirectory_inDomain_appropriateForURL_create_error(NSSearchPathDirectory::TrashDirectory, NSSearchPathDomainMask::UserDomainMask, None, false);
    let via = trovata.map_err(|e| rifiuto(&e))?.to_file_path().ok_or(io::ErrorKind::NotFound)?;
    Ok(via.canonicalize()?)
}

/// Solo quello che sta nel Cestino: né il Cestino stesso, né un pezzo di quello che contiene.
fn dentro(dove: &Path) -> Result<(), Rifiuto> {
    if dove.file_name().is_some() && dove.parent() == Some(&cartella()?) { Ok(()) } else { Err(io::ErrorKind::InvalidInput.into()) }
}

/// Il Finder rifiuta solo quello che i programmi vecchi hanno chiuso con una chiave: gli altri file aperti li sposterebbe.
fn libero(via: &Path) -> Result<(), Rifiuto> {
    let Some(g) = guarda(via)? else { return Ok(()) };
    if in_uso(&g.via)? {
        // Spotlight e gli antivirus aprono i file solo per un attimo. Se dopo una pausa è ancora aperto, si lascia stare.
        thread::sleep(UN_ATTIMO);
        if in_uso(&g.via)? {
            return Err(Rifiuto::InUso);
        }
    }
    Ok(())
}

/// I numeri sono quelli di `FoundationErrors.h` e, sotto, di `MacErrors.h`.
fn rifiuto(e: &NSError) -> Rifiuto {
    // SAFETY: sono costanti di sistema.
    let (cocoa, vecchio, sotto) = unsafe { (NSCocoaErrorDomain, NSOSStatusErrorDomain, NSUnderlyingErrorKey) };
    let causa = e.userInfo().objectForKey(sotto).and_then(|c| c.downcast::<NSError>().ok());
    // Occupato da un altro programma.
    if causa.is_some_and(|c| &*c.domain() == vecchio && c.code() == -47) {
        return Rifiuto::InUso;
    }
    match e.code() {
        n if &*e.domain() != cocoa => Rifiuto::Altro(io::Error::other(format!("{}, errore {n}", e.domain()))),
        4 | 260 => Rifiuto::Sparito,
        257 | 513 => Rifiuto::SenzaPermesso,
        // Disco pieno, disco in sola lettura, disco senza Cestino.
        640 | 642 | 3328 => Rifiuto::NonCiSta,
        // La descrizione di Apple contiene il nome del file: qui non serve.
        n => Rifiuto::Altro(io::Error::other(format!("errore {n} del Finder"))),
    }
}
