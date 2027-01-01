//! Guardare un file senza seguire nessun collegamento, in nessun punto del percorso.

use crate::blocco::{self, una};
use objc2_foundation::{NSDate, NSNumber, NSString, NSURL, NSURLAddedToDirectoryDateKey, NSURLIsUbiquitousItemKey};
use orbita_platform::{Guardata, Tipo};
use std::{
    ffi::{CString, OsString},
    fs::OpenOptions,
    io,
    os::{
        fd::AsRawFd,
        unix::{ffi::{OsStrExt, OsStringExt}, fs::OpenOptionsExt},
    },
    path::{Path, PathBuf},
};

/// `None` se nel percorso c'è un collegamento. La cartella si apre in sola lettura, il file non si apre.
pub fn guarda(via: &Path) -> io::Result<Option<Guardata>> {
    let (Some(cartella), Some(nome)) = (via.parent(), via.file_name()) else { return Err(io::ErrorKind::InvalidInput.into()) };
    let aperta = match OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW_ANY).open(cartella) {
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Ok(None),
        aperta => aperta?,
    };
    // Il nome si chiede al sistema: chi chiama può averlo scritto con altre maiuscole o altri accenti.
    let mut vera = [0_u8; libc::PATH_MAX as usize];
    // SAFETY: il descrittore è aperto e F_GETPATH scrive al massimo PATH_MAX byte, zero compreso.
    if unsafe { libc::fcntl(aperta.as_raw_fd(), libc::F_GETPATH, vera.as_mut_ptr()) } == -1 {
        return Err(io::Error::last_os_error());
    }
    let lunga = vera.iter().position(|b| *b == 0).ok_or(io::ErrorKind::InvalidData)?;

    let nome = CString::new(nome.as_bytes())?;
    let mut richiesta = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: blocco::COMUNI & !blocco::ERRORE,
        volattr: 0,
        dirattr: blocco::DI_CARTELLA,
        fileattr: blocco::DI_FILE,
        forkattr: blocco::ESTESI | blocco::PRIVATA,
    };
    // Numeri da 64 bit perché la risposta è allineata. Un nome arriva a 255 caratteri, cioè meno di 1 KB.
    let mut spazio = [0_u64; 256];
    let opzioni = libc::FSOPT_NOFOLLOW | libc::FSOPT_ATTR_CMN_EXTENDED;
    // SAFETY: descrittore aperto, nome che finisce con zero, e il sistema scrive al massimo la grandezza di `spazio`.
    let esito = unsafe {
        libc::getattrlistat(aperta.as_raw_fd(), nome.as_ptr(), (&raw mut richiesta).cast(), spazio.as_mut_ptr().cast(), size_of_val(&spazio), opzioni.into())
    };
    if esito != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: ogni sequenza di byte è valida, e la zona è tutta inizializzata.
    let dati = unsafe { std::slice::from_raw_parts(spazio.as_ptr().cast::<u8>(), size_of_val(&spazio)) };
    let lunghi = u32::from_ne_bytes([dati[0], dati[1], dati[2], dati[3]]) as usize;
    let (voce, _) = dati.get(..lunghi).and_then(una).ok_or(io::ErrorKind::InvalidData)?;
    if matches!(voce.tipo, Tipo::Collegamento | Tipo::Montata) {
        return Ok(None);
    }
    let via = PathBuf::from(OsString::from_vec(vera[..lunga].to_vec())).join(&voce.nome);
    Ok(Some(Guardata { voce, via }))
}

/// Sta in iCloud? Vale anche per Scrivania e Documenti, che si chiamano come sempre anche quando macOS li sincronizza.
pub fn sincronizzato(via: &Path) -> io::Result<bool> {
    let testo = via.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(testo));
    let mut valore = None;
    // SAFETY: la chiave è una costante di sistema, e la sua documentazione dice che il valore è un NSNumber: si controlla comunque.
    unsafe { url.getResourceValue_forKey_error(&mut valore, NSURLIsUbiquitousItemKey) }.map_err(|e| io::Error::other(e.localizedDescription().to_string()))?;
    // Per Apple nessun valore e nessun errore vuol dire che la domanda non riguarda questo file: non è in iCloud.
    // macOS però risponde così anche per un file che non c'è, e quello non è un no.
    let Some(valore) = valore else { return via.symlink_metadata().map(|_| false) };
    Ok(valore.downcast::<NSNumber>().map_err(|_| io::ErrorKind::InvalidData)?.boolValue())
}

/// La cartella dei file temporanei che macOS dà a questo utente, dentro «/var/folders».
pub fn temporanei() -> Option<PathBuf> {
    let mut via = [0_u8; libc::PATH_MAX as usize];
    // SAFETY: il sistema scrive al massimo la grandezza di `via`, zero compreso.
    let lunga = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, via.as_mut_ptr().cast(), via.len()) };
    // La lunghezza comprende lo zero. Zero vuol dire errore, e di più che non ci stava.
    (2..=via.len()).contains(&lunga).then(|| OsString::from_vec(via[..lunga - 1].to_vec()).into())
}

/// Quando è stato messo nella cartella in cui sta, in secondi dal 1970. È la «data di aggiunta» del Finder.
pub fn aggiunto(via: &Path) -> Option<i64> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(via.to_str()?));
    let mut valore = None;
    // SAFETY: il nome della chiave è una costante del sistema, e la risposta per quella chiave è una data.
    unsafe { url.getResourceValue_forKey_error(&mut valore, NSURLAddedToDirectoryDateKey) }.ok()?;
    Some(valore?.downcast::<NSDate>().ok()?.timeIntervalSince1970() as i64)
}
