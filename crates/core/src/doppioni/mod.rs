//! I doppioni: file identici nelle cartelle dell'utente. Qui non si tocca niente: si sposta solo con [`crate::pulizia::esegui`].

mod candidati;
mod confronto;

pub use candidati::{Candidato, candidati, cartelle};
pub use confronto::{Avanzamento, Copia, DelSistema, Fonte, Gruppo, confronta, confronta_con};
