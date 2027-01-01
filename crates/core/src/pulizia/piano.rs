//! L'anteprima: cosa succederebbe togliendo quello che è stato scelto. Rilegge il disco adesso, e non tocca niente.

use super::{
    Divieto, Identita, Livello, Motivo, Protetti, Regola, aperte,
    candidati::{GIORNO, NON_SI_SA, ha_la_prova, recenti},
    guarda, lettore_preciso,
    protetti::resta_dov_e,
};
use crate::{Albero, Controllo, Genere, IdNodo, Nodo, Progresso, Vista, analizza, blocca, lavoratori};
use orbita_platform::{Aperta, IdFile, Lettore, Tipo, Voce};
use crate::app::DaTogliere;
use std::{
    collections::{HashMap, HashSet},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::{SystemTime, UNIX_EPOCH},
};

/// Per quanto un'anteprima resta buona, in secondi.
const VALE: i64 = 600;

/// Perché una voce si lascia stare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Salto {
    /// Il nome dell'app da chiudere.
    AppAperta(String),
    /// Disinstallando, l'app non si è potuta togliere: allora non si tocca nemmeno quello che ha lasciato.
    AppRimasta,
    /// Non è più com'era nell'analisi, o non vale più quello che dice la regola.
    Cambiato,
    Sparito,
    Vietato(Divieto),
    /// Dentro c'è un altro disco collegato: andrebbe via anche quello.
    AltroDisco,
    /// Il sistema non dice quali app sono aperte, e questa voce è di un'app.
    InUso,
    /// Una parte non si lascia guardare, o il sistema non la lascia spostare.
    SenzaPermesso,
    /// Un programma lo tiene aperto.
    Occupato,
    /// Nel Cestino non ci sta, o ci starebbe solo buttando via quello che c'è già.
    NonCiSta,
    /// Il sistema non ha voluto, e non ha detto perché in un modo che si capisca.
    NonRiuscito,
    /// Il registro non si lascia scrivere: senza, non si potrebbe rimettere a posto.
    SenzaRegistro,
    /// Il Cestino non si lascia guardare: come sopra.
    SenzaCestino,
    /// Ci si è fermati prima di arrivarci.
    Interrotto,
    /// Un doppione di cui non si trova più, o non è più identica, la copia che doveva restare.
    CopiaCambiata,
    /// Si erano scelte tutte le copie di un file: questa resta.
    UltimaCopia,
}

impl Salto {
    /// Un nome breve, uguale per sempre: sta nel registro, e la finestra ne ricava la frase. Con l'app da chiudere, se è per quello.
    pub fn chiave(&self) -> (&'static str, Option<&str>) {
        let chiave = match self {
            Salto::AppAperta(app) => return ("app-aperta", Some(app)),
            Salto::AppRimasta => "app-rimasta",
            Salto::Cambiato => "cambiato",
            Salto::Sparito => "sparito",
            Salto::Vietato(Divieto::Sincronizzato) => "sincronizzato",
            Salto::Vietato(Divieto::ContieneProtetti) => "contiene-protetti",
            Salto::Vietato(_) => "vietato",
            Salto::AltroDisco => "altro-disco",
            Salto::InUso => "in-uso",
            Salto::SenzaPermesso => "senza-permesso",
            Salto::Occupato => "occupato",
            Salto::NonCiSta => "non-ci-sta",
            Salto::NonRiuscito => "non-riuscito",
            Salto::SenzaRegistro => "senza-registro",
            Salto::SenzaCestino => "senza-cestino",
            Salto::Interrotto => "interrotto",
            Salto::CopiaCambiata => "copia-cambiata",
            Salto::UltimaCopia => "ultima-copia",
        };
        (chiave, None)
    }
}

#[derive(Debug, Clone)]
pub struct VocePiano {
    pub nodo: IdNodo,
    /// Dov'è, per il sistema.
    pub via: PathBuf,
    /// `None` se l'ha scelta l'utente.
    pub regola: Option<&'static Regola>,
    /// `None` se si salta.
    pub identita: Option<Identita>,
    /// Quanto pesa adesso, o quanto pesava nell'analisi se si salta.
    pub peso: u64,
    /// Lo spazio che torna di sicuro.
    pub libera: u64,
    /// Lo spazio che resta occupato: lo usano anche copie, istantanee o altri nomi dello stesso file.
    pub trattenuti: u64,
    pub salto: Option<Salto>,
    /// Togliendo un doppione: la copia identica che resta. Senza di lei non si sposta.
    pub resta: Option<Arc<CopiaCheResta>>,
}

#[derive(Debug, Clone)]
pub struct CopiaCheResta {
    pub via: PathBuf,
    pub identita: Identita,
    /// Sta in una cartella uguale su più computer, e non ce n'è un'altra solo su questo.
    pub sincronizzata: bool,
}

#[derive(Debug, Clone)]
pub struct Piano {
    /// Zero finché non lo tiene [`Piani`].
    pub numero: u64,
    /// In secondi dal 1970.
    pub quando: i64,
    pub voci: Vec<VocePiano>,
    /// C'è se si sta disinstallando: la prima voce è l'app, e le altre dipendono da lei.
    pub app: Option<Arc<DaTogliere>>,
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
        let Some((n, via)) = a.nodo(*nodo).zip(a.via(*nodo)) else { return Err(NientePiano::NumeroInventato) };
        let via = vista.analisi().disco.da_fuori(&via);
        let regola = di_chi.get(nodo).map(|r| &vista.regole()[*r]);
        let esito = controlla(&via, regola, None, &|i| come_nell_analisi(n, i), protetti, adesso, controllo);
        // Se si è annullato a metà, quello che si è letto non è tutto.
        if !controllo.si_continua() {
            return Err(NientePiano::Annullato);
        }
        let (identita, peso, libera, salto) = match esito {
            Ok((identita, pesi)) => {
                let (peso, libera) = pesi.con(&mut legati);
                (Some(identita), peso, libera, None)
            }
            Err(salto) => (None, n.totali.occupata, 0, Some(salto)),
        };
        voci.push(VocePiano { nodo: *nodo, via, regola, identita, peso, libera, trattenuti: if identita.is_some() { peso - libera } else { 0 }, salto, resta: None });
    }
    Ok(Piano { numero: 0, quando: adesso.quando, voci, app: None })
}

/// Si potrebbe togliere questa voce? Il motivo, se no. È la parte veloce dell'anteprima: non legge cosa contiene, e non promette niente.
pub fn si_puo_togliere(vista: &Vista, nodo: IdNodo, protetti: &Protetti) -> Result<Option<Salto>, NientePiano> {
    let a = &vista.analisi().albero;
    let (n, via) = a.nodo(nodo).filter(|n| n.genere != Genere::AltriFile).zip(a.via(nodo)).ok_or(NientePiano::NumeroInventato)?;
    let regola = vista.candidati().iter().find(|c| c.nodo == nodo).map(|c| &vista.regole()[c.regola]);
    Ok(permesso(&vista.analisi().disco.da_fuori(&via), regola, None, &|i| come_nell_analisi(n, i), protetti).err())
}

/// Di una cartella basta che sia ancora una cartella: cosa contiene si guarda a parte.
fn come_nell_analisi(n: &Nodo, i: &Identita) -> bool {
    match (n.genere, i.tipo) {
        (Genere::Cartella, Tipo::Cartella) => true,
        (Genere::File, Tipo::File) => i.logica == n.totali.logica && i.modificata == n.modificata,
        _ => false,
    }
}

impl VocePiano {
    /// È ancora quella dell'anteprima? Una cache che si ricrea da sola cambia di continuo, come le cartelle di un'app:
    /// basta che sia la stessa cartella.
    pub(super) fn e_lei(&self, i: &Identita, di_un_app: bool) -> bool {
        let Some(prima) = self.identita else { return false };
        let verde = i.tipo == Tipo::Cartella && (di_un_app || self.regola.is_some_and(|r| r.livello == Livello::Verde));
        if verde { (i.id, i.tipo) == (prima.id, prima.tipo) } else { *i == prima }
    }
}

/// Si può spostare adesso? Guarda tutto da capo: chi è, cosa contiene, chi lo sta usando. `uguale` dice se è ancora quello di prima.
pub(crate) fn controlla(via: &Path, regola: Option<&Regola>, app: Option<&DaTogliere>, uguale: &dyn Fn(&Identita) -> bool, protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<(Identita, Pesi), Salto> {
    let identita = permesso(via, regola, app, uguale, protetti)?;
    if let Some(d) = app {
        d.chiusa(adesso.aperte.as_deref())?;
    }
    if let Some(r) = regola {
        chiusa(r, &via.file_name().unwrap_or_default().to_string_lossy(), adesso.aperte.as_deref())?;
        if !ha_la_prova(via, r) {
            return Err(Salto::Cambiato);
        }
    }

    // Dentro un'app non ci sono cose di chi la usa: le cartelle da lasciare stare si cercano in tutto il resto scelto a mano.
    let a_mano = regola.is_none() && app.is_none_or(|d| d.intera() != Some(via));
    let pesi = Pesatore { lettore: adesso.lettore, a_mano, pesi: Mutex::default(), altri_dischi: AtomicBool::new(false), divieto: Mutex::default() };
    let mut ultima = identita.modificata;
    let mut peso = 0;
    if identita.tipo == Tipo::Cartella {
        let dentro = leggi(via, &pesi, controllo)?;
        if pesi.altri_dischi.load(Relaxed) {
            return Err(Salto::AltroDisco);
        }
        if let Some(divieto) = *blocca(&pesi.divieto) {
            return Err(Salto::Vietato(divieto));
        }
        let tutto = dentro.nodo(dentro.radice()).map(|n| n.totali).unwrap_or_default();
        if tutto.solo_cloud > 0 {
            return Err(Salto::Vietato(Divieto::Sincronizzato));
        }
        peso = tutto.occupata;
        ultima = ultima.max(recente(&dentro)?);
    } else {
        let v = guarda(via).ok().flatten().ok_or(Salto::Sparito)?.voce;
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

/// La parte veloce: è fuori dai posti protetti, ed è ancora lui.
pub(crate) fn permesso(via: &Path, regola: Option<&Regola>, app: Option<&DaTogliere>, uguale: &dyn Fn(&Identita) -> bool, protetti: &Protetti) -> Result<Identita, Salto> {
    let detto = match app {
        Some(d) => protetti.permette_app(via, d),
        None => protetti.permette(via, if regola.is_some() { Motivo::Regola } else { Motivo::Scelta }),
    };
    let identita = detto.map_err(|d| match d {
        Divieto::NonSiLegge(io::ErrorKind::NotFound) => Salto::Sparito,
        Divieto::NonSiLegge(_) => Salto::SenzaPermesso,
        d => Salto::Vietato(d),
    })?;
    if uguale(&identita) { Ok(identita) } else { Err(Salto::Cambiato) }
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
pub(crate) struct Pesi {
    peso: u64,
    libera: u64,
    legati: Legati,
}

impl Pesi {
    /// Quanto pesa e quanto spazio torna, insieme a quello che è già stato contato.
    pub(crate) fn con(self, contati: &mut Legati) -> (u64, u64) {
        let libera = self.libera + contati.unisci(self.legati);
        (self.peso.max(libera), libera)
    }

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
pub(crate) struct Legati(HashMap<IdFile, Legato>);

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

/// Conta lo spazio che torna mentre l'analisi legge, e si accorge di quello che lì dentro non deve muoversi.
struct Pesatore<'a> {
    lettore: &'a dyn Lettore,
    /// Nessuna regola dice cosa c'è dentro: si guarda ogni nome.
    a_mano: bool,
    pesi: Mutex<Pesi>,
    altri_dischi: AtomicBool,
    divieto: Mutex<Option<Divieto>>,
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
            if v.tipo == Tipo::Montata {
                self.altri_dischi.store(true, Relaxed);
            }
            let divieto = if v.sincronizzata { Some(Divieto::Sincronizzato) } else { self.a_mano.then(|| resta_dov_e(&v)).flatten() };
            if let Some(d) = divieto {
                // Se ce n'è più di uno si dice sempre lo stesso, anche se le cartelle si leggono in un altro ordine.
                let mut detto = blocca(&self.divieto);
                if *detto != Some(Divieto::Sincronizzato) {
                    *detto = Some(d);
                }
            }
            per_ogni(v);
        });
        let mut pesi = blocca(&self.pesi);
        qui.iter().for_each(|v| pesi.aggiungi(v));
        letta
    }
}
