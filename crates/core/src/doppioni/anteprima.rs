//! L'anteprima: di due copie uguali se ne prepara una solo se un'altra resta, ed è ancora lei.
//! La finestra manda numeri, mai percorsi.

use super::{Copia, Gruppo, confronto::al_suo_posto};
use crate::{
    Controllo, IdNodo,
    pulizia::{Adesso, CopiaCheResta, Identita, Legati, Piano, Protetti, Salto, VocePiano, controlla},
};
use std::{collections::HashSet, sync::Arc};

/// Perché non c'è un'anteprima da mostrare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Niente {
    /// Uno dei numeri non è di una copia di questi gruppi.
    NumeroInventato,
    /// Di un gruppo si sono scelte tutte le copie.
    TutteLeCopie,
    Annullato,
}

/// `scelti` sono posizioni nella fila di tutte le copie, un gruppo dopo l'altro.
pub fn anteprima(gruppi: &[Gruppo], scelti: &[usize], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Piano, Niente> {
    let quante: usize = gruppi.iter().map(|g| g.copie.len()).sum();
    if scelti.iter().any(|s| *s >= quante) {
        return Err(Niente::NumeroInventato);
    }
    let scelti: HashSet<usize> = scelti.iter().copied().collect();
    // Prima la regola, su tutti i gruppi: se uno resterebbe senza copie non si guarda nemmeno il disco.
    let mut inizio = 0;
    let mut da_fare = Vec::new();
    for g in gruppi {
        let (sue, restano): (Vec<_>, Vec<_>) = g.copie.iter().enumerate().map(|(i, c)| (inizio + i, c)).partition(|(n, _)| scelti.contains(n));
        inizio += g.copie.len();
        if !sue.is_empty() {
            if restano.is_empty() {
                return Err(Niente::TutteLeCopie);
            }
            da_fare.push((g.peso, sue, restano));
        }
    }

    // Lo stesso file sotto un altro nome non fa da copia che resta a quello che si toglie.
    let tolte: HashSet<_> = da_fare.iter().flat_map(|(_, sue, _)| sue.iter().map(|(_, c)| c.identita.id)).collect();
    let mut legati = Legati::default();
    let mut voci = Vec::new();
    for (peso, sue, mut restano) in da_fare {
        // Prima quelle che stanno solo su questo computer; a parità resta la più vecchia.
        restano.sort_by_key(|(_, c)| c.sincronizzato);
        let resta = restano.into_iter().map(|(_, c)| c).find(|c| !tolte.contains(&c.identita.id) && al_suo_posto(&c.via, c.identita)).map(che_resta);
        for (numero, c) in sue {
            let esito = match &resta {
                Some(_) => controlla(&c.via, None, None, &|i: &Identita| *i == c.identita, protetti, adesso, controllo),
                None => Err(Salto::CopiaCambiata),
            };
            if controllo.annullato() {
                return Err(Niente::Annullato);
            }
            let (identita, (peso, libera), salto) = match esito {
                Ok((identita, pesi)) => (Some(identita), pesi.con(&mut legati), None),
                Err(salto) => (None, (peso, 0), Some(salto)),
            };
            let trattenuti = if identita.is_some() { peso - libera } else { 0 };
            voci.push(VocePiano { nodo: IdNodo(numero as u32), via: c.via.clone(), regola: None, identita, peso, libera, trattenuti, salto, resta: resta.clone() });
        }
    }
    voci.sort_by_key(|v| v.nodo.0);
    Ok(Piano { numero: 0, quando: adesso.quando, voci, app: None })
}

fn che_resta(c: &Copia) -> Arc<CopiaCheResta> {
    Arc::new(CopiaCheResta { via: c.via.clone(), identita: c.identita, sincronizzata: c.sincronizzato })
}
