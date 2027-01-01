//! Motore di Orbita: percorre il disco, ne somma il peso, e sposta nel Cestino solo quello che l'utente ha scelto.

mod albero;
pub mod app;
mod archivio;
pub mod avvio;
mod conto;
pub mod doppioni;
pub mod download;
mod indice;
pub mod pulizia;
mod storia;
pub mod strumenti;
mod vista;
#[cfg(not(any(target_os = "macos", windows)))]
mod linux;

pub use albero::{Albero, FILE_DA_SOLO, Genere, IdNodo, Lettura, Nodo};
pub use conto::{Conto, Dettagli, Riga, conto};
pub use archivio::Guasto;
pub use indice::{Analisi, CARTELLA_DA_RICORDARE, Cartella, Indice, Punto};
pub use storia::{Cambio, SOGLIA, cambiamenti};
#[cfg(not(any(target_os = "macos", windows)))]
pub use linux::CestinoDiSistema;
pub use orbita_platform::{Disco, Filo, Ruolo, Uso, Volume};
pub use vista::{ContoVista, Gruppo, LetteMale, Luoghi, Passo, Ramo, Vista, VoceVista};
use orbita_platform::{Cestino, IdFile, Lettore, Tipo, Voce};
use std::{
    collections::HashSet,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::{
        Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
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

/// Il Cestino dell'utente.
pub fn cestino_del_sistema() -> &'static dyn Cestino {
    #[cfg(target_os = "macos")]
    return &orbita_platform_macos::CestinoDiSistema;
    #[cfg(windows)]
    return &orbita_platform_windows::CestinoDiSistema;
    #[cfg(not(any(target_os = "macos", windows)))]
    &linux::CestinoDiSistema
}

/// Lo mostra all'utente, nel Finder o in Esplora file.
pub fn apri_cestino() -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::apri_cestino();
    #[cfg(windows)]
    return orbita_platform_windows::apri_cestino();
    #[cfg(not(any(target_os = "macos", windows)))]
    Err(io::ErrorKind::Unsupported.into())
}

/// Una versione nuova può prendere il posto di questo programma senza chiedere la password di amministratore?
pub fn si_puo_sostituire(programma: &Path) -> bool {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::si_puo_sostituire(programma);
    // Su Windows l'installatore la mette nella cartella dell'utente.
    #[cfg(not(target_os = "macos"))]
    programma.is_absolute()
}

/// Il computer si sta spegnendo, o l'utente sta uscendo. Dove non si sa, risponde di no.
pub fn computer_in_spegnimento() -> bool {
    #[cfg(windows)]
    return orbita_platform_windows::computer_in_spegnimento();
    #[cfg(not(windows))]
    false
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

/// Istantanee e spazio che il sistema può liberare da solo. Può metterci qualche secondo.
pub fn dettagli_del_disco(disco: &Disco) -> Dettagli {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::dettagli(disco);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = disco;
        Dettagli::default()
    }
}

/// La memoria di un programma dello stesso utente. Solo dove il sistema ha una misura migliore di quella comune.
pub fn uso(pid: u32) -> Option<Uso> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::uso(pid);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pid;
        None
    }
}

/// I thread di questo programma, dove il sistema li racconta.
pub fn fili() -> Vec<Filo> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::fili();
    #[cfg(not(target_os = "macos"))]
    Vec::new()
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
    /// Se l'analisi è stata annullata è incompleto: non va mostrato come se fosse il disco.
    pub albero: Albero,
    /// Cartelle non lette, del tutto o in parte.
    pub illeggibili: u64,
    /// Tra le illeggibili, quelle che macOS protegge: quasi tutte si aprono con il permesso «Accesso completo al disco», alcune mai.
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
    /// Le cartelle da riconoscere per dividere il peso tra i gruppi già durante l'analisi.
    luoghi: Vec<(OsString, Gruppo)>,
    pesi: [AtomicU64; Gruppo::TUTTI.len()],
    /// La cartella in lettura, scritta solo quando qualcuno la chiede: vedi [`Progresso::dove`].
    dove: Mutex<PathBuf>,
    dove_richiesto: AtomicBool,
}

impl Progresso {
    pub fn nuovo(luoghi: &Luoghi) -> Progresso {
        // Rifatto pezzo per pezzo: così spariscono barre in fondo o doppie, e il confronto lettera per lettera vale.
        let luoghi = luoghi.elenco().map(|(p, g)| (p.components().collect::<PathBuf>().into(), g)).collect();
        Progresso { luoghi, ..Default::default() }
    }

    /// Quanto pesa finora ogni gruppo di file.
    pub fn gruppi(&self) -> Vec<(Gruppo, u64)> {
        Gruppo::TUTTI.iter().zip(&self.pesi).filter(|(g, _)| **g != Gruppo::NonSpiegato).map(|(g, p)| (*g, p.load(Relaxed))).collect()
    }

    /// L'ultima cartella vista, e chiede ai lavoratori di aggiornarla per la prossima volta.
    pub fn dove(&self) -> PathBuf {
        self.dove_richiesto.store(true, Relaxed);
        blocca(&self.dove).clone()
    }

    fn gruppo(&self, cartella: &Path, di: Gruppo) -> Gruppo {
        self.luoghi.iter().find(|(l, _)| l.eq_ignore_ascii_case(cartella)).map_or(di, |l| l.1)
    }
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

    /// Qualcuno ha chiesto di smettere?
    pub fn annullato(&self) -> bool {
        self.annullata.load(Relaxed)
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
    id: IdNodo,
    gruppo: Gruppo,
}

/// Quello che un lavoratore trova. Si mette insieme alla fine, senza lucchetti nel mezzo.
#[derive(Default)]
struct Raccolta {
    nodi: Vec<(IdNodo, Nodo)>,
    /// Le cartelle che non si sono lette per intero.
    lette_male: Vec<(IdNodo, Lettura)>,
    /// Per cartella, i byte dei nomi di file già contati altrove.
    doppi: Vec<(IdNodo, u64)>,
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
    /// Il prossimo numero libero. Una cartella lo riceve prima delle voci che contiene.
    prossimo: AtomicU32,
}

/// Percorre `radice` con `thread` lavoratori. Non segue collegamenti e non apre ciò che sta solo nel cloud.
pub fn analizza(radice: &Path, lettore: &dyn Lettore, thread: usize, controllo: &Controllo, progresso: &Progresso) -> io::Result<Esito> {
    let inizio = Instant::now();
    let c = Comune {
        lettore,
        controllo,
        progresso,
        coda: Mutex::default(),
        novita: Condvar::new(),
        gia_visti: Mutex::default(),
        cloni: Mutex::default(),
        prossimo: AtomicU32::new(1),
    };

    let mut prima = Raccolta::default();
    let nodo_radice = Nodo::nuovo(radice.as_os_str().into(), None, Genere::Cartella, Lettura::Completa, Totali::default(), 0);
    prima.nodi.push((IdNodo(0), nodo_radice));
    let mut primi = Vec::new();
    if let Err(e) = c.leggi(&Lavoro { cartella: radice.into(), id: IdNodo(0), gruppo: Gruppo::Altro }, &mut prima, &mut primi)
        && prima.nodi.len() == 1
    {
        return Err(e);
    }
    blocca(&c.coda).lavori = primi;

    let mut raccolte: Vec<Raccolta> = thread::scope(|s| {
        let lavoratori: Vec<_> = (0..thread.max(1)).map(|_| s.spawn(|| c.lavora())).collect();
        lavoratori.into_iter().map(|l| l.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    raccolte.push(prima);

    let lette_male: Vec<_> = raccolte.iter_mut().flat_map(|r| r.lette_male.drain(..)).collect();
    let doppi: Vec<_> = raccolte.iter_mut().flat_map(|r| r.doppi.drain(..)).collect();
    let mut nodi: Vec<_> = raccolte.into_iter().flat_map(|r| r.nodi).collect();
    nodi.sort_unstable_by_key(|n| n.0.0);
    for (id, lettura) in lette_male {
        nodi[id.0 as usize].1.lettura = lettura;
    }
    for (id, byte) in doppi {
        nodi[id.0 as usize].1.totali.condivisa += byte;
    }
    let albero = Albero::costruisci(nodi.into_iter().map(|n| n.1).collect());
    Ok(Esito {
        totale: albero.nodo(albero.radice()).map_or(Totali::default(), |n| n.totali),
        albero,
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
    fn lavora(&self) -> Raccolta {
        let mut mia = Raccolta::default();
        let mut nuovi = Vec::new();
        while let Some(l) = self.prendi() {
            // L'errore è già tra le cartelle lette male: qui il lavoro continua.
            let _ = self.leggi(&l, &mut mia, &mut nuovi);
            self.finita(&mut nuovi);
        }
        mia
    }

    /// Legge una cartella: aggiunge le sue voci alla raccolta e quelle in cui entrare a `nuovi`.
    fn leggi(&self, l: &Lavoro, mia: &mut Raccolta, nuovi: &mut Vec<Lavoro>) -> io::Result<()> {
        if self.progresso.dove_richiesto.swap(false, Relaxed) {
            blocca(&self.progresso.dove).clone_from(&l.cartella);
        }
        let mut qui = Totali::default();
        let mut piccoli = Totali::default();
        let mut piccoli_modificati = 0;
        let mut doppi = 0;
        let mut vuota = true;
        let aggiungi = |nodi: &mut Vec<_>, nome, genere, lettura, totali, modificata| {
            let id = IdNodo(self.prossimo.fetch_add(1, Relaxed));
            nodi.push((id, Nodo::nuovo(nome, Some(l.id), genere, lettura, totali, modificata)));
            id
        };
        let letta = self.lettore.leggi(&l.cartella, &mut |v| {
            vuota = false;
            let mut t = Totali::default();
            let entra = self.conta(&v, &mut t, &mut doppi);
            qui.somma(&t);
            let lettura = if v.solo_cloud { Lettura::SoloCloud } else { Lettura::Completa };
            if v.tipo == Tipo::Cartella {
                let nome = v.nome.as_os_str().into();
                let id = aggiungi(&mut mia.nodi, nome, Genere::Cartella, lettura, t, v.modificata);
                if entra {
                    let cartella = l.cartella.join(v.nome);
                    nuovi.push(Lavoro { gruppo: self.progresso.gruppo(&cartella, l.gruppo), cartella, id });
                }
            } else if t.logica.max(t.occupata + t.condivisa) >= FILE_DA_SOLO {
                aggiungi(&mut mia.nodi, v.nome.into(), Genere::File, lettura, t, v.modificata);
            } else {
                piccoli.somma(&t);
                piccoli_modificati = v.modificata.max(piccoli_modificati);
            }
        });
        if piccoli != Totali::default() {
            aggiungi(&mut mia.nodi, OsString::new().into(), Genere::AltriFile, Lettura::Completa, piccoli, piccoli_modificati);
        }
        if doppi > 0 {
            mia.doppi.push((l.id, doppi));
        }
        if let Err(e) = &letta {
            self.progresso.illeggibili.fetch_add(1, Relaxed);
            let protetta = riservata(e);
            if protetta {
                self.progresso.riservate.fetch_add(1, Relaxed);
            }
            let come = match (protetta, vuota) {
                (_, false) => Lettura::InParte,
                (true, true) => Lettura::Protetta,
                (false, true) => Lettura::Chiusa,
            };
            mia.lette_male.push((l.id, come));
        }
        self.avanza(&qui, l.gruppo);
        letta
    }

    /// Aggiunge la voce ai totali. Vero se è una cartella in cui entrare.
    fn conta(&self, v: &Voce, t: &mut Totali, doppi: &mut u64) -> bool {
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
                if gia_contato {
                    // Un altro nome di un file già contato: non occupa altro spazio, ma sta anche in questa cartella.
                    // Quale nome si legge per primo cambia da un'analisi all'altra: la somma delle due no.
                    *doppi += v.occupata;
                } else {
                    t.file += 1;
                    t.logica += v.logica;
                    let copia = v.clone.is_some_and(|c| !blocca(&self.cloni).insert((v.id.map_or(0, |i| i.volume), c)));
                    *(if copia { &mut t.condivisa } else { &mut t.occupata }) += v.occupata;
                }
                false
            }
            Tipo::Collegamento | Tipo::Montata | Tipo::Altro => false,
        }
    }

    fn avanza(&self, t: &Totali, gruppo: Gruppo) {
        self.progresso.file.fetch_add(t.file, Relaxed);
        self.progresso.cartelle.fetch_add(t.cartelle, Relaxed);
        self.progresso.occupata.fetch_add(t.occupata, Relaxed);
        self.progresso.pesi[gruppo as usize].fetch_add(t.occupata, Relaxed);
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
