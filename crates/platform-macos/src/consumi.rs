//! Quanto pesa un programma e quali suoi thread lavorano, chiesto direttamente a macOS.

use orbita_platform::{Filo, Uso};
use std::{ffi::CStr, mem::size_of_val, os::raw::c_int, time::Duration};

// <sys/proc_info.h>
const PROC_PIDLISTTHREADS: c_int = 6;

/// `ri_phys_footprint` è il numero di `footprint` e `vmmap`. La memoria residente invece conta anche
/// le librerie di sistema divise tra tutte le app. Su macOS 27 la memoria appena liberata resta contata
/// finché il sistema non se la riprende: lo fa se gli serve, o quando il programma torna a lavorare.
pub fn uso(pid: u32) -> Option<Uso> {
    let mut r = libc::rusage_info_v2::default();
    // SAFETY: la versione chiesta è quella della struttura, che è nostra e resta viva per tutta la chiamata.
    let esito = unsafe { libc::proc_pid_rusage(pid.try_into().ok()?, libc::RUSAGE_INFO_V2, (&raw mut r).cast()) };
    (esito == 0).then_some(Uso { memoria: r.ri_phys_footprint, risvegli: r.ri_interrupt_wkups })
}

/// Il primo è quello principale: macOS li elenca in ordine di nascita.
pub fn fili() -> Vec<Filo> {
    let io = std::process::id() as c_int;
    let chiedi = |cosa, arg, dove: *mut libc::c_void, byte: usize| {
        // SAFETY: tutti e due gli usi qui sotto passano una zona nostra e la sua grandezza vera.
        unsafe { libc::proc_pidinfo(io, cosa, arg, dove, byte as c_int) }.max(0) as usize
    };
    let mut numeri = [0_u64; 512];
    let scritti = chiedi(PROC_PIDLISTTHREADS, 0, numeri.as_mut_ptr().cast(), size_of_val(&numeri)) / size_of::<u64>();
    numeri[..scritti.min(numeri.len())]
        .iter()
        .enumerate()
        .filter_map(|(i, id)| {
            let mut t = libc::proc_threadinfo::default();
            // Un thread finito nel frattempo non risponde: si salta.
            if chiedi(libc::PROC_PIDTHREADINFO, *id, (&raw mut t).cast(), size_of_val(&t)) != size_of_val(&t) {
                return None;
            }
            let byte = t.pth_name.map(|c| c as u8);
            let nome = CStr::from_bytes_until_nul(&byte).unwrap_or_default().to_string_lossy();
            let nome = if i == 0 { "principale" } else if nome.is_empty() { "senza nome" } else { &nome };
            Some(Filo { id: *id, nome: nome.into(), usato: Duration::from_nanos(t.pth_user_time + t.pth_system_time) })
        })
        .collect()
}
