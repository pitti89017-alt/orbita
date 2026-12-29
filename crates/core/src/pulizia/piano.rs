//! L'anteprima: cosa succederebbe togliendo quello che è stato scelto. Rilegge il disco adesso, e non tocca niente.

use super::{
    Divieto, Identita, Motivo, Protetti, Regola, aperte,
    candidati::{GIORNO, NON_SI_SA, ha_la_prova, recenti},
    guarda, lettore_preciso,
};
use crate::{Albero, Controllo, Genere, IdNodo, Progresso, Vista, analizza, blocca, lavoratori};
use orbita_platform::{Aperta, IdFile, Lettore, Tipo, Voce};
use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

/// Per quanto un'anteprima resta buona, in secondi.
const VALE: i64 = 600;

/// Perché una voce si lascia stare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Salto {
    /// Il nome dell'app da chiudere.
    AppAperta(String),
    /// Non è più com'era nell'analisi, o non vale più quello che dice la regola.
    Cambiato,
    Sparito,
    Vietato(Divieto),
    /// Il sistema non dice quali app sono aperte, e questa voce è di un'app.
    InUso,
    /// Una parte non si lascia guardare: non si può dire cosa c'è dentro.
    SenzaPermesso,
}

#[derive(Debug, Clone)]
pub struct VocePiano {
    pub nodo: IdNodo,
    /// Il posto della regola in [`Vista::regole`]. `None` se l'ha scelta l'utente.
    pub regola: Option<usize>,
    /// `None` se si salta.
    pub identita: Option<Identita>,
    /// Quanto pesa adesso, o quanto pesava nell'analisi se si salta.
    pub peso: u64,
    /// Lo spazio che torna di sicuro.
    pub libera: u64,
    /// Lo spazio che resta occupato: lo usano anche copie, istantanee o altri nomi dello stesso file.
    pub trattenuti: u64,
    pub salto: Option<Salto>,
}

#[derive(Debug, Clone)]
pub struct Piano {
    /// Zero finché non lo tiene [`Piani`].
    pub numero: u64,
    /// In secondi dal 1970.
    pub quando: i64,
    pub voci: Vec<VocePiano>,
}

/// Perché non c'è un'anteprima da mostrare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NientePiano {
    /// Uno dei numeri non è di una voce di questa analisi.
    NumeroInventato,
    Annullato,
}

/// Il computer in questo momento.
pub struct Adesso<'a> {
    pub quando: i64,
    /// `None` se il sistema non lo dice.
    pub aperte: Option<Vec<Aperta>>,
    pub lettore: &'a dyn Lettore,
}

impl Adesso<'static> {
    pub fn del_sistema() -> Self {
        let quando = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        Adesso { quando, aperte: aperte(), lettore: lettore_preciso() }
    }
}

/// L'ultima anteprima mostrata. Si usa una volta sola, e solo se è ancora fresca.
#[derive(Default)]
pub struct Piani {
    ultimo: u64,
    vivo: Option<Piano>,
}

impl Piani {
    /// Le dà un numero. Quella di prima non vale più.
    pub fn metti(&mut self, piano: Piano) -> &Piano {
        self.ultimo += 1;
        self.vivo.insert(Piano { numero: self.ultimo, ..piano })
    }

    pub fn prendi(&mut self, numero: u64, adesso: i64) -> Option<Piano> {
        self.vivo.take_if(|p| p.numero == numero).filter(|p| (0..=VALE).contains(&(adesso - p.quando)))
    }

    /// È arrivata una nuova analisi: i numeri dei nodi non sono più gli stessi.
    pub fn scade(&mut self) {
        self.vivo = None;
    }
}

/// Quello che sta dentro a un'altra scelta si conta una volta sola.
pub fn prepara(vista: &Vista, scelti: &[IdNodo], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Piano, NientePiano> {
    let a = &vista.analisi().albero;
    if scelti.iter().any(|s| a.nodo(*s).is_none_or(|n| n.genere == Genere::AltriFile)) {
        return Err(NientePiano::NumeroInventato);
    }
    let tutti: HashSet<IdNodo> = scelti.iter().copied().collect();
    let di_chi: HashMap<IdNodo, usize> = vista.candidati().iter().map(|c| (c.nodo, c.regola)).collect();
    let mut visti = HashSet::new();
    let esterni = scelti.iter().filter(|s| visti.insert(**s) && std::iter::successors(a.nodo(**s).and_then(|n| n.su), |i| a.nodo(*i)?.su).all(|su| !tutti.contains(&su)));

    let mut legati = Legati::default();
    let mut voci = Vec::new();
    for nodo in esterni {
        let regola = di_chi.get(nodo).copied();
        let voce = |identita, peso, libera: u64, salto| VocePiano { nodo: *nodo, regola, identita, peso, libera, trattenuti: if identita.is_some() { peso - libera } else { 0 }, salto };
        let esito = una(vista, *nodo, regola.map(|r| &vista.regole()[r]), protetti, adesso, controllo);
        // Se si è annullato a metà, quello che si è letto non è tutto.
        if !controllo.si_continua() {
            return Err(NientePiano::Annullato);
        }
        voci.push(match esito {
            Ok((identita, pesi)) => {
                let libera = pesi.libera + legati.unisci(pesi.legati);
                voce(Some(identita), pesi.peso.max(libera), libera, None)
            }
            Err(salto) => voce(None, a.nodo(*nodo).map_or(0, |n| n.totali.occupata), 0, Some(salto)),
        });
    }
    Ok(Piano { numero: 0, quando: adesso.quando, voci })
}

fn una(vista: &Vista, nodo: IdNodo, regola: Option<&Regola>, protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<(Identita, Pesi), Salto> {
    let analisi = vista.analisi();
    let (n, via) = analisi.albero.nodo(nodo).zip(analisi.albero.via(nodo)).ok_or(Salto::Sparito)?;
    let via = analisi.disco.da_fuori(&via);

    let identita = protetti.permette(&via, if regola.is_some() { Motivo::Regola } else { Motivo::Scelta }).map_err(|d| match d {
        Divieto::NonSiLegge(io::ErrorKind::NotFound) => Salto::Sparito,
        Divieto::NonSiLegge(_) => Salto::SenzaPermesso,
        d => Salto::Vietato(d),
    })?;
    let uguale = match (n.genere, identita.tipo) {
        (Genere::Cartella, Tipo::Cartella) => true,
        (Genere::File, Tipo::File) => identita.logica == n.totali.logica && identita.modificata == n.modificata,
        _ => false,
    };
    if !uguale {
        return Err(Salto::Cambiato);
    }
    if let Some(r) = regola {
        chiusa(r, &n.nome.to_string_lossy(), adesso.aperte.as_deref())?;
        if !ha_la_prova(&via, r) {
            return Err(Salto::Cambiato);
        }
    }

    let pesi = Pesatore { lettore: adesso.lettore, pesi: Mutex::default() };
    let mut ultima = identita.modificata;
    let mut peso = 0;
    if identita.tipo == Tipo::Cartella {
        let dentro = leggi(&via, &pesi, controllo)?;
        let tutto = dentro.nodo(dentro.radice()).map(|n| n.totali).unwrap_or_default();
        if tutto.solo_cloud > 0 {
            return Err(Salto::Vietato(Divieto::Sincronizzato));
        }
        peso = tutto.occupata;
        ultima = ultima.max(recente(&dentro)?);
    } else {
        let v = guarda(&via).ok().flatten().ok_or(Salto::Sparito)?.voce;
        peso += v.occupata;
        blocca(&pesi.pesi).aggiungi(&v);
    }
    if let Some((r, giorni)) = regola.and_then(|r| Some((r, r.fermo_da_giorni?))) {
        // Di una cartella dentro un progetto conta quando si è lavorato al progetto.
        if r.ovunque.is_some() {
            ultima = ultima.max(recente(&leggi(via.parent().ok_or(Salto::Cambiato)?, adesso.lettore, controllo)?)?);
        }
        if ultima > adesso.quando - i64::from(giorni) * GIORNO {
            return Err(Salto::Cambiato);
        }
    }
    let pesi = pesi.pesi.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok((identita, Pesi { peso, ..pesi }))
}

/// Tutta la cartella, com'è adesso. Se anche solo una parte non si legge, si lascia stare.
fn leggi(via: &Path, lettore: &dyn Lettore, controllo: &Controllo) -> Result<Albero, Salto> {
    match analizza(via, lettore, lavoratori(), controllo, &Progresso::default()) {
        Ok(e) if e.illeggibili == 0 => Ok(e.albero),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Salto::Sparito),
        _ => Err(Salto::SenzaPermesso),
    }
}

fn recente(a: &Albero) -> Result<i64, Salto> {
    recenti(a).first().copied().filter(|r| *r != NON_SI_SA).ok_or(Salto::SenzaPermesso)
}

/// L'app a cui serve questa cartella dev'essere chiusa.
fn chiusa(r: &Regola, nome: &str, aperte: Option<&[Aperta]>) -> Result<(), Salto> {
    if r.app.is_empty() && !r.generica {
        return Ok(());
    }
    let sua = |a: &&Aperta| r.app.iter().any(|app| app.eq_ignore_ascii_case(&a.chi)) || r.generica && prende_il_nome(nome, a);
    match aperte.ok_or(Salto::InUso)?.iter().find(sua) {
        Some(a) => Err(Salto::AppAperta(a.nome.clone())),
        None => Ok(()),
    }
}

/// Una cache si chiama come l'app, come il suo nome interno, o come chi l'ha fatta: «Spotify», «com.spotify.client», «Google».
fn prende_il_nome(cartella: &str, a: &Aperta) -> bool {
    let (cartella, chi) = (cartella.to_lowercase(), a.chi.to_lowercase());
    let sotto = || cartella.strip_prefix(&chi).is_some_and(|resto| resto.is_empty() || resto.starts_with('.'));
    cartella == a.nome.to_lowercase() || !chi.is_empty() && (sotto() || chi.split('.').any(|p| p == cartella))
}

#[derive(Default)]
struct Pesi {
    peso: u64,
    libera: u64,
    legati: Legati,
}

impl Pesi {
    fn aggiungi(&mut self, v: &Voce) {
        let torna = v.privata.unwrap_or(v.occupata).min(v.occupata);
        match (v.nomi, v.id) {
            (1, _) => self.libera += torna,
            // Lo spazio torna solo quando spariscono tutti i nomi.
            (2.., Some(id)) => self.legati.0.entry(id).or_insert(Legato { visti: 0, nomi: v.nomi, byte: torna }).visti += 1,
            // Non si sa quanti nomi ha: non si promette niente.
            _ => {}
        }
    }
}

struct Legato {
    visti: u32,
    nomi: u32,
    byte: u64,
}

/// I file che hanno più di un nome.
#[derive(Default)]
struct Legati(HashMap<IdFile, Legato>);

impl Legati {
    /// Aggiunge quelli di un'altra voce. Restituisce i byte dei file di cui adesso ci sono tutti i nomi.
    fn unisci(&mut self, altri: Legati) -> u64 {
        let mut tornano = 0;
        for (id, l) in altri.0 {
            let mio = self.0.entry(id).or_insert(Legato { visti: 0, ..l });
            let mancavano = mio.visti < mio.nomi;
            mio.visti += l.visti;
            if mancavano && mio.visti >= mio.nomi {
                tornano += mio.byte;
            }
        }
        tornano
    }
}

/// Conta lo spazio che torna mentre l'analisi legge.
struct Pesatore<'a> {
    lettore: &'a dyn Lettore,
    pesi: Mutex<Pesi>,
}

impl Lettore for Pesatore<'_> {
    fn nome(&self) -> &'static str {
        self.lettore.nome()
    }

    fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let mut qui = Vec::new();
        let letta = self.lettore.leggi(cartella, &mut |v| {
            if v.tipo == Tipo::File && !v.solo_cloud {
                qui.push(v.clone());
            }
            per_ogni(v);
        });
        let mut pesi = blocca(&self.pesi);
        qui.iter().for_each(|v| pesi.aggiungi(v));
        letta
    }
}
