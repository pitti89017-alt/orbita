//! Orbita, prove tecniche: misura motore, finestra, memoria e permessi su un computer vero. Sola lettura.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod consumi;
mod permessi;

use consumi::Consumi;
use orbita_core::{Controllo, Progresso, analizza, lavoratori, lettore_del_sistema, prepara};
use serde::Serialize;
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{RecvTimeoutError, channel},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindowBuilder, async_runtime::spawn_blocking, ipc::Channel};

const FINESTRA: &str = "prove";
/// A finestra chiusa: prima si lascia assestare il sistema, poi si misura.
const ASSESTA: Duration = Duration::from_secs(5);
const MISURA: Duration = Duration::from_secs(10);

struct Stato {
    partenza: Instant,
    /// La stessa partenza nell'orologio che conosce anche la pagina: millisecondi dal 1970.
    partenza_ms: f64,
    /// Un passo dell'avvio e quanti millisecondi dopo il lancio è finito.
    passi: Mutex<Vec<(String, u64)>>,
    avvio_ms: Mutex<Option<u64>>,
    mappa_ms: Mutex<Option<u64>>,
    riposo: Mutex<Option<Consumi>>,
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
    riposo: Option<Consumi>,
    tenuto: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MappaPronta {
    mappa_ms: u64,
    passi: Vec<(String, u64)>,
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

/// La pagina è sullo schermo.
#[tauri::command]
fn pronta(s: State<'_, Stato>, passi: Vec<(String, f64)>) -> Pronta {
    Pronta {
        avvio_ms: Some(s.arrivo(&s.avvio_ms, "pronta", passi)),
        riposo: apri(&s.riposo).take(),
        tenuto: apri(&s.tenuto).take(),
    }
}

/// Anche la mappa 3D è sullo schermo.
#[tauri::command]
fn mappa_pronta(s: State<'_, Stato>, passi: Vec<(String, f64)>) -> MappaPronta {
    let mappa_ms = s.arrivo(&s.mappa_ms, "mappa pronta", passi);
    MappaPronta { mappa_ms, passi: apri(&s.passi).clone() }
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
    accesso_completo: Option<bool>,
}

#[tauri::command]
async fn computer(app: AppHandle) -> Result<Computer, String> {
    let casa = app.path().home_dir().map_err(|e| e.to_string())?;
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
            accesso_completo: permessi::accesso_completo(&casa),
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

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Avanzamento {
    file: u64,
    cartelle: u64,
    occupata: u64,
    illeggibili: u64,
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
    ms: u64,
    annullata: bool,
    lettore: &'static str,
    thread: usize,
}

/// Legge la cartella personale. La sceglie il motore: dall'interfaccia non arriva mai un percorso.
#[tauri::command]
async fn scansiona(app: AppHandle, canale: Channel<Avanzamento>) -> Result<Scansione, String> {
    let casa = app.path().home_dir().map_err(|e| e.to_string())?;
    let controllo = Arc::new(Controllo::default());
    {
        let stato = app.state::<Stato>();
        let mut in_corso = apri(&stato.scansione);
        if in_corso.is_some() {
            return Err("Una scansione è già in corso.".into());
        }
        *in_corso = Some(controllo.clone());
    }
    let esito = in_disparte(move || {
        let progresso = Progresso::default();
        let (thread, lettore) = (lavoratori(), lettore_del_sistema());
        let esito = thread::scope(|s| {
            let (fine, finita) = channel::<()>();
            let progresso = &progresso;
            // Dieci aggiornamenti al secondo bastano all'occhio e non pesano sulla finestra.
            s.spawn(move || {
                while finita.recv_timeout(Duration::from_millis(100)) == Err(RecvTimeoutError::Timeout) {
                    let conta = Avanzamento {
                        file: progresso.file.load(Relaxed),
                        cartelle: progresso.cartelle.load(Relaxed),
                        occupata: progresso.occupata.load(Relaxed),
                        illeggibili: progresso.illeggibili.load(Relaxed),
                    };
                    if canale.send(conta).is_err() {
                        break;
                    }
                }
            });
            let esito = analizza(&casa, lettore, thread, &controllo, progresso);
            drop(fine);
            esito
        })
        .map_err(|e| format!("La cartella personale non si può leggere: {e}"))?;
        Ok(Scansione {
            file: esito.totale.file,
            cartelle: esito.totale.cartelle,
            logica: esito.totale.logica,
            occupata: esito.totale.occupata,
            solo_cloud: esito.totale.solo_cloud,
            illeggibili: esito.illeggibili,
            ms: esito.durata.as_millis() as u64,
            annullata: esito.annullata,
            lettore: lettore.nome(),
            thread,
        })
    })
    .await;
    apri(&app.state::<Stato>().scansione).take();
    esito
}

#[tauri::command]
fn pausa(s: State<'_, Stato>, si: bool) {
    if let Some(c) = &*apri(&s.scansione) {
        c.pausa(si);
    }
}

#[tauri::command]
fn annulla(s: State<'_, Stato>) {
    if let Some(c) = &*apri(&s.scansione) {
        c.annulla();
    }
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
        thread::sleep(ASSESTA);
        let misura = consumi::misura(MISURA);
        let stato = app.state::<Stato>();
        *apri(&stato.riposo) = misura.ok();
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
    tauri::Builder::default()
        .manage(Stato {
            partenza,
            partenza_ms,
            passi: Mutex::default(),
            avvio_ms: Mutex::default(),
            mappa_ms: Mutex::default(),
            riposo: Mutex::default(),
            tenuto: Mutex::default(),
            scansione: Mutex::default(),
            a_riposo: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![pronta, mappa_pronta, computer, consumi, scansiona, pausa, annulla, riposa, tieni])
        .setup(|app| {
            segna(app.handle(), "Programma partito");
            mostra(app.handle())?;
            segna(app.handle(), "Finestra creata");
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Orbita non riesce a partire")
        .run(|app, evento| {
            if let RunEvent::ExitRequested { api, code: None, .. } = evento
                && app.state::<Stato>().a_riposo.load(Relaxed)
            {
                api.prevent_exit();
            }
        });
}
