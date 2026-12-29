//! Quali file tengono aperti gli altri programmi. macOS lascia spostare ed eliminare anche quelli: se non si guarda prima,
//! chi ci stava scrivendo continua a farlo in un file che non c'è più.

use std::{
    ffi::CStr,
    io,
    mem::{size_of, zeroed},
    os::{raw::c_int, unix::ffi::OsStrExt},
    path::Path,
};

// <sys/proc_info.h>: mancano in `libc`.
const PROC_PIDFDVNODEPATHINFO: c_int = 2;

#[repr(C)]
struct Aperto {
    come: u32,
    stato: u32,
    a_che_punto: i64,
    tipo: i32,
    guardie: u32,
}

#[repr(C)]
struct FileAperto {
    aperto: Aperto,
    file: libc::vnode_info_path,
}

/// Un altro programma tiene aperto questo file, o qualcosa in questa cartella? O è partito da lì?
///
/// `via` è il percorso come lo scrive il sistema. Dei programmi degli altri utenti macOS non dice niente, e nemmeno
/// di un file letto in memoria e poi chiuso.
pub fn in_uso(via: &Path) -> io::Result<bool> {
    let io = std::process::id() as c_int;
    Ok(programmi()?.into_iter().filter(|p| *p != io && *p > 0).any(|p| partito_da(p, via) || aperti(p, via)))
}

fn programmi() -> io::Result<Vec<c_int>> {
    let mut numeri = vec![0 as c_int; 1024];
    loop {
        // SAFETY: la zona è nostra, e si dice quanti byte è grande.
        let quanti = unsafe { libc::proc_listallpids(numeri.as_mut_ptr().cast(), (numeri.len() * size_of::<c_int>()) as c_int) };
        match usize::try_from(quanti) {
            Err(_) | Ok(0) => return Err(io::Error::last_os_error()),
            Ok(n) if n < numeri.len() => {
                numeri.truncate(n);
                return Ok(numeri);
            }
            Ok(_) => numeri.resize(numeri.len() * 2, 0),
        }
    }
}

fn partito_da(programma: c_int, via: &Path) -> bool {
    let mut nome = [0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: come sopra.
    let lungo = unsafe { libc::proc_pidpath(programma, nome.as_mut_ptr().cast(), nome.len() as u32) };
    usize::try_from(lungo).is_ok_and(|n| n > 0 && sta_in(&nome[..n], via))
}

fn aperti(programma: c_int, via: &Path) -> bool {
    let uno = size_of::<libc::proc_fdinfo>();
    let mut elenco: Vec<libc::proc_fdinfo> = Vec::with_capacity(256);
    loop {
        // SAFETY: si scrive al massimo quello che ci sta nella zona riservata.
        let byte = unsafe { libc::proc_pidinfo(programma, libc::PROC_PIDLISTFDS, 0, elenco.as_mut_ptr().cast(), (elenco.capacity() * uno) as c_int) };
        // Non si lascia guardare, o è appena finito.
        let quanti = usize::try_from(byte).unwrap_or(0) / uno;
        if quanti < elenco.capacity() {
            // SAFETY: il sistema ne ha scritti `quanti`, e ogni sequenza di byte va bene.
            unsafe { elenco.set_len(quanti) };
            break;
        }
        elenco.reserve(elenco.capacity() * 2);
    }
    elenco.iter().filter(|f| f.proc_fdtype == libc::PROX_FDTYPE_VNODE as u32).any(|f| {
        // SAFETY: sono solo numeri e testo: tutti zero va bene.
        let mut a: FileAperto = unsafe { zeroed() };
        let grande = size_of::<FileAperto>() as c_int;
        // SAFETY: la zona è nostra, e si dice quanti byte è grande.
        if unsafe { libc::proc_pidfdinfo(programma, f.proc_fd, PROC_PIDFDVNODEPATHINFO, (&raw mut a).cast(), grande) } != grande {
            return false;
        }
        // Una cartella aperta, o un file aperto solo per sapere se cambia, non è in uso: lo fanno il Finder e Spotlight con tutto.
        let un_file = a.file.vip_vi.vi_stat.vst_mode & libc::S_IFMT == libc::S_IFREG;
        let nome = a.file.vip_path.as_flattened().iter().map(|c| *c as u8).collect::<Vec<u8>>();
        un_file && a.aperto.come & libc::O_EVTONLY as u32 == 0 && CStr::from_bytes_until_nul(&nome).is_ok_and(|n| sta_in(n.to_bytes(), via))
    })
}

fn sta_in(nome: &[u8], via: &Path) -> bool {
    Path::new(std::ffi::OsStr::from_bytes(nome)).starts_with(via)
}
