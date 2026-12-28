//! Tutte le cartelle trovate, con il loro peso. I file piccoli di una cartella stanno in un nodo solo,
//! così un milione di file occupa poche decine di megabyte.

use crate::Totali;
use std::{cmp::Reverse, ffi::OsStr, path::PathBuf};

/// Da questa grandezza un file ha il suo nodo.
pub const FILE_DA_SOLO: u64 = 1 << 20;

/// Il numero di un nodo: vale solo per l'albero che lo ha dato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdNodo(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genere {
    Cartella,
    File,
    /// I file più piccoli di [`FILE_DA_SOLO`] di una cartella, sommati. Non ha nome.
    AltriFile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lettura {
    Completa,
    /// Qualche voce della cartella non si è lasciata leggere.
    InParte,
    /// Senza permesso, o illeggibile per un altro motivo.
    Chiusa,
    /// La protegge macOS. Con l'«Accesso completo al disco» si apre, tranne alcune di sistema che restano chiuse a tutti.
    Protetta,
    /// Sta solo nel cloud: non si apre.
    SoloCloud,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nodo {
    /// Nome nel sistema. Per la radice è il percorso intero.
    pub nome: Box<OsStr>,
    pub su: Option<IdNodo>,
    pub genere: Genere,
    pub lettura: Lettura,
    /// Tutto quello che c'è dentro, compreso il nodo stesso.
    pub totali: Totali,
    /// Ultima modifica, in secondi dal 1970. Per i file sommati è quella del più recente, zero se non si sa.
    pub modificata: i64,
    primo: u32,
    quanti: u32,
}

impl Nodo {
    pub(crate) fn nuovo(nome: Box<OsStr>, su: Option<IdNodo>, genere: Genere, lettura: Lettura, totali: Totali, modificata: i64) -> Nodo {
        Nodo { nome, su, genere, lettura, totali, modificata, primo: 0, quanti: 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Albero {
    /// La radice è la prima. I figli di un nodo stanno di fila, dal più pesante.
    nodi: Vec<Nodo>,
}

impl Albero {
    /// `nodi` in ordine di numero: la radice è lo zero e ogni nodo viene dopo la sua cartella.
    /// Ogni nodo arriva con il peso suo, senza quello dei figli.
    pub(crate) fn costruisci(mut nodi: Vec<Nodo>) -> Albero {
        let su = |n: &Nodo| n.su.map_or(0, |s| s.0 as usize);
        for i in (1..nodi.len()).rev() {
            let t = nodi[i].totali;
            let sopra = su(&nodi[i]);
            nodi[sopra].totali.somma(&t);
        }
        let mut in_fila: Vec<u32> = (1..nodi.len() as u32).collect();
        in_fila.sort_unstable_by(|a, b| {
            let chiave = |i: u32| {
                let n = &nodi[i as usize];
                (su(n), Reverse(n.totali.occupata), Reverse(n.totali.logica), &n.nome)
            };
            chiave(*a).cmp(&chiave(*b))
        });
        // Dove comincia, nella fila, il gruppo dei figli di ogni nodo.
        let mut inizio = vec![0_u32; nodi.len() + 1];
        for n in &nodi[1..] {
            inizio[su(n) + 1] += 1;
        }
        for i in 1..inizio.len() {
            inizio[i] += inizio[i - 1];
        }
        // Un livello dopo l'altro, così i figli di un nodo restano vicini anche nell'albero finito.
        let mut vecchi: Vec<Option<Nodo>> = nodi.into_iter().map(Some).collect();
        let mut fatti: Vec<Nodo> = Vec::with_capacity(vecchi.len());
        fatti.extend(vecchi[0].take());
        let mut numeri = vec![0_u32];
        for p in 0.. {
            let Some(vecchio) = numeri.get(p).map(|v| *v as usize) else { break };
            let figli = &in_fila[inizio[vecchio] as usize..inizio[vecchio + 1] as usize];
            (fatti[p].primo, fatti[p].quanti) = (fatti.len() as u32, figli.len() as u32);
            for f in figli {
                numeri.push(*f);
                fatti.extend(vecchi[*f as usize].take().map(|n| Nodo { su: Some(IdNodo(p as u32)), ..n }));
            }
        }
        Albero { nodi: fatti }
    }

    /// Rimette insieme un albero salvato. `None` se i nodi non sono nell'ordine in cui li mette [`Albero::costruisci`].
    pub(crate) fn da_nodi(mut nodi: Vec<Nodo>) -> Option<Albero> {
        if nodi.first()?.su.is_some() {
            return None;
        }
        let mut ultima = 0;
        for i in 1..nodi.len() {
            let su = nodi[i].su?.0 as usize;
            if su >= i || su < ultima || nodi[su].genere != Genere::Cartella {
                return None;
            }
            ultima = su;
            if nodi[su].quanti == 0 {
                nodi[su].primo = i as u32;
            }
            nodi[su].quanti += 1;
        }
        // Le cartelle vuote e i file indicano il posto dove sarebbero i loro figli, come in un albero nuovo.
        let mut posto = 1;
        for n in &mut nodi {
            n.primo = posto;
            posto += n.quanti;
        }
        Some(Albero { nodi })
    }

    pub(crate) fn tutti(&self) -> &[Nodo] {
        &self.nodi
    }

    pub fn radice(&self) -> IdNodo {
        IdNodo(0)
    }

    pub fn nodo(&self, id: IdNodo) -> Option<&Nodo> {
        self.nodi.get(id.0 as usize)
    }

    /// Dal più pesante al più leggero.
    pub fn figli(&self, id: IdNodo) -> impl ExactSizeIterator<Item = IdNodo> + use<> {
        let (primo, quanti) = self.nodo(id).map_or((0, 0), |n| (n.primo, n.quanti));
        (primo..primo + quanti).map(IdNodo)
    }

    /// Il percorso intero. Per i file piccoli è quello della loro cartella.
    pub fn via(&self, id: IdNodo) -> Option<PathBuf> {
        let mut nomi = Vec::new();
        let mut qui = Some(id);
        while let Some(id) = qui {
            let n = self.nodo(id)?;
            if n.genere != Genere::AltriFile {
                nomi.push(&*n.nome);
            }
            qui = n.su;
        }
        Some(nomi.into_iter().rev().collect())
    }

    /// Quanti nodi ci sono.
    pub fn nodi(&self) -> usize {
        self.nodi.len()
    }
}
