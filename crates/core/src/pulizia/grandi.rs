//! I file grandi dell'utente. Nessuna regola li riconosce: si mostrano, e sceglie lui uno per uno.

use super::{Divieto, Posti, protetti::Nomi};
use crate::{Genere, IdNodo, Vista};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    iter::successors,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grande {
    pub nodo: IdNodo,
    /// Byte occupati.
    pub peso: u64,
    pub modificata: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grandi {
    /// Dal più pesante.
    pub file: Vec<Grande>,
    /// Quanti altri ce ne sono in cartelle uguali su più computer, e quanto pesano: quelli non si toccano.
    pub sincronizzati: usize,
    pub peso_sincronizzati: u64,
}

/// I file che occupano almeno `da` byte e che l'utente può scegliere. Quelli che una regola riconosce stanno già tra le cose da togliere.
pub fn grandi(v: &Vista, posti: &Posti, da: u64) -> Grandi {
    let (a, disco, nomi) = (&v.analisi().albero, &v.analisi().disco, Nomi::nuovi(posti));
    let candidati: HashSet<IdNodo> = v.candidati().iter().map(|c| c.nodo).collect();
    let (mut g, mut viste) = (Grandi::default(), HashMap::new());
    for (i, n) in a.tutti().iter().enumerate().filter(|(_, n)| n.genere == Genere::File && n.totali.occupata >= da) {
        let nodo = IdNodo(i as u32);
        if successors(Some(nodo), |i| a.nodo(*i)?.su).any(|su| candidati.contains(&su)) {
            continue;
        }
        let Some(via) = a.via(nodo).map(|via| disco.da_fuori(&via)) else { continue };
        let si_puo = match nomi.si_puo_scegliere(&via) {
            // Un file che non risponde si mostra: se è sparito, lo dice l'anteprima.
            Ok(()) if nomi.sincronizzata(&via, &mut viste).unwrap_or(false) => Err(Divieto::Sincronizzato),
            altro => altro,
        };
        match si_puo {
            Ok(()) => g.file.push(Grande { nodo, peso: n.totali.occupata, modificata: n.modificata }),
            Err(Divieto::Sincronizzato) => {
                g.sincronizzati += 1;
                g.peso_sincronizzati += n.totali.occupata;
            }
            Err(_) => {}
        }
    }
    g.file.sort_unstable_by_key(|f| (Reverse(f.peso), f.nodo.0));
    g
}
