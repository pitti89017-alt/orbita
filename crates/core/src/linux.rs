//! Linux non è tra i sistemi di Orbita: serve a provare il resto dove si sviluppa.

use orbita_platform::{Disco, Ruolo, Volume};
use std::{io, mem::MaybeUninit, path::PathBuf};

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
