//! Cosa succede togliendo ogni cosa, e se conviene. Sono compilate dentro l'app, come le altre regole.

use crate::pulizia::Livello;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Consigliato {
    Togli,
    Guarda,
    Tieni,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegolaStrumento {
    /// Uguale per sempre: sta anche nel diario.
    pub id: String,
    /// Rosso vuol dire che si vede e basta.
    pub livello: Livello,
    pub nome: String,
    pub chi: String,
    pub se_tolgo: String,
    pub consiglio: Consigliato,
    pub perche: String,
    pub fonte: String,
}

pub fn regole() -> &'static [RegolaStrumento] {
    #[derive(Deserialize)]
    struct Pagina {
        regola: Vec<RegolaStrumento>,
    }
    static TUTTE: OnceLock<Vec<RegolaStrumento>> = OnceLock::new();
    TUTTE.get_or_init(|| toml::from_str::<Pagina>(include_str!("../../../../regole/strumenti.toml")).expect("regole/strumenti.toml, controllata dai test").regola)
}

pub fn regola(id: &str) -> Option<&'static RegolaStrumento> {
    regole().iter().find(|r| r.id == id)
}
