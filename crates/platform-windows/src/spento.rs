//! Se il computer si sta spegnendo.
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};

/// Vero anche mentre l'utente sta uscendo: non è il momento di cominciare niente.
pub fn computer_in_spegnimento() -> bool {
    // SAFETY: la funzione prende solo un numero.
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}
