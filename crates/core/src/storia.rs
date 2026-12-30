//! Cosa è cresciuto: il confronto fra le cartelle di due analisi.

use crate::Cartella;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    ffi::{OsStr, OsString},
};

/// Sotto questa differenza non si dice niente.
pub const SOGLIA: u64 = 200_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cambio {
    /// I nomi dalla radice del disco, radice esclusa. Vuota: cambiamenti sparsi che nessuna cartella spiega da sola.
    pub via: Vec<OsString>,
    /// Di quanto è cambiata, senza contare quello che dicono già le righe delle cartelle che contiene.
    pub delta: i64,
    /// Quanto pesa adesso: zero se non c'è più.
    pub peso: u64,
    /// Vero se dentro ci sono già altre righe: questa è quello che resta.
    pub resto: bool,
}

/// Le cartelle cambiate di almeno [`SOGLIA`], dal cambiamento più grande. Vince la cartella più in fondo.
/// Dove è cambiato quello che si riesce a leggere non si confronta: non è il disco a essere cambiato.
pub fn cambiamenti(prima: &[Cartella], dopo: &[Cartella]) -> Vec<Cambio> {
    if prima.is_empty() || dopo.is_empty() {
        return Vec::new();
    }
    let mut c = Confronto { prima, dopo, figli_prima: figli(prima), figli_dopo: figli(dopo), via: Vec::new(), righe: Vec::new() };
    c.visita(0, 0);
    c.righe.sort_by(|a, b| (Reverse(a.delta.unsigned_abs()), &a.via).cmp(&(Reverse(b.delta.unsigned_abs()), &b.via)));
    c.righe
}

fn figli(c: &[Cartella]) -> Vec<BTreeMap<&OsStr, usize>> {
    let mut f = vec![BTreeMap::new(); c.len()];
    for (i, x) in c.iter().enumerate() {
        if let Some(su) = x.su {
            f[su as usize].insert(x.nome.as_os_str(), i);
        }
    }
    f
}

struct Confronto<'a> {
    prima: &'a [Cartella],
    dopo: &'a [Cartella],
    figli_prima: Vec<BTreeMap<&'a OsStr, usize>>,
    figli_dopo: Vec<BTreeMap<&'a OsStr, usize>>,
    via: Vec<OsString>,
    righe: Vec<Cambio>,
}

impl<'a> Confronto<'a> {
    /// Confronta una cartella che c'è in tutte e due. Restituisce quanta parte del suo cambiamento
    /// chi la contiene non deve ridire: quella già scritta, o quella che non si può dire.
    fn visita(&mut self, p: usize, d: usize) -> i64 {
        let (a, b) = (&self.prima[p], &self.dopo[d]);
        let delta = b.peso as i64 - a.peso as i64;
        let righe_di_prima = self.righe.len();
        let nomi: BTreeSet<&'a OsStr> = self.figli_prima[p].keys().chain(self.figli_dopo[d].keys()).copied().collect();
        let mut detto = 0;
        for nome in nomi {
            self.via.push(nome.into());
            detto += match (self.figli_prima[p].get(nome).copied(), self.figli_dopo[d].get(nome).copied()) {
                (Some(x), Some(y)) => self.visita(x, y),
                // Una cartella che c'è da una parte sola è nuova o sparita solo se dall'altra chi la contiene si era letta.
                (None, Some(y)) => {
                    let peso = self.dopo[y].peso;
                    self.da_una_parte(peso as i64, peso, a.letta)
                }
                (Some(x), None) => self.da_una_parte(-(self.prima[x].peso as i64), 0, b.letta),
                (None, None) => 0,
            };
            self.via.pop();
        }
        if a.chiuse != b.chiuse {
            return delta;
        }
        let mio = delta - detto;
        if mio.unsigned_abs() < SOGLIA {
            return detto;
        }
        self.righe.push(Cambio { via: self.via.clone(), delta: mio, peso: b.peso, resto: self.righe.len() > righe_di_prima });
        delta
    }

    fn da_una_parte(&mut self, delta: i64, peso: u64, si_sa: bool) -> i64 {
        if !si_sa {
            return delta;
        }
        if delta.unsigned_abs() < SOGLIA {
            return 0;
        }
        self.righe.push(Cambio { via: self.via.clone(), delta, peso, resto: false });
        delta
    }
}
