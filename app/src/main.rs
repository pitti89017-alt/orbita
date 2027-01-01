//! Orbita. Legge il disco e mostra dove va lo spazio. Sposta nel Cestino solo quello che è stato scelto e confermato, ed elimina per sempre solo quello che ci ha messo lei.
//! Quello che non passa dal Cestino, come le immagini di Docker, lo fa togliere allo strumento di chi l'ha fatto: una cosa per volta, con la sua conferma.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod aggiornamenti;
mod analisi;
mod archivio;
mod avvio;
mod cestino;
mod doppioni;
mod download;
mod consumi;
mod installate;
mod pulizia;
mod strumenti;

use aggiornamenti::{Aggiornatore, Visto};
use analisi::{Analista, AnalisiVista, Avanzamento, Cambiamenti, Situazione, con_avanzamento};
use cestino::{Cestinaio, Fatte, RegistroVisto, Tornate};
use consumi::Consumi;
use doppioni::{ElencoDoppioni, Letti, Trovati};
use download::{ElencoDownload, Scaricati};
use avvio::{Avvio, ElencoAvvio};
use installate::{ElencoApp, Installate, Pesata, Rimasta, Scheda};
use orbita_core::{
    Controllo, Luoghi, Progresso, Ramo, analizza, app::installate, cestino_del_sistema, disco_di_sistema, lavoratori, lettore_del_sistema, prepara,
    pulizia::{Adesso, Posti, Protetti, installata},
    strumenti::{attrezzi, backup_dei_telefoni},
};
use pulizia::{Anteprima, Grandi, Pulizia};
use serde::Serialize;
use strumenti::{Andata, StoriaVista, Strumenti, StrumentiVisti};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindowBuilder, async_runtime::{self, spawn_blocking}, ipc::Channel};

const FINESTRA: &str = "orbita";
/// A finestra chiusa: prima si lascia assestare il sistema, poi si misura.
const ASSESTA: Duration = Duration::from_secs(5);
const MISURA: Duration = Duration::from_secs(10);
/// Appena chiusa la finestra il sistema sta ancora riprendendo la memoria: la prima misura dice com'è, l'ultima vale.
const GIRI: usize = 4;
/// Quanto si aspetta, uscendo, che finisca la voce che si sta spostando. Se non basta, alla riapertura lo chiarisce il registro.
const SALUTO: Duration = Duration::from_secs(10);
/// Lo strumento di un altro, una volta cominciato, non si interrompe: uscendo gli si dà il tempo di finire.
const STRUMENTO_AL_LAVORO: Duration = Duration::from_secs(60);

struct Stato {
    partenza: Instant,
    /// La stessa partenza nell'orologio che conosce anche la pagina: millisecondi dal 1970.
    partenza_ms: f64,
    /// Un passo dell'avvio e quanti millisecondi dopo il lancio è finito.
    passi: Mutex<Vec<(String, u64)>>,
    avvio_ms: Mutex<Option<u64>>,
    /// Quando la pagina ha avuto i numeri del disco e l'ultima analisi.
    disco_ms: Mutex<Option<u64>>,
    riposo: Mutex<Vec<Consumi>>,
    /// Risultati della pagina, tenuti qui mentre la finestra è chiusa. Solo in memoria.
    tenuto: Mutex<Option<String>>,
    scansione: Mutex<Option<Arc<Controllo>>>,
    /// Vero mentre la finestra è chiusa apposta: solo allora l'app non deve uscire.
    a_riposo: AtomicBool,
}

fn apri<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Pronta {
    avvio_ms: Option<u64>,
    passi: Vec<(String, u64)>,
    riposo: Vec<Consumi>,
    tenuto: Option<String>,
}

impl Stato {
    /// Quanti millisecondi sono passati dal lancio, la prima volta che si chiede: le riaperture dopo il riposo non contano.
    ///
    /// `passi`: quelli fatti dalla pagina, con l'ora in millisecondi dal 1970.
    fn arrivo(&self, casella: &Mutex<Option<u64>>, cosa: &str, passi: Vec<(String, f64)>) -> u64 {
        *apri(casella).get_or_insert_with(|| {
            let ora = self.partenza.elapsed().as_millis() as u64;
            let mut tutti = apri(&self.passi);
            let da = if cosa == "pronta" { 0 } else { tutti.len() };
            tutti.extend(passi.into_iter().map(|(nome, quando)| (nome, (quando - self.partenza_ms).max(0.0) as u64)));
            for (nome, ms) in &tutti[da..] {
                eprintln!("{ms:>6} ms  {nome}");
            }
            // I controlli automatici aspettano questa riga per sapere che l'app è partita davvero.
            eprintln!("{cosa} in {ora} ms");
            ora
        })
    }
}

/// Se la pagina si ricarica a metà di una lettura, quella nuova non la segue e non può fermarla.
fn abbandona(scansione: &Mutex<Option<Arc<Controllo>>>) {
    if let Some(c) = &*apri(scansione) {
        c.annulla();
    }
}

/// Si esce: ferma quello che c'è in corso, e aspetta che sia fermo davvero. Falso se non ha fatto in tempo.
fn aspetta(scansione: &Mutex<Option<Arc<Controllo>>>, al_massimo: Duration) -> bool {
    let inizio = Instant::now();
    abbandona(scansione);
    while apri(scansione).is_some() {
        if inizio.elapsed() >= al_massimo {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    true
}

/// La prima pagina non trova letture di altre: se ce n'è una, l'ha appena chiesta chi la guarda.
fn pagina_nuova(avvio_ms: &Mutex<Option<u64>>, scansione: &Mutex<Option<Arc<Controllo>>>) {
    if apri(avvio_ms).is_some() {
        abbandona(scansione);
    }
}

/// La pagina è sullo schermo.
#[tauri::command]
fn pronta(s: State<'_, Stato>, passi: Vec<(String, f64)>) -> Pronta {
    pagina_nuova(&s.avvio_ms, &s.scansione);
    let avvio_ms = s.arrivo(&s.avvio_ms, "pronta", passi);
    Pronta {
        avvio_ms: Some(avvio_ms),
        passi: apri(&s.passi).clone(),
        riposo: std::mem::take(&mut *apri(&s.riposo)),
        tenuto: apri(&s.tenuto).take(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Computer {
    sistema: String,
    processore: String,
    nuclei: usize,
    memoria: u64,
    versione: String,
    ottimizzata: bool,
}

#[tauri::command]
async fn computer(app: AppHandle) -> Result<Computer, String> {
    let versione = app.package_info().version.to_string();
    in_disparte(move || {
        let cosa = RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing()).with_memory(MemoryRefreshKind::nothing().with_ram());
        let s = System::new_with_specifics(cosa).map_err(|e| e.to_string())?;
        Ok(Computer {
            sistema: System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.into()),
            processore: s.cpus().first().map_or_else(|| std::env::consts::ARCH.into(), |c| c.brand().trim().to_string()),
            nuclei: s.cpus().len(),
            memoria: s.total_memory(),
            versione,
            ottimizzata: !cfg!(debug_assertions),
        })
    })
    .await
}

#[tauri::command]
async fn consumi() -> Result<Consumi, String> {
    in_disparte(|| consumi::misura(Duration::from_secs(5))).await
}

/// Lavori lunghi fuori dai thread della finestra, che così resta fluida.
async fn in_disparte<T: Send + 'static>(lavoro: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    spawn_blocking(lavoro).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Scansione {
    file: u64,
    cartelle: u64,
    logica: u64,
    occupata: u64,
    solo_cloud: u64,
    illeggibili: u64,
    riservate: u64,
    ms: u64,
    annullata: bool,
    lettore: &'static str,
    thread: usize,
}

/// Legge la cartella personale. La sceglie il motore: dall'interfaccia non arriva mai un percorso.
#[tauri::command]
async fn scansiona(app: AppHandle, canale: Channel<Avanzamento>) -> Result<Scansione, String> {
    let casa = app.path().home_dir().map_err(|e| e.to_string())?;
    una_alla_volta(&app, move |controllo| {
        let progresso = Progresso::default();
        let (thread, lettore) = (lavoratori(), lettore_del_sistema());
        let avanza = || {
            let conta = |n: &AtomicU64| n.load(Relaxed);
            canale
                .send(Avanzamento {
                    file: conta(&progresso.file),
                    cartelle: conta(&progresso.cartelle),
                    occupata: conta(&progresso.occupata),
                    illeggibili: conta(&progresso.illeggibili),
                    ..Default::default()
                })
                .is_ok()
        };
        let esito = con_avanzamento(avanza, || analizza(&casa, lettore, thread, controllo, &progresso))
        .map_err(|e| format!("La cartella personale non si può leggere: {e}"))?;
        Ok(Scansione {
            file: esito.totale.file,
            cartelle: esito.totale.cartelle,
            logica: esito.totale.logica,
            occupata: esito.totale.occupata,
            solo_cloud: esito.totale.solo_cloud,
            illeggibili: esito.illeggibili,
            riservate: esito.riservate,
            ms: esito.durata.as_millis() as u64,
            annullata: esito.annullata,
            lettore: lettore.nome(),
            thread,
        })
    })
    .await
}

/// Una sola lettura del disco per volta: due insieme si rallenterebbero a vicenda.
async fn una_alla_volta<T: Send + 'static>(app: &AppHandle, lavoro: impl FnOnce(&Controllo) -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let controllo = Arc::new(Controllo::default());
    {
        let stato = app.state::<Stato>();
        let mut in_corso = apri(&stato.scansione);
        if in_corso.is_some() {
            return Err("Orbita sta già facendo un’altra cosa. Aspetta che finisca e riprova.".into());
        }
        *in_corso = Some(controllo.clone());
    }
    let esito = in_disparte(move || lavoro(&controllo)).await;
    apri(&app.state::<Stato>().scansione).take();
    esito
}

/// Com'è il disco adesso, con l'ultima analisi salvata.
#[tauri::command]
async fn situazione(app: AppHandle) -> Result<Situazione, String> {
    in_disparte(move || {
        let disco = disco_di_sistema().map_err(|e| e.to_string())?;
        let luoghi = Luoghi::del_sistema(&disco).map_err(|e| e.to_string())?;
        let situazione = app.state::<Analista>().situazione(&disco, &luoghi);
        let s = app.state::<Stato>();
        s.arrivo(&s.disco_ms, "disco pronto", vec![]);
        Ok(situazione)
    })
    .await
}

/// Legge tutto il disco di sistema. Risponde vuoto se è stata annullata.
#[tauri::command]
async fn analizza_disco(app: AppHandle, canale: Channel<Avanzamento>) -> Result<Option<AnalisiVista>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let luoghi = disco_di_sistema().and_then(|d| Luoghi::del_sistema(&d)).map_err(|e| e.to_string())?;
        let avanza = |v| canale.send(v).is_ok();
        a.state::<Installate>().basta();
        let fatta = a.state::<Analista>().analizza(&disco_di_sistema, &luoghi, lettore_del_sistema(), controllo, avanza).map_err(|e| e.to_string());
        a.state::<Cestinaio>().scade();
        fatta
    })
    .await
}

/// Il contenuto di una voce. Riceve un numero, mai un percorso, e l'analisi a cui quel numero appartiene.
#[tauri::command]
async fn ramo(app: AppHandle, analisi: i64, id: u32, strati: u32) -> Result<Ramo, String> {
    in_disparte(move || app.state::<Analista>().ramo(analisi, id, strati).ok_or_else(|| "Questa voce non c'è più.".into())).await
}

/// Dove si trova una voce, da mostrare a chi usa il computer.
#[tauri::command]
fn via(a: State<'_, Analista>, analisi: i64, id: u32) -> Option<String> {
    a.via(analisi, id)
}

/// Cosa è cambiato da un'analisi di prima. Vuoto se non c'è con cosa confrontare.
#[tauri::command]
async fn cambiamenti(app: AppHandle, analisi: i64) -> Result<Option<Cambiamenti>, String> {
    in_disparte(move || Ok(app.state::<Analista>().cambiamenti(analisi))).await
}

/// Cosa si può togliere, secondo l'ultima analisi. Vuoto se non ce n'è una.
#[tauri::command]
async fn pulizia(app: AppHandle) -> Result<Option<Pulizia>, String> {
    in_disparte(move || Ok(app.state::<Analista>().vista().map(|v| pulizia::elenco(&v, &installata)))).await
}

/// I file grandi della cartella personale che nessuna regola riconosce. Vuoto se non c'è un'analisi.
#[tauri::command]
async fn grandi(app: AppHandle) -> Result<Option<Grandi>, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        Ok(app.state::<Analista>().vista().map(|v| pulizia::elenco_grandi(&v, &posti)))
    })
    .await
}

/// Perché una voce che si sta guardando non si può eliminare. Vuoto se si può. Non tocca niente.
#[tauri::command]
async fn eliminabile(app: AppHandle, analisi: i64, id: u32) -> Result<Option<pulizia::Perche>, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        pulizia::eliminabile(app.state::<Analista>().vista().as_deref(), analisi, id, &Protetti::del_sistema(&posti))
    })
    .await
}

/// Riguarda sul disco le voci scelte e dice cosa succederebbe togliendole. Non tocca niente. Risponde vuoto se è stata annullata.
#[tauri::command]
async fn anteprima(app: AppHandle, analisi: i64, scelti: Vec<u32>) -> Result<Option<Anteprima>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let piano = pulizia::anteprima(a.state::<Analista>().vista().as_deref(), analisi, &scelti, &Protetti::del_sistema(&posti), &Adesso::del_sistema(), controllo)?;
        Ok(piano.map(|p| {
            let voci: Vec<_> = p.voci.iter().map(Into::into).collect();
            let tuoi = p.voci.iter().filter(|v| v.regola.is_none() && v.salto.is_none()).count();
            Anteprima { piano: a.state::<Cestinaio>().metti(p), pronto: cestino_del_sistema().pronto().is_ok(), tuoi, voci }
        }))
    })
    .await
}

/// Le app installate, in ordine di nome. Il conto dei pesi di prima si ferma.
#[tauri::command]
async fn app_elenco(app: AppHandle) -> Result<ElencoApp, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        Ok(app.state::<Installate>().elenco(installate(&posti.personale)))
    })
    .await
}

/// Il peso di ogni app, e il resto che si sa solo guardandola, una alla volta.
#[tauri::command]
async fn app_pesa(app: AppHandle, elenco: u64, canale: Channel<Pesata>) -> Result<(), String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        app.state::<Installate>().pesa(elenco, &posti.personale, lettore_del_sistema(), &|p| canale.send(p).is_ok());
        Ok(())
    })
    .await
}

/// Dove Windows installa le app di un solo utente.
fn programmi_di_windows(posti: &Posti) -> Option<std::path::PathBuf> {
    posti.locale.as_ref().map(|l| l.join("Programs"))
}

/// Cosa si toglierebbe disinstallando quell'app. Non tocca niente.
#[tauri::command]
async fn app_scheda(app: AppHandle, elenco: u64, id: usize) -> Result<Scheda, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        app.state::<Installate>().scheda(elenco, id, &posti.personale, lettore_del_sistema())
    })
    .await
}

/// L'anteprima della disinstallazione: si conferma con `esegui`, come le altre.
#[tauri::command]
async fn app_anteprima(app: AppHandle, elenco: u64, id: usize, scelti: Vec<u32>) -> Result<Option<Anteprima>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let programmi = programmi_di_windows(&posti);
        a.state::<Installate>().riguarda(elenco, id, &posti.personale, || installate(&posti.personale), programmi.as_deref())?;
        let piano = a.state::<Installate>().anteprima(elenco, id, &scelti, &Protetti::del_sistema(&posti), &Adesso::del_sistema(), controllo)?;
        Ok(piano.map(|p| {
            let voci: Vec<_> = p.voci.iter().map(Into::into).collect();
            Anteprima { piano: a.state::<Cestinaio>().metti(p), pronto: cestino_del_sistema().pronto().is_ok(), tuoi: 0, voci }
        }))
    })
    .await
}

/// Mostra nel Finder o in Esplora file la cartella di quell'app. Come `apri_cestino`, dal thread della finestra.
#[tauri::command]
fn app_mostra(i: State<'_, Installate>, elenco: u64, id: usize) -> Result<(), String> {
    orbita_core::app::apri(&i.cartella(elenco, id)?).map_err(|e| e.to_string())
}

/// Avvia il programma di rimozione di quell'app. Le domande le fa lui.
#[tauri::command]
fn app_rimozione(i: State<'_, Installate>, elenco: u64, id: usize) -> Result<(), String> {
    i.rimozione(elenco, id)
}

/// Dopo il programma di rimozione: l’app c’è ancora? E cosa ha lasciato?
#[tauri::command]
async fn app_controlla(app: AppHandle, elenco: u64, id: usize) -> Result<Rimasta, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let programmi = programmi_di_windows(&posti);
        app.state::<Installate>().controlla(elenco, id, &posti.personale, &installate(&posti.personale), programmi.as_deref())
    })
    .await
}

/// Cosa c'è nella cartella Download, letta adesso. Vuoto se intanto è stata chiesta un'altra lettura, o lasciata la pagina.
#[tauri::command]
async fn download_elenco(app: AppHandle) -> Result<Option<ElencoDownload>, String> {
    let turno = app.state::<Scaricati>().turno();
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let ho = installate(&posti.personale);
        let elenco = app.state::<Scaricati>().elenco(&turno, orbita_core::download::cartella(&posti), &posti, &ho, lettore_del_sistema())?;
        Ok(elenco.map(|mut e| {
            e.segna_copie(&app.state::<Trovati>().con_una_copia());
            e
        }))
    })
    .await
}

/// La pagina Download è stata lasciata: la lettura in corso si ferma.
#[tauri::command]
fn download_basta(scaricati: State<Scaricati>) {
    scaricati.basta();
}

/// L'anteprima delle voci scelte in Download: si conferma con `esegui`, come le altre.
#[tauri::command]
async fn download_anteprima(app: AppHandle, elenco: u64, scelti: Vec<u32>) -> Result<Option<Anteprima>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let piano = a.state::<Scaricati>().anteprima(elenco, &scelti, &Protetti::del_sistema(&posti), &Adesso::del_sistema(), controllo)?;
        Ok(piano.map(|mut p| {
            // Di un file con doppioni ne resta sempre una copia, anche togliendola da qui.
            a.state::<Trovati>().proteggi(&mut p);
            let voci: Vec<_> = p.voci.iter().map(Into::into).collect();
            let tuoi = p.voci.iter().filter(|v| v.salto.is_none()).count();
            Anteprima { piano: a.state::<Cestinaio>().metti(p), pronto: cestino_del_sistema().pronto().is_ok(), tuoi, voci }
        }))
    })
    .await
}

/// Cerca i doppioni tra i file dell'ultima analisi, rileggendoli. Vuoto se non c'è un'analisi.
#[tauri::command]
async fn doppioni_cerca(app: AppHandle, canale: Channel<Letti>) -> Result<Option<ElencoDoppioni>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let Some(vista) = a.state::<Analista>().vista() else { return Ok(None) };
        let avanza = orbita_core::doppioni::Avanzamento::default();
        let manda = || canale.send(Letti { letti: avanza.letti.load(Relaxed), da_leggere: avanza.da_leggere.load(Relaxed) }).is_ok();
        let cartelle = orbita_core::doppioni::cartelle(&posti);
        Ok(Some(con_avanzamento(manda, || a.state::<Trovati>().cerca(&vista, &posti, &cartelle, orbita_core::download::cartella(&posti), controllo, &avanza))))
    })
    .await
}

/// L'ultima ricerca di doppioni, se ce n'è una: la pagina la ritrova senza rileggere il contenuto.
#[tauri::command]
async fn doppioni_elenco(app: AppHandle) -> Result<Option<ElencoDoppioni>, String> {
    in_disparte(move || Ok(app.state::<Trovati>().ultimo())).await
}

/// L'anteprima delle copie scelte: si conferma con `esegui`, come le altre.
#[tauri::command]
async fn doppioni_anteprima(app: AppHandle, elenco: u64, scelti: Vec<u32>) -> Result<Option<Anteprima>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let piano = a.state::<Trovati>().anteprima(elenco, &scelti, &Protetti::del_sistema(&posti), &Adesso::del_sistema(), controllo)?;
        Ok(piano.map(|p| {
            let voci: Vec<_> = p.voci.iter().map(Into::into).collect();
            // Di un doppione resta un'altra copia: non vale l'avviso sui file di cui non se ne ha.
            Anteprima { piano: a.state::<Cestinaio>().metti(p), pronto: cestino_del_sistema().pronto().is_ok(), tuoi: 0, voci }
        }))
    })
    .await
}

/// Quello che parte da solo, letto adesso.
#[tauri::command]
async fn avvio_elenco(app: AppHandle) -> Result<ElencoAvvio, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        Ok(app.state::<Avvio>().elenco(orbita_core::avvio::voci(&posti.personale)))
    })
    .await
}

/// Spegne o riaccende una voce di quell'elenco, dal prossimo accesso.
#[tauri::command]
async fn avvio_cambia(app: AppHandle, elenco: u64, id: usize, accesa: bool) -> Result<(), String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let adesso = || orbita_core::avvio::voci(&posti.personale);
        app.state::<Avvio>().cambia(elenco, id, accesa, &adesso, &app.state::<Cestinaio>(), &orbita_core::avvio::chiedi_al_sistema, Adesso::del_sistema().quando)
    })
    .await
}

/// Riaccende la voce di quel cambio del Registro.
#[tauri::command]
async fn avvio_riaccendi(app: AppHandle, numero: u64) -> Result<(), String> {
    in_disparte(move || app.state::<Cestinaio>().riaccendi(numero, &orbita_core::avvio::chiedi_al_sistema, Adesso::del_sistema().quando)).await
}

/// Le Impostazioni di sistema, per quello che da qui non si cambia. Dal thread della finestra, come `apri_cestino`.
#[tauri::command]
fn avvio_impostazioni() -> Result<(), String> {
    orbita_core::avvio::apri_impostazioni().map_err(|e| e.to_string())
}

/// Porta nel Cestino quello che c'era nell'ultima anteprima. `annulla` la ferma dopo la voce a cui è arrivata.
#[tauri::command]
async fn esegui(app: AppHandle, piano: u64, canale: Channel<usize>) -> Result<Fatte, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        a.state::<Cestinaio>().esegui(piano, cestino_del_sistema(), &Protetti::del_sistema(&posti), &Adesso::del_sistema, controllo, &dice(canale))
    })
    .await
}

/// Rimette dov'era quello che un'operazione ha spostato, se è ancora nel Cestino.
#[tauri::command]
async fn rimetti(app: AppHandle, operazione: u64, canale: Channel<usize>) -> Result<Tornate, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| a.state::<Cestinaio>().rimetti(operazione, cestino_del_sistema(), controllo, Adesso::del_sistema().quando, &dice(canale))).await
}

/// Elimina per sempre quello che un'operazione ha spostato, se è ancora nel Cestino. Il resto del Cestino non si tocca.
#[tauri::command]
async fn elimina(app: AppHandle, operazione: u64, canale: Channel<usize>) -> Result<Tornate, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let liberi = || disco_di_sistema().ok().map(|d| d.liberi);
        a.state::<Cestinaio>().elimina(operazione, cestino_del_sistema(), controllo, Adesso::del_sistema().quando, &liberi, &dice(canale))
    })
    .await
}

/// Quante voci sono fatte. Se la finestra non ascolta più, il lavoro va avanti lo stesso.
fn dice(canale: Channel<usize>) -> impl Fn(usize) {
    move |fatte| drop(canale.send(fatte))
}

/// Cosa ha spostato Orbita, e dov'è adesso.
#[tauri::command]
async fn registro(app: AppHandle) -> Result<RegistroVisto, String> {
    in_disparte(move || app.state::<Cestinaio>().registro(cestino_del_sistema(), Adesso::del_sistema().quando)).await
}

/// Apre il Cestino nel Finder o in Esplora file.
#[tauri::command]
fn apri_cestino() -> Result<(), String> {
    orbita_core::apri_cestino().map_err(|e| e.to_string())
}

/// Cosa hanno Docker, Xcode e il Finder. Può metterci qualche secondo. Non cambia niente, e non accende niente.
#[tauri::command]
async fn strumenti(app: AppHandle) -> Result<StrumentiVisti, String> {
    in_disparte(move || {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        let backup = app.state::<Analista>().vista().and_then(|v| backup_dei_telefoni(&v, &posti));
        Ok(app.state::<Strumenti>().guarda(backup))
    })
    .await
}

/// Toglie per sempre una riga di quella lettura, con lo strumento di chi l'ha fatta. Una volta cominciato non si interrompe.
#[tauri::command]
async fn usa_strumento(app: AppHandle, lettura: u64, riga: usize) -> Result<Andata, String> {
    let a = app.clone();
    una_alla_volta(&app, move |_| {
        let liberi = || disco_di_sistema().ok().map(|d| d.liberi);
        a.state::<Strumenti>().usa(lettura, riga, Adesso::del_sistema().quando, &liberi, strumenti::pazienza)
    })
    .await
}

/// Cosa ha tolto Orbita con quegli strumenti. `chiarisci`: prima chiede com'è finito quello che era rimasto a metà, e può metterci.
#[tauri::command]
async fn storia_strumenti(app: AppHandle, chiarisci: bool) -> Result<StoriaVista, String> {
    in_disparte(move || {
        let s = app.state::<Strumenti>();
        if chiarisci { s.chiarisci(Adesso::del_sistema().quando) } else { s.storia() }
    })
    .await
}

/// Mostra nel Finder i backup di iPhone e iPad.
#[tauri::command]
fn apri_backup() -> Result<(), String> {
    orbita_core::strumenti::apri_backup().map_err(|e| e.to_string())
}

/// Come vanno gli aggiornamenti, adesso e ogni volta che cambia qualcosa.
#[tauri::command]
fn aggiornamenti(a: State<'_, Aggiornatore>, canale: Channel<Visto>) {
    a.segui(canale);
}

#[tauri::command]
fn aggiorna_da_sola(app: AppHandle, si: bool) -> Result<(), String> {
    app.state::<Aggiornatore>().da_sola(si)?;
    if si {
        // Chi la riaccende non aspetta il prossimo giro.
        async_runtime::spawn(async move { app.state::<Aggiornatore>().cerca(&app, false).await });
    }
    Ok(())
}

/// `voluta`: chi usa Orbita ha chiesto proprio di scaricarla, anche se non si aggiorna da sola.
#[tauri::command]
async fn cerca_aggiornamenti(app: AppHandle, voluta: bool) {
    app.state::<Aggiornatore>().cerca(&app, voluta).await;
}

/// Chiude l'app, installa la versione nuova e la riapre. Non mentre si lavora sui file.
#[tauri::command]
fn aggiorna_adesso(app: AppHandle) -> Result<(), String> {
    if apri(&app.state::<Stato>().scansione).is_some() {
        return Err("Orbita sta lavorando. Aspetta che finisca, poi riprova.".into());
    }
    if app.state::<Aggiornatore>().riaprendo()? {
        app.request_restart();
    }
    Ok(())
}

#[tauri::command]
fn pausa(s: State<'_, Stato>, si: bool) {
    if let Some(c) = &*apri(&s.scansione) {
        c.pausa(si);
    }
}

#[tauri::command]
fn annulla(s: State<'_, Stato>) {
    abbandona(&s.scansione);
}

#[tauri::command]
fn tieni(s: State<'_, Stato>, cosa: String) {
    *apri(&s.tenuto) = Some(cosa);
}

/// Chiude la finestra, misura quanto pesa Orbita da sola, e la riapre.
#[tauri::command]
fn riposa(app: AppHandle) -> Result<(), String> {
    let finestra = app.get_webview_window(FINESTRA).ok_or("La finestra non c'è.")?;
    app.state::<Stato>().a_riposo.store(true, Relaxed);
    if let Err(e) = finestra.destroy() {
        app.state::<Stato>().a_riposo.store(false, Relaxed);
        return Err(e.to_string());
    }
    thread::spawn(move || {
        app.state::<Analista>().riposa();
        thread::sleep(ASSESTA);
        let misure: Vec<_> = (0..GIRI).filter_map(|_| consumi::misura(MISURA).ok()).collect();
        eprintln!("a riposo: {misure:?}");
        let stato = app.state::<Stato>();
        *apri(&stato.riposo) = misure;
        let riaperta = mostra(&app);
        stato.a_riposo.store(false, Relaxed);
        // Senza finestra non resta niente da vedere: meglio uscire che restare aperti di nascosto.
        if riaperta.is_err() {
            app.exit(1);
        }
    });
    Ok(())
}

fn mostra(app: &AppHandle) -> tauri::Result<()> {
    let config = app.config().app.windows.iter().find(|w| w.label == FINESTRA).expect("finestra in tauri.conf.json");
    WebviewWindowBuilder::from_config(app, config)?.build()?;
    Ok(())
}

fn segna(app: &AppHandle, passo: &str) {
    let s = app.state::<Stato>();
    apri(&s.passi).push((passo.into(), s.partenza.elapsed().as_millis() as u64));
}

fn main() {
    let partenza = Instant::now();
    let partenza_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
    if let Err(e) = prepara() {
        // Senza questa garanzia un file di iCloud potrebbe essere scaricato: meglio non partire.
        eprintln!("Orbita non può impedire al sistema di scaricare file dal cloud: {e}");
        std::process::exit(1);
    }
    let contesto = tauri::generate_context!();
    let con_la_chiave = aggiornamenti::ha_la_chiave(&contesto);
    let mut app = tauri::Builder::default();
    if con_la_chiave {
        app = app.plugin(tauri_plugin_updater::Builder::new().build());
    }
    app.manage(Stato {
            partenza,
            partenza_ms,
            passi: Mutex::default(),
            avvio_ms: Mutex::default(),
            disco_ms: Mutex::default(),
            riposo: Mutex::default(),
            tenuto: Mutex::default(),
            scansione: Mutex::default(),
            a_riposo: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            pronta, situazione, analizza_disco, ramo, via, cambiamenti, pausa, annulla, computer, consumi, scansiona, riposa, tieni, pulizia,
            grandi, eliminabile, anteprima, esegui, rimetti, elimina, registro, apri_cestino,
            app_elenco, app_pesa, app_scheda, app_anteprima, app_mostra, app_rimozione, app_controlla,
            download_elenco, download_basta, download_anteprima,
            doppioni_cerca, doppioni_elenco, doppioni_anteprima,
            avvio_elenco, avvio_cambia, avvio_riaccendi, avvio_impostazioni,
            strumenti, usa_strumento, storia_strumenti, apri_backup,
            aggiornamenti, aggiorna_da_sola, cerca_aggiornamenti, aggiorna_adesso
        ])
        .setup(move |app| {
            segna(app.handle(), "Programma partito");
            // Quella locale: l'altra, su Windows, nelle reti aziendali viene copiata su un server.
            let dati = app.path().app_local_data_dir()?;
            app.manage(Analista::nuovo(dati.join("analisi.db")));
            app.manage(Cestinaio::nuovo(dati.join("registro.db")));
            app.manage(Installate::default());
            app.manage(Scaricati::default());
            app.manage(Trovati::default());
            app.manage(Avvio::default());
            app.manage(Strumenti::nuovi(dati.join("strumenti.db"), attrezzi()));
            app.manage(Aggiornatore::nuovo(&dati, app.package_info().version.clone(), con_la_chiave));
            mostra(app.handle())?;
            segna(app.handle(), "Finestra creata");
            if con_la_chiave {
                aggiornamenti::avvia(app.handle().clone());
            }
            Ok(())
        })
        .build(contesto)
        .expect("Orbita non riesce a partire")
        .run(|app, evento| match evento {
            RunEvent::ExitRequested { api, code: None, .. } if app.state::<Stato>().a_riposo.load(Relaxed) => api.prevent_exit(),
            RunEvent::Exit => {
                let al_massimo = if app.state::<Strumenti>().al_lavoro() { STRUMENTO_AL_LAVORO } else { SALUTO };
                let fermo = aspetta(&app.state::<Stato>().scansione, al_massimo);
                app.state::<Aggiornatore>().installa(fermo);
            }
            _ => {}
        });
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn una_pagina_nuova_ferma_la_lettura_che_nessuno_segue_piu() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("dentro")).unwrap();
        let controllo = Arc::new(Controllo::default());
        controllo.pausa(true);
        let scansione = Mutex::new(Some(controllo.clone()));
        abbandona(&scansione);
        // Se restasse in pausa, qui il test non finirebbe mai.
        let e = analizza(d.path(), lettore_del_sistema(), 1, &controllo, &Progresso::default()).unwrap();
        assert!(e.annullata);
        abbandona(&Mutex::new(None));
    }

    #[test]
    fn uscendo_si_aspetta_la_voce_che_si_sta_spostando() {
        let controllo = Arc::new(Controllo::default());
        controllo.pausa(true);
        let scansione = Arc::new(Mutex::new(Some(controllo.clone())));
        let (altrove, finito) = (scansione.clone(), Arc::new(AtomicBool::new(false)));
        let detto = finito.clone();
        thread::spawn(move || {
            let d = tempfile::tempdir().unwrap();
            // In pausa: finisce solo quando chi esce la annulla.
            analizza(d.path(), lettore_del_sistema(), 1, &controllo, &Progresso::default()).unwrap();
            thread::sleep(Duration::from_millis(50));
            detto.store(true, Relaxed);
            apri(&altrove).take();
        });
        assert!(aspetta(&scansione, Duration::from_secs(5)));
        assert!(finito.load(Relaxed));
        // Se non finisce mai, si esce lo stesso.
        let inizio = Instant::now();
        assert!(!aspetta(&Mutex::new(Some(Arc::default())), Duration::from_millis(50)));
        assert!(inizio.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn la_prima_pagina_non_ferma_l_analisi_appena_chiesta() {
        let d = tempfile::tempdir().unwrap();
        let annullata = |avvio: Option<u64>| {
            let controllo = Arc::new(Controllo::default());
            pagina_nuova(&Mutex::new(avvio), &Mutex::new(Some(controllo.clone())));
            analizza(d.path(), lettore_del_sistema(), 1, &controllo, &Progresso::default()).unwrap().annullata
        };
        // Chi clicca «Analizza» un attimo prima che la pagina dica di essere pronta non perde l'analisi.
        assert!(!annullata(None));
        assert!(annullata(Some(900)));
    }
}
