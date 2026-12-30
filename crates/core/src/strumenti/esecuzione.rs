//! L'unico posto che chiede a uno strumento di togliere qualcosa.

use super::{Adesso, Azione, Diario, Peso, Rifiutata, Strumento, Trovata};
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
    /// Non si è potuto scrivere nel diario, quindi non si è chiesto niente.
    SenzaDiario,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provata {
    pub esito: Esito,
    /// Lo spazio in più sul disco, misurato. Zero è una risposta vera.
    pub liberati: Option<u64>,
}

/// Una per ogni scelta, nello stesso ordine.
pub type Riepilogo = Vec<Provata>;

/// Chiede allo strumento di togliere queste cose, una per volta. Niente diario, niente azione.
///
/// `liberi`: i byte liberi del disco adesso. `pazienza`: quanto si aspetta, dopo ognuna, che sparisca e che lo spazio torni.
pub fn usa(scelte: &[Trovata], strumento: &dyn Strumento, diario: &mut Diario, quando: i64, liberi: &dyn Fn() -> Option<u64>, pazienza: Duration, avanza: &dyn Fn(usize)) -> Riepilogo {
    let fatte = scelte.iter().enumerate().map(|(i, t)| {
        let p = una(t, strumento, diario, quando, liberi, pazienza);
        avanza(i + 1);
        p
    });
    fatte.collect()
}

fn una(t: &Trovata, strumento: &dyn Strumento, diario: &mut Diario, quando: i64, liberi: &dyn Fn() -> Option<u64>, pazienza: Duration) -> Provata {
    let senza = |esito| Provata { esito, liberati: None };
    // Quello che si vede e basta non ha un'azione, qualunque cosa chieda la finestra.
    let Some(azione) = &t.azione else { return senza(Esito::Rifiutata(Rifiutata::Altro(String::new()))) };
    match strumento.adesso(azione) {
        Adesso::CE => {}
        Adesso::InUso => return senza(Esito::Rifiutata(Rifiutata::InUso)),
        Adesso::NonCePiu => return senza(Esito::Rifiutata(Rifiutata::Sparita)),
        Adesso::NonSiSa => return senza(Esito::Rifiutata(Rifiutata::NonRisponde)),
    }
    let prima = liberi();
    let Ok(voce) = diario.annota(azione, t, quando) else { return senza(Esito::SenzaDiario) };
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
        (_, Ok(())) if *azione == Azione::CacheDocker => Esito::Fatta,
        (Adesso::NonCePiu, Err(Rifiutata::Sparita)) => Esito::Rifiutata(Rifiutata::Sparita),
        (Adesso::NonCePiu, _) => Esito::Fatta,
        // Se si è chiuso a metà, non si sa a che punto era.
        (Adesso::NonSiSa, Err(Rifiutata::Altro(_))) => Esito::NonSo,
        (_, Err(perche)) => Esito::Rifiutata(perche),
        (Adesso::NonSiSa, Ok(())) => Esito::NonSo,
        (Adesso::CE | Adesso::InUso, Ok(())) => Esito::Rifiutata(Rifiutata::Resta),
    };
    let liberati = if esito == Esito::Fatta { tornati(t.peso, prima, liberi, entro) } else { None };
    // Se adesso il diario non si scrive più, la voce resta «previsto» e si chiarisce alla prossima apertura.
    let _ = match &esito {
        Esito::Fatta => diario.fatta(voce, liberati),
        Esito::Rifiutata(perche) => diario.rifiutata(voce, perche),
        Esito::NonSo | Esito::SenzaDiario => Ok(()),
    };
    Provata { esito, liberati }
}

/// Lo spazio torna un po' dopo: si aspetta che ne sia tornata almeno metà, ma non per sempre. Quello che si dice è il misurato.
fn tornati(peso: Peso, prima: Option<u64>, liberi: &dyn Fn() -> Option<u64>, entro: Instant) -> Option<u64> {
    let prima = prima?;
    let atteso = match peso {
        Peso::Esatto(p) | Peso::Almeno(p) => p / 2,
        Peso::NonSiSa => u64::MAX,
    };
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
