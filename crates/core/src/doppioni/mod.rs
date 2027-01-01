//! I doppioni: file identici nelle cartelle dell'utente. Qui non si tocca niente: si sposta solo con [`crate::pulizia::esegui`].

mod anteprima;
mod candidati;
mod confronto;

pub use anteprima::{Niente, anteprima, proteggi};
pub use candidati::{Candidato, candidati, candidati_e_chiuse, cartelle, non_viste};
pub use confronto::{Avanzamento, Copia, DelSistema, Fonte, Gruppo, ancora_copie, confronta, confronta_con};
pub(crate) use confronto::{al_suo_posto, resta_uguale};
