//! Quali programmi sono aperti.

use orbita_platform::Aperta;
use std::io;
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_NO_MORE_FILES, HANDLE, INVALID_HANDLE_VALUE},
    System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
};

struct Elenco(HANDLE);
impl Drop for Elenco {
    fn drop(&mut self) {
        // SAFETY: è nostro e si chiude una volta sola.
        unsafe { CloseHandle(self.0) };
    }
}

/// Tutti i programmi in funzione, dal nome del loro file.
pub fn aperte() -> io::Result<Vec<Aperta>> {
    // SAFETY: la funzione prende solo numeri.
    let elenco = Elenco(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) });
    if elenco.0 == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let mut uno = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut trovati = Vec::new();
    // SAFETY: l'elenco è aperto e `uno` dice quanto è grande, come chiede la documentazione. Vale anche per la chiamata qui sotto.
    let mut c_e = unsafe { Process32FirstW(elenco.0, &mut uno) };
    while c_e != 0 {
        let lungo = uno.szExeFile.iter().position(|c| *c == 0).unwrap_or(uno.szExeFile.len());
        let chi = String::from_utf16_lossy(&uno.szExeFile[..lungo]);
        trovati.push(Aperta { nome: da_leggere(&chi), chi });
        // SAFETY: come sopra.
        c_e = unsafe { Process32NextW(elenco.0, &mut uno) };
    }
    // Un elenco a metà non basta per dire che un programma è chiuso.
    match io::Error::last_os_error() {
        e if e.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) => Ok(trovati),
        e => Err(e),
    }
}

/// «chrome.exe» si legge «Chrome».
fn da_leggere(file: &str) -> String {
    let nome = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
    let mut lettere = nome.chars();
    lettere.next().map_or_else(String::new, |prima| prima.to_uppercase().chain(lettere).collect())
}
