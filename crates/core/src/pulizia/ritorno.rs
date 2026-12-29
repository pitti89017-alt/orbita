//! Dopo il Cestino: rimettere a posto, o eliminare per sempre.
//!
//! Si lavora solo su quello che secondo il registro ce l'ha messo Orbita, e solo se in quel posto c'è ancora proprio quello.

use super::{Registro, Stato, VoceRegistro, chi_c_e};
use crate::{Controllo, Guasto};
use orbita_platform::{Cestino, DataCartella, Rifiuto};
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ritorno {
    Fatto,
    Resta(Resta),
}

/// Perché una voce non è tornata a posto, o non è stata eliminata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resta {
    /// Dove stava c'è già qualcos'altro.
    Occupato,
    /// La cartella in cui stava non c'è più, o adesso è un collegamento.
    SenzaCartella,
    /// Nel Cestino non c'è più, e non l'ha tolta Orbita.
    Svuotato,
    /// Un programma lo tiene aperto.
    InUso,
    SenzaPermesso,
    /// Dentro c'è un altro disco collegato: eliminandola si svuoterebbe anche quello.
    AltroDisco,
    NonRiuscito,
    /// Il registro non si lascia scrivere.
    SenzaRegistro,
    /// Ci si è fermati prima di arrivarci.
    Interrotto,
}

impl Resta {
    /// Un nome breve, da cui la finestra ricava la frase.
    pub fn chiave(self) -> &'static str {
        match self {
            Resta::Occupato => "posto-occupato",
            Resta::SenzaCartella => "senza-cartella",
            Resta::Svuotato => "svuotato",
            Resta::InUso => "occupato",
            Resta::SenzaPermesso => "senza-permesso",
            Resta::AltroDisco => "altro-disco",
            Resta::NonRiuscito => "non-riuscito",
            Resta::SenzaRegistro => "senza-registro",
            Resta::Interrotto => "interrotto",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VoceTornata {
    /// Com'era nel registro prima di toccarla.
    pub voce: VoceRegistro,
    pub esito: Ritorno,
}

#[derive(Debug, Clone)]
pub struct Eliminazione {
    pub voci: Vec<VoceTornata>,
    /// Quanti byte liberi in più ha il disco. `None` se il sistema non lo dice.
    pub liberati: Option<u64>,
}

/// Rimette dov'erano le voci di un'operazione che sono ancora nel Cestino. Non scrive mai sopra a niente. `avanza` dice quante sono fatte.
pub fn rimetti(operazione: u64, cestino: &dyn Cestino, registro: &mut Registro, controllo: &Controllo, quando: i64, avanza: &dyn Fn(usize)) -> Result<Vec<VoceTornata>, Guasto> {
    let voci = in_giro(operazione, &[Stato::NelCestino], cestino, registro, quando)?;
    Ok(una_per_una(voci, controllo, avanza, |v| {
        let dove = match (v.stato, &v.dove) {
            (Stato::NelCestino, Some(dove)) => dove,
            // Qualcun altro l'ha già rimessa a posto.
            (Stato::Rimesso, _) => return (Ritorno::Fatto, true),
            _ => return (Ritorno::Resta(Resta::Svuotato), true),
        };
        if let Err(resta) = e_ancora_lei(cestino, v, dove).and_then(|()| c_e_la_cartella(&v.via)) {
            return (Ritorno::Resta(resta), true);
        }
        let data = DataCartella::di(&v.via);
        let esito = match cestino.rimetti(dove, &v.via) {
            // Il sistema ha detto di sì, ma nel Cestino c'è ancora.
            Ok(()) if e_ancora_lei(cestino, v, dove).is_ok() => Ritorno::Resta(Resta::NonRiuscito),
            Ok(()) => Ritorno::Fatto,
            // Il sistema ha detto di no, ma conta dov'è.
            Err(_) if matches!(chi_c_e(&v.via), Ok(Some(chi)) if chi.e_ancora(v.id)) => Ritorno::Fatto,
            // Non c'è più lei, o non c'è più il posto.
            Err(Rifiuto::Sparito) => Ritorno::Resta(e_ancora_lei(cestino, v, dove).err().unwrap_or(Resta::SenzaCartella)),
            Err(no) => Ritorno::Resta(resta(no)),
        };
        if let (Ritorno::Fatto, Some(data)) = (esito, data) {
            data.rimetti();
        }
        let scritto = esito != Ritorno::Fatto || registro.segna(v.numero, Stato::Rimesso, None, quando).is_ok();
        (esito, scritto)
    }))
}

/// Elimina per sempre le voci di un'operazione che sono ancora nel Cestino. Il resto del Cestino non si tocca.
///
/// `liberi` dice quanti byte ha liberi il disco: lo spazio che torna si misura, non si calcola.
pub fn elimina(operazione: u64, cestino: &dyn Cestino, registro: &mut Registro, controllo: &Controllo, quando: i64, liberi: &dyn Fn() -> Option<u64>, avanza: &dyn Fn(usize)) -> Result<Eliminazione, Guasto> {
    let voci = in_giro(operazione, &[Stato::NelCestino, Stato::Elimino], cestino, registro, quando)?;
    let prima = liberi();
    let voci = una_per_una(voci, controllo, avanza, |v| {
        let dove = match (v.stato, &v.dove) {
            (Stato::NelCestino | Stato::Elimino, Some(dove)) => dove,
            (Stato::Eliminato, _) => return (Ritorno::Fatto, true),
            _ => return (Ritorno::Resta(Resta::Svuotato), true),
        };
        if let Err(resta) = e_ancora_lei(cestino, v, dove) {
            return (Ritorno::Resta(resta), true);
        }
        // Prima si scrive: da qui in poi una cartella può essere già a metà, e non si può più rimettere a posto.
        if registro.segna(v.numero, Stato::Elimino, Some(dove), quando).is_err() {
            return (Ritorno::Resta(Resta::SenzaRegistro), false);
        }
        // Conta se c'è ancora, più di quello che ha risposto il sistema.
        let esito = match (cestino.elimina(dove), cestino.chi(dove)) {
            (Ok(()), Ok(Some(chi))) if chi.e_ancora(v.id) => Ritorno::Resta(Resta::NonRiuscito),
            (Ok(()), _) | (Err(_), Ok(None)) => Ritorno::Fatto,
            (Err(no), _) => Ritorno::Resta(resta(no)),
        };
        let (stato, dove) = match esito {
            Ritorno::Fatto => (Stato::Eliminato, None),
            // Ci si è fermati prima di cominciare.
            Ritorno::Resta(Resta::AltroDisco) => (v.stato, Some(dove)),
            // Un file solo o c'è o non c'è: questo è ancora intero.
            _ if !v.cartella && v.stato == Stato::NelCestino => (Stato::NelCestino, Some(dove)),
            _ => (Stato::Elimino, Some(dove)),
        };
        (esito, registro.segna(v.numero, stato, dove.map(|d| d.as_path()), quando).is_ok())
    });
    let attesi = voci.iter().filter(|v| v.esito == Ritorno::Fatto).map(|v| v.voce.libera).sum();
    Ok(Eliminazione { liberati: prima.and_then(|prima| liberati(prima, attesi, liberi)), voci })
}

/// Le voci di un'operazione in uno di questi stati, dopo aver guardato dove sono davvero.
fn in_giro(operazione: u64, quali: &[Stato], cestino: &dyn Cestino, registro: &mut Registro, quando: i64) -> Result<Vec<VoceRegistro>, Guasto> {
    let leggi = |r: &Registro| Ok::<_, Guasto>(r.operazione(operazione)?.map(|o| o.voci).unwrap_or_default());
    let numeri: Vec<u64> = leggi(registro)?.iter().filter(|v| quali.contains(&v.stato)).map(|v| v.numero).collect();
    if numeri.is_empty() {
        return Ok(vec![]);
    }
    registro.riconcilia(cestino, quando)?;
    Ok(leggi(registro)?.into_iter().filter(|v| numeri.contains(&v.numero)).collect())
}

/// `fai` dice com'è andata, e se il registro si è lasciato scrivere: se no, le altre restano dove sono.
fn una_per_una(voci: Vec<VoceRegistro>, controllo: &Controllo, avanza: &dyn Fn(usize), mut fai: impl FnMut(&VoceRegistro) -> (Ritorno, bool)) -> Vec<VoceTornata> {
    let mut si_scrive = true;
    let una = |(i, voce): (usize, VoceRegistro)| {
        let esito = if !si_scrive {
            Ritorno::Resta(Resta::SenzaRegistro)
        } else if !controllo.si_continua() {
            Ritorno::Resta(Resta::Interrotto)
        } else {
            let (esito, scritto) = fai(&voce);
            si_scrive = scritto;
            esito
        };
        avanza(i + 1);
        VoceTornata { voce, esito }
    };
    voci.into_iter().enumerate().map(una).collect()
}

fn e_ancora_lei(cestino: &dyn Cestino, v: &VoceRegistro, dove: &Path) -> Result<(), Resta> {
    match cestino.chi(dove) {
        Ok(Some(chi)) if chi.e_ancora(v.id) => Ok(()),
        // Un Cestino che non si lascia guardare sembra vuoto.
        Ok(_) if cestino.pronto().is_err() => Err(Resta::SenzaPermesso),
        Ok(_) => Err(Resta::Svuotato),
        Err(_) => Err(Resta::SenzaPermesso),
    }
}

/// La cartella in cui stava non si ricrea: se l'utente l'ha tolta, lo decide lui.
fn c_e_la_cartella(via: &Path) -> Result<(), Resta> {
    match via.parent().map(chi_c_e) {
        Some(Ok(Some(_))) => Ok(()),
        Some(Err(_)) => Err(Resta::SenzaPermesso),
        _ => Err(Resta::SenzaCartella),
    }
}

fn resta(no: Rifiuto) -> Resta {
    match no {
        Rifiuto::Occupato => Resta::Occupato,
        Rifiuto::InUso => Resta::InUso,
        Rifiuto::SenzaPermesso => Resta::SenzaPermesso,
        Rifiuto::Sparito => Resta::Svuotato,
        Rifiuto::AltroDisco => Resta::AltroDisco,
        Rifiuto::NonCiSta | Rifiuto::Altro(_) => Resta::NonRiuscito,
    }
}

/// Il disco può metterci un momento ad accorgersi dello spazio che è tornato: si aspetta, ma poco.
fn liberati(prima: u64, attesi: u64, liberi: &dyn Fn() -> Option<u64>) -> Option<u64> {
    let inizio = Instant::now();
    loop {
        let tornati = liberi()?.saturating_sub(prima);
        if tornati >= attesi || inizio.elapsed() > Duration::from_secs(2) {
            return Some(tornati);
        }
        thread::sleep(Duration::from_millis(100));
    }
}
