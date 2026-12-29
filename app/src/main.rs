//! Orbita. In questa versione legge il disco e mostra dove va lo spazio e cosa si potrebbe togliere: non sposta, non cancella e non modifica niente.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analisi;
mod consumi;
mod pulizia;

use analisi::{Analista, AnalisiVista, Avanzamento, Situazione, con_avanzamento};
use consumi::Consumi;
use orbita_core::{
    Controllo, Luoghi, Progresso, Ramo, analizza, disco_di_sistema, lavoratori, lettore_del_sistema, prepara,
    pulizia::{Adesso, Posti, Protetti, installata},
};
use pulizia::{Pulizia, VoceAnteprima};
use serde::Serialize;
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindowBuilder, async_runtime::spawn_blocking, ipc::Channel};

const FINESTRA: &str = "orbita";
/// A finestra chiusa: prima si lascia assestare il sistema, poi si misura.
const ASSESTA: Duration = Duration::from_secs(5);
const MISURA: Duration = Duration::from_secs(10);
/// Appena chiusa la finestra il sistema sta ancora riprendendo la memoria: la prima misura dice com'è, l'ultima vale.
const GIRI: usize = 4;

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
            return Err("Orbita sta già leggendo il disco.".into());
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
        a.state::<Analista>().analizza(&disco_di_sistema, &luoghi, lettore_del_sistema(), controllo, avanza).map_err(|e| e.to_string())
    })
    .await
}

/// Il contenuto di una voce. Riceve un numero, mai un percorso.
#[tauri::command]
async fn ramo(app: AppHandle, id: u32, strati: u32) -> Result<Ramo, String> {
    in_disparte(move || app.state::<Analista>().ramo(id, strati).ok_or_else(|| "Questa voce non c'è più.".into())).await
}

/// Dove si trova una voce, da mostrare a chi usa il computer.
#[tauri::command]
fn via(a: State<'_, Analista>, id: u32) -> Option<String> {
    a.vista()?.via(id)
}

/// Cosa si può togliere, secondo l'ultima analisi. Vuoto se non ce n'è una.
#[tauri::command]
async fn pulizia(app: AppHandle) -> Result<Option<Pulizia>, String> {
    in_disparte(move || Ok(app.state::<Analista>().vista().map(|v| pulizia::elenco(&v, &installata)))).await
}

/// Riguarda sul disco le voci scelte e dice cosa succederebbe togliendole. Non tocca niente. Risponde vuoto se è stata annullata.
#[tauri::command]
async fn anteprima(app: AppHandle, analisi: i64, scelti: Vec<u32>) -> Result<Option<Vec<VoceAnteprima>>, String> {
    let a = app.clone();
    una_alla_volta(&app, move |controllo| {
        let posti = Posti::del_sistema().map_err(|e| e.to_string())?;
        pulizia::anteprima(a.state::<Analista>().vista().as_deref(), analisi, &scelti, &Protetti::del_sistema(&posti), &Adesso::del_sistema(), controllo)
    })
    .await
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
    tauri::Builder::default()
        .manage(Stato {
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
            pronta, situazione, analizza_disco, ramo, via, pausa, annulla, computer, consumi, scansiona, riposa, tieni, pulizia,
            anteprima
        ])
        .setup(|app| {
            segna(app.handle(), "Programma partito");
            // Quella locale: l'altra, su Windows, nelle reti aziendali viene copiata su un server.
            app.manage(Analista::nuovo(app.path().app_local_data_dir()?.join("analisi.db")));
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
