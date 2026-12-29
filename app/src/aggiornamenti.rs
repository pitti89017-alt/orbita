//! Gli aggiornamenti: l'unica cosa per cui Orbita usa la rete.
//!
//! Chiede a GitHub se c'è una versione nuova, la scarica, controlla che sia firmata con la nostra chiave e la mette al posto di
//! questa quando l'app si chiude. Una versione con la firma sbagliata, o firmata per un altro numero, non si installa.
//! Non manda niente: né nomi di file, né risultati. La pagina non può scaricare né installare da sola: può solo chiederlo.
//!
//! Funziona solo nelle versioni pubblicate: quelle compilate in casa o per prova non hanno la chiave, e non si aggiornano.
use crate::apri;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, Runtime, async_runtime::block_on, ipc::Channel};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// Prima si lascia partire l'app in pace.
const DOPO_L_AVVIO: Duration = Duration::from_secs(15);
const OGNI: Duration = Duration::from_secs(6 * 60 * 60);
const RISPOSTA: Duration = Duration::from_secs(30);
const SCARICO: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "fa", rename_all = "kebab-case")]
pub enum Passo {
    /// Questa copia non si aggiorna da sola.
    Assente,
    /// Niente in corso.
    Fermo,
    Cerca,
    Scarica { nuova: String },
    /// Si installa quando l'app si chiude.
    Pronta { nuova: String },
    NonRiuscito { perche: Perche },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Perche {
    Rete,
    /// Quello che è arrivato non è firmato da noi, o non è la versione annunciata.
    Firma,
    /// Orbita non può scrivere nella cartella dove sta.
    Cartella,
    /// La volta scorsa l'installazione è cominciata, ma l'app è rimasta quella di prima.
    Installazione,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Visto {
    versione: String,
    /// Cerca e scarica senza che nessuno lo chieda.
    da_sola: bool,
    passo: Passo,
    /// L'ultima volta che GitHub ha risposto, in secondi dal 1970. Manca se non è successo da quando l'app è aperta.
    controllato: Option<i64>,
}

pub struct Aggiornatore {
    /// Se c'è questo file, chi usa Orbita non vuole che si aggiorni da sola.
    spenti: PathBuf,
    /// La versione che si stava installando l'ultima volta che l'app si è chiusa.
    tentata: PathBuf,
    visto: Mutex<Visto>,
    pronta: Mutex<Option<(Update, Vec<u8>)>>,
    /// Quante volte è stato detto di no: se cambia mentre si scarica, quello che arriva si butta.
    rinunce: AtomicU64,
    occupato: AtomicBool,
    /// Dopo l'installazione l'app va riaperta.
    riapri: AtomicBool,
    pagina: Mutex<Option<Channel<Visto>>>,
}

/// Una versione pubblicata ha la chiave dentro.
pub fn ha_la_chiave<R: Runtime>(contesto: &tauri::Context<R>) -> bool {
    contesto.config().plugins.0.contains_key("updater")
}

impl Aggiornatore {
    pub fn nuovo(dati: &Path, versione: String, attivo: bool) -> Aggiornatore {
        let (spenti, tentata) = (dati.join("aggiornamenti-spenti"), dati.join("aggiornamento-tentato"));
        let passo = match fs::read_to_string(&tentata) {
            _ if !attivo => Passo::Assente,
            Ok(v) if v != versione => Passo::NonRiuscito { perche: Perche::Installazione },
            _ => Passo::Fermo,
        };
        if attivo {
            let _ = fs::remove_file(&tentata);
        }
        let visto = Visto { versione, da_sola: !spenti.exists(), passo, controllato: None };
        Aggiornatore { spenti, tentata, visto: Mutex::new(visto), pronta: Mutex::default(), rinunce: AtomicU64::new(0), occupato: AtomicBool::new(false), riapri: AtomicBool::new(false), pagina: Mutex::default() }
    }

    pub fn visto(&self) -> Visto {
        apri(&self.visto).clone()
    }

    /// La pagina vuole sapere come va, adesso e ogni volta che cambia.
    pub fn segui(&self, canale: Channel<Visto>) {
        let _ = canale.send(self.visto());
        *apri(&self.pagina) = Some(canale);
    }

    fn segna(&self, cambia: impl FnOnce(&mut Visto)) {
        let visto = {
            let mut v = apri(&self.visto);
            cambia(&mut v);
            v.clone()
        };
        if let Some(c) = &*apri(&self.pagina) {
            let _ = c.send(visto);
        }
    }

    /// Spegnendola si butta anche quello che era già scaricato: chi dice no non si ritrova una versione nuova.
    pub fn da_sola(&self, si: bool) -> Result<(), String> {
        let fatto = if si { fs::remove_file(&self.spenti).or_else(|e| if self.spenti.exists() { Err(e) } else { Ok(()) }) } else { fs::write(&self.spenti, "") };
        fatto.map_err(|e| format!("La scelta non si è salvata: {e}"))?;
        if !si {
            let mut pronta = apri(&self.pronta);
            self.rinunce.fetch_add(1, Relaxed);
            pronta.take();
        }
        self.segna(|v| {
            v.da_sola = si;
            if !si && matches!(v.passo, Passo::Pronta { .. }) {
                v.passo = Passo::Fermo;
            }
        });
        Ok(())
    }

    /// Cerca una versione nuova e, se c'è, la scarica e ne controlla la firma. Non installa niente.
    pub async fn cerca<R: Runtime>(&self, app: &AppHandle<R>) {
        if self.visto().passo == Passo::Assente || self.occupato.swap(true, Relaxed) {
            return;
        }
        let prima = self.visto().passo;
        self.segna(|v| v.passo = Passo::Cerca);
        let esito = self.trova(app).await;
        self.segna(|v| {
            v.passo = match esito {
                Ok(p) => p,
                // Quella già scaricata resta buona anche se adesso la rete non c'è.
                Err(_) if matches!(prima, Passo::Pronta { .. }) && apri(&self.pronta).is_some() => prima,
                Err(perche) => Passo::NonRiuscito { perche },
            }
        });
        self.occupato.store(false, Relaxed);
    }

    async fn trova<R: Runtime>(&self, app: &AppHandle<R>) -> Result<Passo, Perche> {
        // Prima di scaricare: senza permesso il sistema chiederebbe la password, e Orbita non la vuole.
        if !orbita_core::si_puo_sostituire(&std::env::current_exe().map_err(|_| Perche::Cartella)?) {
            return Err(Perche::Cartella);
        }
        let trovata = app.updater_builder().timeout(RISPOSTA).build().map_err(perche)?.check().await.map_err(perche)?;
        let ora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        self.segna(|v| v.controllato = Some(ora));
        let Some(mut nuova) = trovata else { return Ok(Passo::Fermo) };
        let passo = Passo::Pronta { nuova: nuova.version.clone() };
        if apri(&self.pronta).as_ref().is_some_and(|(gia, _)| gia.version == nuova.version) {
            return Ok(passo);
        }
        let rinunce = self.rinunce.load(Relaxed);
        self.segna(|v| v.passo = Passo::Scarica { nuova: nuova.version.clone() });
        nuova.timeout = Some(SCARICO);
        // Finisce bene solo se la firma è la nostra ed è per questa versione.
        let pacchetto = nuova.download(|_, _| {}, || {}).await.map_err(perche)?;
        let mut pronta = apri(&self.pronta);
        if self.rinunce.load(Relaxed) != rinunce {
            return Ok(Passo::Fermo);
        }
        *pronta = Some((nuova, pacchetto));
        Ok(passo)
    }

    /// L'app si sta chiudendo. `fermo`: nessun lavoro sui file è rimasto a metà.
    ///
    /// Su Windows, se riesce, non torna: l'installatore parte e l'app esce.
    pub fn installa(&self, fermo: bool) {
        if !fermo || orbita_core::computer_in_spegnimento() {
            return;
        }
        let Some((nuova, pacchetto)) = apri(&self.pronta).take() else { return };
        let _ = fs::write(&self.tentata, &nuova.version);
        if let Err(e) = nuova.restart_after_install(self.riapri.load(Relaxed)).install(pacchetto) {
            eprintln!("aggiornamento non installato: {e}");
        }
    }

    /// Da qui in poi, chiudendo, l'app si riapre. Falso se non c'è niente da installare.
    pub fn riaprendo(&self) -> bool {
        let pronta = apri(&self.pronta).is_some();
        self.riapri.store(pronta, Relaxed);
        pronta
    }
}

fn perche(e: Error) -> Perche {
    eprintln!("aggiornamenti: {e}");
    match e {
        Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => Perche::Firma,
        _ => Perche::Rete,
    }
}

/// Cerca da sola, poco dopo l'avvio e poi ogni sei ore. Nel frattempo dorme.
pub fn avvia(app: AppHandle) {
    thread::spawn(move || {
        thread::sleep(DOPO_L_AVVIO);
        loop {
            let a = app.state::<Aggiornatore>();
            if a.visto().da_sola {
                block_on(a.cerca(&app));
            }
            thread::sleep(OGNI);
        }
    });
}

#[cfg(test)]
mod prove {
    use super::*;
    use serde_json::json;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};

    const CHIAVE: &str = include_str!("../prove/aggiornamenti/chiave.pub");
    const BUONA: &str = include_str!("../prove/aggiornamenti/buona.sig");
    const ESTRANEA: &str = include_str!("../prove/aggiornamenti/estranea.sig");
    const SENZA_VERSIONE: &str = include_str!("../prove/aggiornamenti/senza-versione.sig");
    const PACCHETTO: &[u8] = include_bytes!("../prove/aggiornamenti/pacchetto");

    /// Fa la parte di GitHub: annuncia `versione` con questa firma, e dà `pacchetto`. Dice quante volte l'hanno scaricato.
    fn github(versione: &str, firma: &str, pacchetto: &'static [u8]) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        github_che(versione, firma, pacchetto, || {})
    }

    /// Come `github`, ma prima di dare il pacchetto fa anche altro.
    fn github_che(versione: &str, firma: &str, pacchetto: &'static [u8], prima: impl Fn() + Send + 'static) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        let porta = TcpListener::bind("127.0.0.1:0").unwrap();
        let qui = format!("http://{}", porta.local_addr().unwrap());
        let uno = json!({ "url": format!("{qui}/pacchetto"), "signature": firma });
        let annuncio = json!({ "version": versione, "platforms": { "linux-x86_64": uno, "linux-aarch64": uno, "darwin-aarch64": uno, "windows-x86_64": uno, "windows-aarch64": uno } }).to_string();
        let scaricati = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let conta = scaricati.clone();
        thread::spawn(move || {
            for c in porta.incoming() {
                let mut c = c.unwrap();
                let mut b = [0; 4096];
                let n = c.read(&mut b).unwrap();
                let corpo = if b[..n].starts_with(b"GET /pacchetto") {
                    prima();
                    conta.fetch_add(1, Relaxed);
                    pacchetto
                } else {
                    annuncio.as_bytes()
                };
                let _ = write!(c, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", corpo.len()).and_then(|()| c.write_all(corpo));
            }
        });
        (format!("{qui}/latest.json"), scaricati)
    }

    /// Un'app con la stessa configurazione di quelle pubblicate, che però cerca le versioni a `dove`.
    fn app(dove: &str) -> tauri::App<MockRuntime> {
        let mut pubblicata: serde_json::Value = serde_json::from_str(include_str!("../rilascio.conf.json")).unwrap();
        let mut conf = pubblicata["plugins"]["updater"].take();
        conf["pubkey"] = CHIAVE.into();
        conf["endpoints"] = json!([dove]);
        conf["dangerousInsecureTransportProtocol"] = true.into();
        let mut contesto = mock_context(noop_assets());
        contesto.package_info_mut().version = "0.3.0".parse().unwrap();
        contesto.config_mut().plugins.0.insert("updater".into(), conf);
        assert!(ha_la_chiave(&contesto));
        mock_builder().plugin(tauri_plugin_updater::Builder::new().build()).build(contesto).unwrap()
    }

    fn dopo_aver_cercato(versione: &str, firma: &str, pacchetto: &'static [u8]) -> (Aggiornatore, tempfile::TempDir) {
        let d = tempfile::tempdir().unwrap();
        let a = Aggiornatore::nuovo(d.path(), "0.3.0".into(), true);
        block_on(a.cerca(app(&github(versione, firma, pacchetto).0).handle()));
        (a, d)
    }

    #[test]
    fn una_versione_nuova_firmata_da_noi_e_pronta() {
        let (a, _d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
        assert!(a.visto().controllato.is_some());
        assert_eq!(apri(&a.pronta).as_ref().unwrap().1, PACCHETTO);
    }

    #[test]
    fn quello_che_non_e_firmato_da_noi_si_butta() {
        for (cosa, versione, firma, pacchetto) in [
            ("la chiave è di un altro", "9.0.0", ESTRANEA, PACCHETTO),
            ("il pacchetto è cambiato", "9.0.0", BUONA, b"pacchetto di provA".as_slice()),
            ("una versione vera, spacciata per più nuova", "9.0.1", BUONA, PACCHETTO),
            ("la firma non dice per che versione è", "9.0.0", SENZA_VERSIONE, PACCHETTO),
            ("la firma non è una firma", "9.0.0", "ciao", PACCHETTO),
        ] {
            let (a, _d) = dopo_aver_cercato(versione, firma, pacchetto);
            assert_eq!(a.visto().passo, Passo::NonRiuscito { perche: Perche::Firma }, "{cosa}");
            assert!(apri(&a.pronta).is_none(), "{cosa}");
            assert!(!a.riaprendo(), "{cosa}");
        }
    }

    #[test]
    fn una_versione_uguale_o_piu_vecchia_non_interessa() {
        for v in ["0.3.0", "0.2.9"] {
            let (a, _d) = dopo_aver_cercato(v, BUONA, PACCHETTO);
            assert_eq!(a.visto().passo, Passo::Fermo, "{v}");
            assert!(apri(&a.pronta).is_none());
        }
    }

    #[test]
    fn quella_gia_scaricata_non_si_riscarica_e_senza_rete_resta() {
        let d = tempfile::tempdir().unwrap();
        let a = Aggiornatore::nuovo(d.path(), "0.3.0".into(), true);
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        let app_ = app(&dove);
        block_on(a.cerca(app_.handle()));
        block_on(a.cerca(app_.handle()));
        assert_eq!(scaricati.load(Relaxed), 1);
        let senza_rete = app("http://127.0.0.1:1/latest.json");
        block_on(a.cerca(senza_rete.handle()));
        assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
        // Chi non ha niente di pronto, invece, lo viene a sapere.
        let b = Aggiornatore::nuovo(d.path(), "0.3.0".into(), true);
        block_on(b.cerca(senza_rete.handle()));
        assert_eq!(b.visto().passo, Passo::NonRiuscito { perche: Perche::Rete });
        assert_eq!(b.visto().controllato, None);
    }

    #[test]
    fn chi_dice_no_non_si_ritrova_una_versione_nuova() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        a.da_sola(false).unwrap();
        assert!(apri(&a.pronta).is_none());
        assert_eq!(a.visto().passo, Passo::Fermo);
        // La scelta vale anche alla prossima apertura, finché non si cambia idea.
        assert!(!Aggiornatore::nuovo(d.path(), "0.3.0".into(), true).visto().da_sola);
        a.da_sola(false).unwrap();
        a.da_sola(true).unwrap();
        a.da_sola(true).unwrap();
        assert!(Aggiornatore::nuovo(d.path(), "0.3.0".into(), true).visto().da_sola);
    }

    #[test]
    fn dire_no_mentre_scarica_vale_lo_stesso() {
        let d = tempfile::tempdir().unwrap();
        let a = std::sync::Arc::new(Aggiornatore::nuovo(d.path(), "0.3.0".into(), true));
        let di_la = a.clone();
        let (dove, scaricati) = github_che("9.0.0", BUONA, PACCHETTO, move || di_la.da_sola(false).unwrap());
        block_on(a.cerca(app(&dove).handle()));
        assert_eq!(scaricati.load(Relaxed), 1);
        assert!(apri(&a.pronta).is_none());
        assert_eq!(a.visto().passo, Passo::Fermo);
        // Chi però lo chiede con il pulsante la scarica, anche da spenta.
        block_on(a.cerca(app(&github("9.0.0", BUONA, PACCHETTO).0).handle()));
        assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
    }

    #[test]
    fn se_un_lavoro_sui_file_e_a_meta_non_si_installa() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        a.installa(false);
        assert!(apri(&a.pronta).is_some());
        assert!(!d.path().join("aggiornamento-tentato").exists());
    }

    #[test]
    fn se_l_installazione_non_ha_cambiato_niente_si_dice() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        // Il pacchetto di prova non è un'app: non si installa, su nessun sistema.
        #[cfg(not(windows))]
        a.installa(true);
        #[cfg(windows)]
        fs::write(&a.tentata, "9.0.0").unwrap();
        let riaperta = |v: &str| Aggiornatore::nuovo(d.path(), v.into(), true).visto().passo;
        assert_eq!(riaperta("0.3.0"), Passo::NonRiuscito { perche: Perche::Installazione });
        // Si dice una volta sola.
        assert_eq!(riaperta("0.3.0"), Passo::Fermo);
        fs::write(d.path().join("aggiornamento-tentato"), "9.0.0").unwrap();
        assert_eq!(riaperta("9.0.0"), Passo::Fermo);
    }

    #[test]
    fn una_copia_senza_chiave_non_usa_la_rete() {
        assert!(!ha_la_chiave(&mock_context::<MockRuntime, _>(noop_assets())));
        let d = tempfile::tempdir().unwrap();
        let a = Aggiornatore::nuovo(d.path(), "0.3.0".into(), false);
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        block_on(a.cerca(app(&dove).handle()));
        assert_eq!(a.visto(), Visto { versione: "0.3.0".into(), da_sola: true, passo: Passo::Assente, controllato: None });
        assert_eq!(scaricati.load(Relaxed), 0);
    }
}
