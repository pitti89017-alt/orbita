//! Meglio toglierlo o tenerlo? Si risponde solo con quello che si può controllare: la regola, il peso, da quanto è fermo, se l'app c'è ancora.
//! È un consiglio: non sceglie niente da solo, e l'anteprima ricontrolla tutto lo stesso.

use super::{Candidato, Livello, Regola};
use crate::Vista;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cosa {
    Togli,
    Tieni,
    /// Orbita non può dirlo: serve chi usa il computer.
    Guarda,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Perche {
    SiRicrea,
    /// Si ricrea da solo, ma subito e per poco spazio.
    PesaPoco,
    /// L'app che l'ha creata non è su questo computer.
    SenzaApp,
    Fermo,
    Usato,
    /// Lo spiega la regola, in `dubbio`.
    Dubbio,
    /// L'analisi non ha potuto guardare tutto: non si sa da quanto è fermo.
    NonSiSa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Consiglio {
    pub cosa: Cosa,
    pub perche: Perche,
}

/// Giorni entro cui una cache è appena stata usata: si riempirebbe di nuovo subito.
const APPENA_USATA: u32 = 7;
/// Sotto questo peso, in byte, non vale la pena di svuotarla ogni volta.
const POCO: u64 = 100_000_000;
/// Un'app che manca può lasciare qualcosa che ancora lavora: si aspetta che la cartella sia ferma da un mese.
const SENZA_APP: u32 = 30;
/// Come i progetti: tre mesi senza nessun cambiamento.
const FERMO: u32 = 90;

/// `installata` dice se c'è un'app con quel nome interno, `None` se il sistema non lo sa.
pub fn consiglia(vista: &Vista, c: &Candidato, installata: &dyn Fn(&str) -> Option<bool>) -> Consiglio {
    let r = &vista.regole()[c.regola];
    let analisi = vista.analisi();
    let certo = || {
        let via = analisi.albero.via(c.nodo).map(|v| analisi.disco.da_fuori(&v));
        r.salvo_accanto.iter().any(|f| via.as_ref().and_then(|v| v.parent()).is_some_and(|su| su.join(f).is_file()))
    };
    let nome = || analisi.albero.nodo(c.nodo).map(|n| n.nome.to_string_lossy().into_owned()).unwrap_or_default();
    decidi(r, c, certo, || c_e_l_app(r, &nome(), installata))
}

fn decidi(r: &Regola, c: &Candidato, certo: impl Fn() -> bool, app: impl Fn() -> Option<bool>) -> Consiglio {
    let (cosa, perche) = match (c.livello, c.fermo) {
        _ if r.dubbio.is_some() && !certo() => (Cosa::Guarda, Perche::Dubbio),
        (Livello::Verde, Some(g)) if g < APPENA_USATA && c.peso < POCO => (Cosa::Tieni, Perche::PesaPoco),
        (Livello::Verde, _) => (Cosa::Togli, Perche::SiRicrea),
        (_, None) => (Cosa::Guarda, Perche::NonSiSa),
        (_, Some(g)) if g >= SENZA_APP && app() == Some(false) => (Cosa::Togli, Perche::SenzaApp),
        (_, Some(g)) if g >= FERMO => (Cosa::Togli, Perche::Fermo),
        _ => (Cosa::Tieni, Perche::Usato),
    };
    Consiglio { cosa, perche }
}

/// `None` se dalla regola e dal nome della cartella non si capisce quale app sia.
fn c_e_l_app(r: &Regola, cartella: &str, installata: &dyn Fn(&str) -> Option<bool>) -> Option<bool> {
    let nomi: Vec<&str> = if r.generica { nomi_interni(cartella) } else { r.app.iter().map(String::as_str).collect() };
    let risposte: Option<Vec<bool>> = nomi.into_iter().map(installata).collect();
    risposte.filter(|r| !r.is_empty()).map(|r| r.contains(&true))
}

/// «com.hnc.Discord.ShipIt» può essere un'app o un pezzo di «com.hnc.Discord». Vuoto se non è fatto come un nome interno.
fn nomi_interni(cartella: &str) -> Vec<&str> {
    let pezzi: Vec<&str> = cartella.split('.').collect();
    let buono = |p: &&str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let dominio = (2..=3).contains(&pezzi[0].len()) && pezzi[0].chars().all(|c| c.is_ascii_lowercase());
    if pezzi.len() < 3 || !dominio || !pezzi.iter().all(buono) {
        return Vec::new();
    }
    let mut fine = cartella.len();
    (3..=pezzi.len()).rev().map(|quanti| {
        let nome = &cartella[..fine];
        fine -= pezzi[quanti - 1].len() + 1;
        nome
    }).collect()
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::{IdNodo, pulizia::tutte_le_regole};

    #[test]
    fn un_nome_interno_si_riconosce_dalla_forma() {
        assert_eq!(nomi_interni("com.hnc.Discord.ShipIt"), ["com.hnc.Discord.ShipIt", "com.hnc.Discord"]);
        assert_eq!(nomi_interni("ru.keepcoder.Telegram"), ["ru.keepcoder.Telegram"]);
        for no in ["Google", "node-gyp", "go-build", "Firefox.app", "com.uno", "com..x", "v1.2.3", "Com.una.app", "com.una app.x", "node.js.cache", "", "."] {
            assert!(nomi_interni(no).is_empty(), "{no}");
        }
    }

    #[test]
    fn i_confini_sono_quelli_scritti() {
        let regola = |dubbio: Option<&str>| Regola { dubbio: dubbio.map(Into::into), ..tutte_le_regole().regole[0].clone() };
        let candidato = |livello, peso, fermo| Candidato { nodo: IdNodo(0), regola: 0, livello, peso, modificata: 0, fermo };
        let v = |livello, peso, fermo, app: Option<bool>| {
            let Consiglio { cosa, perche } = decidi(&regola(None), &candidato(livello, peso, fermo), || false, || app);
            (cosa, perche)
        };
        let (togli, tieni) = (Cosa::Togli, Cosa::Tieni);
        assert_eq!(v(Livello::Verde, POCO - 1, Some(6), None), (tieni, Perche::PesaPoco));
        assert_eq!(v(Livello::Verde, POCO, Some(6), None), (togli, Perche::SiRicrea));
        assert_eq!(v(Livello::Verde, 1, Some(7), None), (togli, Perche::SiRicrea));
        assert_eq!(v(Livello::Verde, 1, None, None), (togli, Perche::SiRicrea));
        assert_eq!(v(Livello::Giallo, POCO * 90, Some(29), Some(false)), (tieni, Perche::Usato));
        assert_eq!(v(Livello::Giallo, 1, Some(30), Some(false)), (togli, Perche::SenzaApp));
        assert_eq!(v(Livello::Giallo, 1, Some(89), Some(true)), (tieni, Perche::Usato));
        assert_eq!(v(Livello::Giallo, 1, Some(90), Some(true)), (togli, Perche::Fermo));
        assert_eq!(v(Livello::Giallo, 1, None, Some(false)), (Cosa::Guarda, Perche::NonSiSa));
        // Il dubbio della regola vince su tutto, finché non c'è la prova che lo toglie.
        let dubbia = regola(Some("Guardaci."));
        let c = candidato(Livello::Giallo, 1, Some(400));
        assert_eq!(decidi(&dubbia, &c, || false, || None).perche, Perche::Dubbio);
        assert_eq!(decidi(&dubbia, &c, || true, || None).perche, Perche::Fermo);
    }
}
