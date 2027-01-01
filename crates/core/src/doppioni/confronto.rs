//! Quando due file sono uguali: stesso peso, poi la stessa impronta di inizio e fine, poi la stessa impronta di tutto
//! il file. Le impronte restano in memoria. Qui si legge e basta.

use super::Candidato;
use crate::{
    Controllo, FILE_DA_SOLO,
    pulizia::{CopiaCheResta, Identita, guarda},
};
use orbita_platform::{Guardata, IdFile, Tipo};
use sha2::{Digest, Sha256};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashSet},
    fs,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

/// Quanto si legge in cima e in fondo per scartare subito i file diversi.
const ESTREMI: usize = 64 << 10;
/// Quanto si legge alla volta: tra un pezzo e l'altro ci si può fermare.
const PEZZO: usize = 1 << 20;

#[derive(Debug, Clone)]
pub struct Copia {
    pub via: PathBuf,
    pub identita: Identita,
    pub sincronizzato: bool,
    /// Sul Mac, due copie con lo stesso numero occupano lo spazio una volta sola.
    pub clone: Option<u64>,
}

/// File identici, almeno due.
#[derive(Debug, Clone)]
pub struct Gruppo {
    pub peso: u64,
    /// Dalla più vecchia.
    pub copie: Vec<Copia>,
}

#[derive(Debug, Default)]
pub struct Avanzamento {
    pub da_leggere: AtomicU64,
    pub letti: AtomicU64,
    /// I file che non si sono lasciati leggere.
    pub non_letti: AtomicU64,
}

/// Come si guarda e si apre un file. I test mettono il loro.
pub trait Fonte {
    fn guarda(&self, via: &Path) -> io::Result<Option<Guardata>>;
    fn apri(&self, via: &Path) -> io::Result<fs::File>;
}

pub struct DelSistema;

impl Fonte for DelSistema {
    fn guarda(&self, via: &Path) -> io::Result<Option<Guardata>> {
        guarda(via)
    }

    fn apri(&self, via: &Path) -> io::Result<fs::File> {
        fs::File::open(via)
    }
}

pub fn confronta(candidati: Vec<Candidato>, controllo: &Controllo, avanza: &Avanzamento) -> Vec<Gruppo> {
    confronta_con(candidati, &DelSistema, controllo, avanza)
}

/// Dal gruppo che libera di più. Se si annulla restano solo i gruppi controllati fino in fondo.
pub fn confronta_con(candidati: Vec<Candidato>, fonte: &dyn Fonte, controllo: &Controllo, avanza: &Avanzamento) -> Vec<Gruppo> {
    // Prima i pesi, guardando il disco adesso: l'analisi può essere di ore fa.
    let (mut pesi, mut visti): (BTreeMap<u64, Vec<Copia>>, _) = (BTreeMap::new(), HashSet::new());
    for c in candidati {
        if !controllo.si_continua() {
            return Vec::new();
        }
        let Some(identita) = com_e(fonte, &c.via) else { continue };
        // Due nomi dello stesso file, o la stessa cartella vista da due strade, sono un file solo.
        if visti.insert(identita.0.id) {
            pesi.entry(identita.0.logica).or_default().push(Copia { via: c.via, identita: identita.0, sincronizzato: c.sincronizzato, clone: identita.1 });
        }
    }
    pesi.retain(|_, v| v.len() > 1);
    avanza.da_leggere.store(pesi.iter().map(|(p, v)| p * v.len() as u64).sum(), Relaxed);

    let (mut trovati, mut fatti, mut pezzo) = (Vec::new(), 0, vec![0; PEZZO]);
    for (peso, copie) in pesi.into_iter().rev() {
        let tutte = peso * copie.len() as u64;
        let mut uguali = Vec::new();
        // Chi non si lascia leggere si conta: fermarsi a metà non conta.
        let contato = |i: Option<[u8; 32]>| {
            if i.is_none() && !controllo.annullato() {
                avanza.non_letti.fetch_add(1, Relaxed);
            }
            i
        };
        for vicine in per_impronta(copie, |c| contato(impronta(fonte, c, false, controllo, &mut pezzo, &|_| ()))) {
            uguali.extend(per_impronta(vicine, |c| {
                contato(impronta(fonte, c, true, controllo, &mut pezzo, &|n| {
                    avanza.letti.fetch_add(n, Relaxed);
                }))
            }));
        }
        if controllo.annullato() {
            break;
        }
        for mut copie in uguali {
            // La prima è quella da tenere: la più vecchia, e a pari data quella che non sembra una copia.
            copie.sort_by_cached_key(|c| (c.identita.modificata, sembra_una_copia(&c.via), fs::metadata(&c.via).and_then(|m| m.created()).ok(), c.via.clone()));
            trovati.push(Gruppo { peso, copie });
        }
        // Anche quello scartato senza leggerlo tutto è fatto.
        fatti += tutte;
        avanza.letti.store(fatti, Relaxed);
    }
    trovati.sort_by(|a: &Gruppo, b| {
        let chiave = |g: &Gruppo| (Reverse(g.peso * (g.copie.len() as u64 - 1)), g.copie[0].via.clone());
        chiave(a).cmp(&chiave(b))
    });
    trovati
}

/// Il file com'è adesso, e il suo numero di copia condivisa. `None` se non è da confrontare: sparito, un collegamento,
/// solo nel cloud (leggerlo lo scaricherebbe) o diventato piccolo.
fn com_e(fonte: &dyn Fonte, via: &Path) -> Option<(Identita, Option<u64>)> {
    let v = fonte.guarda(via).ok()??.voce;
    let si = v.tipo == Tipo::File && !v.solo_cloud && v.logica >= FILE_DA_SOLO;
    si.then_some((Identita { id: v.id?, tipo: v.tipo, logica: v.logica, modificata: v.modificata }, v.clone))
}

/// Il nome che i programmi danno a una copia: «film copia», «tesi (1)», «conto - Copia», «Copia di relazione».
fn sembra_una_copia(via: &Path) -> bool {
    let nome = via.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let numero = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    // Il numero in fondo, se c'è: tra parentesi, oppure dopo uno spazio.
    let (senza, tra_parentesi) = match nome.strip_suffix(')').and_then(|n| n.rsplit_once('(')) {
        Some((prima, n)) if numero(n) => (prima.trim_end(), true),
        _ => (nome.rsplit_once(' ').filter(|(_, n)| numero(n)).map_or(nome.as_str(), |(prima, _)| prima), false),
    };
    tra_parentesi || senza.ends_with(" copia") || senza.ends_with(" copy") || nome.starts_with("copia di ") || nome.starts_with("copy of ")
}

/// Solo i gruppi di almeno due con la stessa impronta. Chi non si lascia leggere esce.
fn per_impronta(copie: Vec<Copia>, mut impronta: impl FnMut(&Copia) -> Option<[u8; 32]>) -> Vec<Vec<Copia>> {
    if copie.len() < 2 {
        return Vec::new();
    }
    let mut gruppi: BTreeMap<[u8; 32], Vec<Copia>> = BTreeMap::new();
    for c in copie {
        if let Some(i) = impronta(&c) {
            gruppi.entry(i).or_default().push(c);
        }
    }
    gruppi.into_values().filter(|g| g.len() > 1).collect()
}

fn impronta(fonte: &dyn Fonte, c: &Copia, tutto: bool, controllo: &Controllo, pezzo: &mut [u8], letti: &dyn Fn(u64)) -> Option<[u8; 32]> {
    if !controllo.si_continua() {
        return None;
    }
    let mut file = fonte.apri(&c.via).ok()?;
    let mut h = Sha256::new();
    if tutto {
        loop {
            if !controllo.si_continua() {
                return None;
            }
            let n = file.read(pezzo).ok()?;
            if n == 0 {
                break;
            }
            h.update(&pezzo[..n]);
            letti(n as u64);
        }
    } else {
        for da in [0, c.identita.logica - ESTREMI as u64] {
            file.seek(SeekFrom::Start(da)).ok()?;
            file.read_exact(&mut pezzo[..ESTREMI]).ok()?;
            h.update(&pezzo[..ESTREMI]);
        }
    }
    // Se intanto è cambiato, o al suo posto ce n'è un altro, quello che si è letto non dice niente.
    (com_e(fonte, &c.via)?.0 == c.identita).then(|| h.finalize().into())
}

/// È ancora quella che si è confrontata?
pub(crate) fn al_suo_posto(via: &Path, prima: Identita) -> bool {
    com_e(&DelSistema, via).is_some_and(|(adesso, _)| adesso == prima)
}

/// Un attimo prima di spostare `tolta`: la copia che resta è un altro file, è ancora lei, e riletti tutti e due sono
/// identici byte per byte.
pub(crate) fn resta_uguale(via: &Path, tolta: IdFile, resta: &CopiaCheResta, controllo: &Controllo) -> bool {
    resta.identita.id != tolta && al_suo_posto(&resta.via, resta.identita) && identici(via, &resta.via, controllo)
}

fn identici(a: &Path, b: &Path, controllo: &Controllo) -> bool {
    let (Ok(a), Ok(b)) = (DelSistema.apri(a), DelSistema.apri(b)) else { return false };
    let (mut x, mut y) = (Vec::with_capacity(PEZZO), Vec::with_capacity(PEZZO));
    loop {
        if !controllo.si_continua() {
            return false;
        }
        x.clear();
        y.clear();
        if (&a).take(PEZZO as u64).read_to_end(&mut x).is_err() || (&b).take(PEZZO as u64).read_to_end(&mut y).is_err() || x != y {
            return false;
        }
        if x.is_empty() {
            return true;
        }
    }
}

/// Le copie che, guardate adesso, sono ancora al loro posto insieme ad almeno un'altra del loro gruppo.
pub fn ancora_copie(gruppi: &[Gruppo]) -> HashSet<PathBuf> {
    gruppi
        .iter()
        .flat_map(|g| {
            let ci_sono: Vec<_> = g.copie.iter().filter(|c| al_suo_posto(&c.via, c.identita)).map(|c| c.via.clone()).collect();
            if ci_sono.len() > 1 { ci_sono } else { Vec::new() }
        })
        .collect()
}
