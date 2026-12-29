//! A parte dal resto: l'app usa le stesse prove, ma non conosce SQLite.

use std::path::Path;

/// Qualcuno tiene occupato il registro: SQLite risponde come con un disco pieno, cioè che non può scrivere.
pub fn occupa(registro: &Path) -> rusqlite::Connection {
    let c = rusqlite::Connection::open(registro).unwrap();
    c.execute_batch("BEGIN EXCLUSIVE").unwrap();
    c
}
