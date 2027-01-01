//! L'anteprima di una disinstallazione. L'esecuzione, il registro e «Rimetti a posto» sono quelli della pulizia.

use super::DaTogliere;
use crate::{
    Controllo, IdNodo,
    pulizia::{Adesso, Legati, NientePiano, Piano, Protetti, Salto, VocePiano, controlla},
};
use std::{path::Path, sync::Arc};

/// L'app per prima, poi quello che si è scelto tra ciò che ha lasciato. Rilegge il disco adesso, e non tocca niente.
///
/// `scelti` sono posizioni in [`DaTogliere::residui`]. La voce numero 0 è l'app; la numero `i + 1` è il residuo `i`.
/// Se l'app l'ha già tolta il suo programma di rimozione ([`DaTogliere::senza_app`]) la voce 0 non c'è.
pub fn anteprima(d: &Arc<DaTogliere>, scelti: &[usize], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Piano, NientePiano> {
    if scelti.iter().any(|s| *s >= d.residui().len()) {
        return Err(NientePiano::NumeroInventato);
    }
    let residui = d.residui().iter().enumerate().filter(|(i, _)| scelti.contains(i)).map(|(i, (via, _))| (i + 1, via.as_path()));
    let mut legati = Legati::default();
    let mut voci: Vec<VocePiano> = Vec::new();
    let lei = (!d.tolta()).then(|| (0, d.app()));
    // Tolta, e rimessa nel frattempo: quello che ha lasciato le serve ancora.
    let tornata = d.tolta() && d.app().symlink_metadata().is_ok();
    for (numero, via) in lei.into_iter().chain(residui) {
        let esito = controlla(via, None, Some(d), &|_| true, protetti, adesso, controllo);
        // Se si è annullato a metà, quello che si è letto non è tutto.
        if !controllo.si_continua() {
            return Err(NientePiano::Annullato);
        }
        // Se l'app resta, resta anche il resto.
        let resta = tornata || voci.first().is_some_and(|app| app.nodo == IdNodo(0) && app.salto.is_some());
        let esito = if resta { Err(Salto::AppRimasta) } else { esito };
        voci.push(voce(numero, via, esito.map(|(identita, pesi)| (identita, pesi.con(&mut legati)))));
    }
    Ok(Piano { numero: 0, quando: adesso.quando, voci, app: Some(d.clone()) })
}

fn voce(numero: usize, via: &Path, esito: Result<(crate::pulizia::Identita, (u64, u64)), Salto>) -> VocePiano {
    let (identita, (peso, libera), salto) = match esito {
        Ok((identita, pesi)) => (Some(identita), pesi, None),
        Err(salto) => (None, (0, 0), Some(salto)),
    };
    VocePiano { nodo: IdNodo(numero as u32), via: via.into(), regola: None, identita, peso, libera, trattenuti: peso - libera, salto, resta: None }
}
