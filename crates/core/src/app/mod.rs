//! Le app installate: cosa lasciano in giro, quanto pesano, e come si tolgono.

mod disinstalla;
mod residui;

pub use disinstalla::anteprima;
pub use residui::{Cosa, DaTogliere, Peso, id_valido, pesa};
