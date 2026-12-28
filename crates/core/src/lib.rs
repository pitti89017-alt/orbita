//! Motore di Orbita. In questa tappa sa solo guardare: percorre una cartella e ne somma il peso.

#[cfg(not(any(target_os = "macos", windows)))]
mod linux;

pub use orbita_platform::{Disco, Ruolo, Volume};
use orbita_platform::{IdFile, Lettore, Tipo, Voce};
use std::{
    collections::HashSet,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::{
        Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

/// Il modo più veloce di leggere le cartelle su questo sistema.
pub fn lettore_del_sistema() -> &'static dyn Lettore {
    #[cfg(target_os = "macos")]
    return &orbita_platform_macos::LettoreBlocco;
    #[cfg(windows)]
    return &orbita_platform_windows::LettoreBlocco;
    #[cfg(not(any(target_os = "macos", windows)))]
    &orbita_platform::LettoreNormale
}

/// Il disco su cui sta il sistema, con i suoi volumi.
pub fn disco_di_sistema() -> io::Result<Disco> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::disco_di_sistema();
    #[cfg(windows)]
    return orbita_platform_windows::disco_di_sistema();
    #[cfg(not(any(target_os = "macos", windows)))]
    linux::disco_di_sistema()
}

/// Da chiamare una volta all'avvio: chiede al sistema di non scaricare mai file dal cloud per conto nostro.
pub fn prepara() -> io::Result<()> {
    #[cfg(target_os = "macos")]
    orbita_platform_macos::mai_scaricare_dal_cloud()?;
    Ok(())
}

/// Quanti lavoratori usare: oltre otto il disco non va più veloce e il computer si sente.
pub fn lavoratori() -> usize {
    thread::available_parallelism().map_or(4, |n| n.get().min(8))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totali {
    pub file: u64,
    pub cartelle: u64,
    pub logica: u64,
    pub occupata: u64,
    /// Byte di copie che dividono lo spazio con un file già contato: non sono in `occupata`.
    pub condivisa: u64,
    /// File e cartelle che stanno solo nel cloud: contati, mai aperti.
    pub solo_cloud: u64,
}

impl Totali {
    fn somma(&mut self, a: &Totali) {
        self.file += a.file;
        self.cartelle += a.cartelle;
        self.logica += a.logica;
        self.occupata += a.occupata;
        self.condivisa += a.condivisa;
        self.solo_cloud += a.solo_cloud;
    }
}

#[derive(Debug)]
pub struct Esito {
    pub totale: Totali,
    /// Una riga per ogni cartella di primo livello. La prima, senza nome, raccoglie i file sciolti.
    pub parti: Vec<(OsString, Totali)>,
    /// Cartelle non lette, del tutto o in parte.
    pub illeggibili: u64,
    /// Tra le illeggibili, quelle che macOS protegge: si aprono solo con il permesso «Accesso completo al disco».
    pub riservate: u64,
    pub annullata: bool,
    pub durata: Duration,
}

/// Contatori veri, aggiornati mentre la scansione lavora.
#[derive(Default)]
pub struct Progresso {
    pub file: AtomicU64,
    pub cartelle: AtomicU64,
    pub occupata: AtomicU64,
    pub illeggibili: AtomicU64,
    pub riservate: AtomicU64,
}

#[derive(Default)]
pub struct Controllo {
    annullata: AtomicBool,
    in_pausa: Mutex<bool>,
    ripresa: Condvar,
}

impl Controllo {
    pub fn pausa(&self, si: bool) {
        *blocca(&self.in_pausa) = si;
        self.ripresa.notify_all();
    }

    pub fn annulla(&self) {
        self.annullata.store(true, Relaxed);
        self.pausa(false);
    }

    /// Aspetta se in pausa. Falso se bisogna smettere.
    fn si_continua(&self) -> bool {
        let mut fermo = blocca(&self.in_pausa);
        while *fermo && !self.annullata.load(Relaxed) {
            fermo = self.ripresa.wait(fermo).unwrap_or_else(PoisonError::into_inner);
        }
        !self.annullata.load(Relaxed)
    }
}

/// Un lucchetto resta valido anche se un altro thread si è interrotto mentre lo teneva: contiene solo contatori.
fn blocca<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Lavoro {
    cartella: PathBuf,
    parte: usize,
}

#[derive(Default)]
struct Coda {
    lavori: Vec<Lavoro>,
    /// Cartelle prese da un thread e non ancora finite: potrebbero aggiungere altro lavoro.
    in_corso: usize,
}

struct Comune<'a> {
    lettore: &'a dyn Lettore,
    controllo: &'a Controllo,
    progresso: &'a Progresso,
    coda: Mutex<Coda>,
    novita: Condvar,
    gia_visti: Mutex<HashSet<IdFile>>,
    /// Volume e codice delle copie già contate.
    cloni: Mutex<HashSet<(u64, u64)>>,
}

/// Percorre `radice` con `thread` lavoratori. Non segue collegamenti e non apre ciò che sta solo nel cloud.
pub fn analizza(radice: &Path, lettore: &dyn Lettore, thread: usize, controllo: &Controllo, progresso: &Progresso) -> io::Result<Esito> {
    let inizio = Instant::now();
    let c = Comune { lettore, controllo, progresso, coda: Mutex::default(), novita: Condvar::new(), gia_visti: Mutex::default(), cloni: Mutex::default() };

    let mut parti = vec![(OsString::new(), Totali::default())];
    let mut primi = Vec::new();
    let mut sciolti = Totali::default();
    let mut vuota = true;
    let letta = lettore.leggi(radice, &mut |v| {
        vuota = false;
        if v.tipo == Tipo::Cartella {
            let mut t = Totali::default();
            if c.conta(&v, &mut t) {
                primi.push(Lavoro { cartella: radice.join(&v.nome), parte: parti.len() });
            }
            parti.push((v.nome, t));
        } else {
            c.conta(&v, &mut sciolti);
        }
    });
    match letta {
        Err(e) if vuota => return Err(e),
        letta => c.segna(letta),
    }
    parti[0].1 = sciolti;
    c.avanza(&parti.iter().fold(Totali::default(), |mut s, p| { s.somma(&p.1); s }));
    blocca(&c.coda).lavori = primi;

    let quante = parti.len();
    let risultati: Vec<Vec<Totali>> = thread::scope(|s| {
        let lavoratori: Vec<_> = (0..thread.max(1)).map(|_| s.spawn(|| c.lavora(quante))).collect();
        lavoratori.into_iter().map(|l| l.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });

    let mut totale = Totali::default();
    for (i, parte) in parti.iter_mut().enumerate() {
        risultati.iter().for_each(|r| parte.1.somma(&r[i]));
        totale.somma(&parte.1);
    }
    Ok(Esito {
        totale,
        parti,
        illeggibili: progresso.illeggibili.load(Relaxed),
        riservate: progresso.riservate.load(Relaxed),
        annullata: controllo.annullata.load(Relaxed),
        durata: inizio.elapsed(),
    })
}

/// macOS risponde EPERM (1) quando protegge i dati, EACCES (13) quando mancano i permessi normali.
/// Non c'è una domanda ufficiale per sapere se l'app ha l'accesso completo: Apple dice di guardare se le letture riescono.
fn riservata(e: &io::Error) -> bool {
    const EPERM: i32 = 1;
    cfg!(unix) && e.raw_os_error() == Some(EPERM)
}

impl Comune<'_> {
    fn lavora(&self, parti: usize) -> Vec<Totali> {
        let mut miei = vec![Totali::default(); parti];
        let mut nuovi = Vec::new();
        while let Some(l) = self.prendi() {
            let mut qui = Totali::default();
            let letta = self.lettore.leggi(&l.cartella, &mut |v| {
                if self.conta(&v, &mut qui) {
                    nuovi.push(Lavoro { cartella: l.cartella.join(&v.nome), parte: l.parte });
                }
            });
            self.segna(letta);
            self.avanza(&qui);
            miei[l.parte].somma(&qui);
            self.finita(&mut nuovi);
        }
        miei
    }

    /// Una cartella non letta, o letta solo in parte, si conta tra le illeggibili.
    fn segna(&self, letta: io::Result<()>) {
        if let Err(e) = letta {
            self.progresso.illeggibili.fetch_add(1, Relaxed);
            if riservata(&e) {
                self.progresso.riservate.fetch_add(1, Relaxed);
            }
        }
    }

    /// Aggiunge la voce ai totali. Vero se è una cartella in cui entrare.
    fn conta(&self, v: &Voce, t: &mut Totali) -> bool {
        if v.solo_cloud {
            t.solo_cloud += 1;
        }
        match v.tipo {
            Tipo::Cartella => {
                t.cartelle += 1;
                !v.solo_cloud
            }
            Tipo::File => {
                // Con un nome solo non serve ricordarselo: la memoria resta bassa.
                let gia_contato = v.nomi != 1 && v.id.is_some_and(|id| !blocca(&self.gia_visti).insert(id));
                if !gia_contato {
                    t.file += 1;
                    t.logica += v.logica;
                    let copia = v.clone.is_some_and(|c| !blocca(&self.cloni).insert((v.id.map_or(0, |i| i.volume), c)));
                    *(if copia { &mut t.condivisa } else { &mut t.occupata }) += v.occupata;
                }
                false
            }
            Tipo::Collegamento | Tipo::Altro => false,
        }
    }

    fn avanza(&self, t: &Totali) {
        self.progresso.file.fetch_add(t.file, Relaxed);
        self.progresso.cartelle.fetch_add(t.cartelle, Relaxed);
        self.progresso.occupata.fetch_add(t.occupata, Relaxed);
    }

    fn prendi(&self) -> Option<Lavoro> {
        if !self.controllo.si_continua() {
            return None;
        }
        let mut coda = blocca(&self.coda);
        loop {
            if self.controllo.annullata.load(Relaxed) {
                return None;
            }
            if let Some(l) = coda.lavori.pop() {
                coda.in_corso += 1;
                return Some(l);
            }
            if coda.in_corso == 0 {
                return None;
            }
            coda = self.novita.wait(coda).unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn finita(&self, nuovi: &mut Vec<Lavoro>) {
        let mut coda = blocca(&self.coda);
        coda.in_corso -= 1;
        coda.lavori.append(nuovi);
        // Sveglia tutti se c'è lavoro da dividere, se è finito o se è stato annullato.
        self.novita.notify_all();
    }
}
