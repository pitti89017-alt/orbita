//! Quello che parte da solo, come lo raccontano i due sistemi.

use std::path::PathBuf;

/// Di chi è una voce: decide anche se da qui si può spegnere.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Origine {
    /// Solo di chi sta usando il computer.
    #[default]
    Tua,
    /// Di tutti gli utenti: si cambia con la password.
    DiTutti,
    /// Di sistema, parte anche senza che nessuno entri. Solo Mac.
    Sistema,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoceAvvio {
    /// Il nome con cui il sistema la conosce.
    pub etichetta: String,
    /// L'app di cui fa parte il programma che avvia, se sta dentro un'app.
    pub app: Option<String>,
    pub da: Origine,
    /// `None`: non si sa.
    pub accesa: Option<bool>,
    /// Orbita la può spegnere e riaccendere.
    pub spegnibile: bool,
    /// Il file che la dichiara; su Windows il programma o il collegamento, se si sa.
    pub via: PathBuf,
}

impl VoceAvvio {
    /// Da qui si cambiano solo le voci di chi sta usando il computer.
    pub fn si_cambia(&self) -> bool {
        self.da == Origine::Tua && self.spegnibile
    }
}
