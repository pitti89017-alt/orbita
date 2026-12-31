//! Le app installate: cosa lasciano in giro, quanto pesano, e come si tolgono.

mod disinstalla;
mod residui;
mod sistema;

pub use disinstalla::anteprima;
pub use orbita_platform::{Installata, Rimozione};
pub use residui::{Cosa, DaTogliere, Peso, id_valido, pesa, pesa_via};
pub use sistema::{altre_copie, apri, avvia_rimozione, cartelle_app, comando_di_rimozione, da_togliere, disinstallatore, firma, icona, installate, ultimo_uso};
