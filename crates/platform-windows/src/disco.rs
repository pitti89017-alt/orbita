//! Lo spazio del disco di Windows.

use orbita_platform::{Disco, Ruolo, Volume};
use std::{ffi::OsString, io, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null_mut};
use windows_sys::Win32::{Storage::FileSystem::GetDiskFreeSpaceExW, System::SystemInformation::GetSystemWindowsDirectoryW};

pub fn disco_di_sistema() -> io::Result<Disco> {
    let mut nome = [0_u16; 260];
    // SAFETY: il sistema scrive al massimo `nome.len()` caratteri dentro `nome`.
    let lungo = unsafe { GetSystemWindowsDirectoryW(nome.as_mut_ptr(), nome.len() as u32) } as usize;
    if lungo == 0 || lungo >= nome.len() {
        return Err(io::Error::last_os_error());
    }
    // «C:\Windows» sta sempre su un disco con la lettera: «C:\» sono i primi tre caratteri.
    let radice: Vec<u16> = nome[..3].iter().copied().chain([0]).collect();
    let punto = PathBuf::from(OsString::from_wide(&radice[..3]));
    let (mut capienza, mut liberi) = (0_u64, 0_u64);
    // SAFETY: il percorso finisce con zero e i due numeri sono nostri. Quello dei byte liberi per l'utente non serve.
    if unsafe { GetDiskFreeSpaceExW(radice.as_ptr(), null_mut(), &mut capienza, &mut liberi) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let dati = Volume { nome: punto.display().to_string(), punto, usati: capienza.saturating_sub(liberi), ruolo: Ruolo::Dati };
    Ok(Disco::nuovo(capienza, liberi, dati, Vec::new()))
}
