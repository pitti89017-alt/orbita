//! Il conto dello spazio: righe che, sommate allo scarto, danno sempre lo spazio usato che dichiara il sistema.

use crate::{Disco, Ruolo, Totali};
pub use orbita_platform::Dettagli;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Riga {
    /// I file e le cartelle che Orbita ha contato.
    File,
    /// Il sistema operativo, quando sta in un volume suo.
    Sistema,
    /// Avvio, memoria virtuale, ripristino.
    Servizio,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conto {
    /// Spazio usato secondo il sistema, alla fine dell'analisi.
    pub usati: u64,
    pub righe: Vec<(Riga, u64)>,
    /// Quello che manca per arrivare a `usati`. Negativo se le righe pesano di più.
    pub scarto: i64,
    /// Di quanto è cambiato lo spazio usato mentre l'analisi lavorava.
    pub cambiato: i64,
    pub dettagli: Dettagli,
}

impl Conto {
    pub(crate) fn fai(disco: &Disco, letti: &Totali, cambiato: i64, dettagli: Dettagli) -> Conto {
        let volumi = |r: Ruolo| disco.volumi().iter().filter(|v| v.ruolo == r).map(|v| v.usati).sum::<u64>();
        let mut righe = vec![(Riga::File, letti.occupata), (Riga::Sistema, volumi(Ruolo::Sistema)), (Riga::Servizio, volumi(Ruolo::Servizio))];
        righe.retain(|r| r.0 == Riga::File || r.1 > 0);
        let usati = disco.usati();
        let scarto = usati as i64 - righe.iter().map(|r| r.1 as i64).sum::<i64>();
        Conto { usati, righe, scarto, cambiato, dettagli }
    }

    /// Byte usati che nessuna riga spiega.
    pub fn non_spiegato(&self) -> u64 {
        self.scarto.max(0) as u64
    }

    /// Byte che le righe contano in più rispetto al sistema.
    pub fn di_troppo(&self) -> u64 {
        self.scarto.min(0).unsigned_abs()
    }
}

/// `prima` e `dopo` sono lo stesso disco, visto all'inizio e alla fine dell'analisi.
pub fn conto(prima: &Disco, dopo: &Disco, letti: &Totali, dettagli: Dettagli) -> Conto {
    Conto::fai(dopo, letti, dopo.usati() as i64 - prima.usati() as i64, dettagli)
}
