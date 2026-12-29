//! Lo spazio del disco di Windows.

use orbita_platform::{Disco, Ruolo, Volume};
use std::{ffi::OsString, io, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null_mut};
use windows_sys::{
    Win32::{
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Com::CoTaskMemFree, SystemInformation::GetSystemWindowsDirectoryW},
        UI::Shell::{FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, SHGetKnownFolderPath},
    },
    core::GUID,
};

/// La cartella di Windows, per esempio «C:\Windows».
fn windows() -> io::Result<Vec<u16>> {
    let mut nome = [0_u16; 260];
    // SAFETY: il sistema scrive al massimo `nome.len()` caratteri dentro `nome`.
    let lungo = unsafe { GetSystemWindowsDirectoryW(nome.as_mut_ptr(), nome.len() as u32) } as usize;
    if lungo < 3 || lungo >= nome.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(nome[..lungo].to_vec())
}

/// Le cartelle dei programmi e quelle del sistema.
pub fn cartelle_note() -> io::Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut programmi: Vec<_> = [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86].iter().filter_map(nota).collect();
    programmi.dedup();
    Ok((programmi, vec![OsString::from_wide(&windows()?).into()]))
}

pub fn nota(quale: &GUID) -> Option<PathBuf> {
    let mut via = null_mut();
    // SAFETY: `via` è nostra. Se la chiamata riesce punta a un testo che finisce con zero.
    let esito = unsafe { SHGetKnownFolderPath(quale, 0, null_mut(), &mut via) };
    let trovata = (esito == 0 && !via.is_null()).then(|| {
        // SAFETY: vedi sopra. Si legge fino allo zero finale, compreso nel testo.
        let lunga = (0..).take_while(|i| unsafe { *via.add(*i) } != 0).count();
        // SAFETY: `lunga` caratteri appena letti.
        OsString::from_wide(unsafe { std::slice::from_raw_parts(via, lunga) }).into()
    });
    // SAFETY: Windows chiede di liberare `via` in ogni caso, anche dopo un errore.
    unsafe { CoTaskMemFree(via.cast()) };
    trovata
}

pub fn disco_di_sistema() -> io::Result<Disco> {
    // Sta sempre su un disco con la lettera: «C:\» sono i primi tre caratteri.
    let radice: Vec<u16> = windows()?[..3].iter().copied().chain([0]).collect();
    let punto = PathBuf::from(OsString::from_wide(&radice[..3]));
    let (mut capienza, mut liberi) = (0_u64, 0_u64);
    // SAFETY: il percorso finisce con zero e i due numeri sono nostri. Quello dei byte liberi per l'utente non serve.
    if unsafe { GetDiskFreeSpaceExW(radice.as_ptr(), null_mut(), &mut capienza, &mut liberi) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let dati = Volume { nome: punto.display().to_string(), punto, usati: capienza.saturating_sub(liberi), ruolo: Ruolo::Dati };
    Ok(Disco::nuovo(capienza, liberi, dati, Vec::new()))
}
