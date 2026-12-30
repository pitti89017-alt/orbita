//! L'unico posto che chiede a uno strumento di togliere qualcosa.

use super::{Adesso, Azione, Peso, Rifiutata, Strumento, Taccuino, Trovata};
use crate::Guasto;
use std::{
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Esito {
    /// Non c'è più: riletto, non solo detto dallo strumento.
    Fatta,
    /// È rimasta com'era.
    Rifiutata(Rifiutata),
    /// Lo strumento ci sta ancora lavorando, o non dice com'è andata.
    NonSo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provata {
    pub esito: Esito,
    /// Lo spazio in più sul disco, misurato. Zero è una risposta vera.
    pub liberati: Option<u64>,
}

/// Chiede allo strumento di togliere questa cosa. Niente diario, niente azione: se non ci si può scrivere non si chiede niente, e il guasto torna indietro.
///
/// `liberi`: i byte liberi del disco adesso. `pazienza`: quanto si aspetta, dopo, che sparisca e che lo spazio torni.
pub fn usa(t: &Trovata, strumento: &dyn Strumento, diario: &impl Taccuino, quando: i64, liberi: &dyn Fn() -> Option<u64>, pazienza: Duration) -> Result<Provata, Guasto> {
    let senza = |esito| Ok(Provata { esito, liberati: None });
    // Quello che si vede e basta non ha un'azione, qualunque cosa chieda la finestra.
    let Some(azione) = &t.azione else { return senza(Esito::Rifiutata(Rifiutata::Altro(String::new()))) };
    match strumento.adesso(azione) {
        Adesso::CE(segno) if segno == t.segno => {}
        // Chi l'ha scelta non l'ha vista così: un nome dato per tenerla, un simulatore usato nel frattempo.
        Adesso::CE(_) => return senza(Esito::Rifiutata(Rifiutata::Cambiata)),
        Adesso::InUso => return senza(Esito::Rifiutata(Rifiutata::InUso)),
        Adesso::NonCePiu => return senza(Esito::Rifiutata(Rifiutata::Sparita)),
        Adesso::NonSiSa => return senza(Esito::Rifiutata(Rifiutata::NonRisponde)),
    }
    let prima = liberi();
    let voce = diario.con(|d| d.annota(azione, t, quando))?;
    let detto = strumento.fai(azione);
    if detto == Err(Rifiutata::Lento) {
        // Nel diario resta «previsto»: si saprà quando avrà finito.
        return senza(Esito::NonSo);
    }
    let entro = Instant::now() + pazienza;
    let adesso = loop {
        let adesso = strumento.adesso(azione);
        if detto.is_err() || adesso == Adesso::NonCePiu || !aspetta(entro) {
            break adesso;
        }
    };
    let esito = match (adesso, detto) {
        // La cache può averne già di nuova: conta che lo strumento abbia detto di sì.
        (_, Ok(())) if matches!(azione, Azione::CacheDocker(_)) => Esito::Fatta,
        (Adesso::NonCePiu, Err(Rifiutata::Sparita)) => Esito::Rifiutata(Rifiutata::Sparita),
        (Adesso::NonCePiu, _) => Esito::Fatta,
        // Se si è chiuso a metà, non si sa a che punto era.
        (Adesso::NonSiSa, Err(Rifiutata::Altro(_))) => Esito::NonSo,
        (_, Err(perche)) => Esito::Rifiutata(perche),
        (Adesso::NonSiSa, Ok(())) => Esito::NonSo,
        (Adesso::CE(_) | Adesso::InUso, Ok(())) => Esito::Rifiutata(Rifiutata::Resta),
    };
    let liberati = if esito == Esito::Fatta { tornati(t.peso, prima, liberi, entro) } else { None };
    // Se adesso il diario non si scrive più, la voce resta «previsto» e si chiarisce alla prossima apertura.
    let _ = match &esito {
        Esito::Fatta => diario.con(|d| d.fatta(voce, liberati)),
        Esito::Rifiutata(perche) => diario.con(|d| d.rifiutata(voce, perche)),
        Esito::NonSo => Ok(()),
    };
    Ok(Provata { esito, liberati })
}

/// Lo spazio torna un po' dopo: si aspetta che ne sia tornata almeno metà, ma non per sempre. Quello che si dice è il misurato.
fn tornati(peso: Peso, prima: Option<u64>, liberi: &dyn Fn() -> Option<u64>, entro: Instant) -> Option<u64> {
    let prima = prima?;
    let atteso = peso.byte().map_or(u64::MAX, |p| p / 2);
    loop {
        let tornati = liberi()?.saturating_sub(prima);
        if tornati >= atteso || !aspetta(entro) {
            return Some(tornati);
        }
    }
}

/// Falso se il tempo è finito.
fn aspetta(entro: Instant) -> bool {
    let resta = entro.saturating_duration_since(Instant::now());
    thread::sleep(resta.min(Duration::from_millis(300)));
    !resta.is_zero()
}
