//! I doppioni: file identici nelle cartelle dell'utente. Qui non si tocca niente: si sposta solo con [`crate::pulizia::esegui`].

mod candidati;

pub use candidati::{Candidato, candidati, cartelle};
