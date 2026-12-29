//! Gli aggiornamenti: l'unica cosa per cui Orbita usa la rete.
//!
//! Chiede a GitHub se c'è una versione nuova, la scarica, controlla che sia firmata con la nostra chiave e la mette al posto di
//! questa quando l'app si chiude. Una versione con la firma sbagliata, o firmata per un altro numero, non si installa.
//! Non manda niente: né nomi di file, né risultati. La pagina non può scaricare né installare da sola: può solo chiederlo.
//!
//! Funziona solo nelle versioni pubblicate: quelle compilate in casa o per prova non hanno la chiave, e non si aggiornano.
use crate::apri;
use semver::Version;
use serde::Serialize;
use std::{
    fs::{self, File},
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
/// Dopo tante installazioni andate male della stessa versione, da sola non ci riprova.
const TENTATIVI: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "fa", rename_all = "kebab-case")]
pub enum Passo {
    /// Questa copia non si aggiorna da sola.
    Assente,
    /// Niente in corso.
    Fermo,
    Cerca,
    /// C'è, ma nessuno ha chiesto di scaricarla: gli aggiornamenti da soli sono spenti.
    Trovata { nuova: String },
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
    /// È successo troppe volte: si riprova solo se qualcuno lo chiede.
    Smesso,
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
    /// La versione che si stava installando l'ultima volta che l'app si è chiusa, e quante volte ci si è provato.
    tentata: PathBuf,
    /// Ogni Orbita aperta tiene un pezzo di questo file. Vedi `unica`.
    aperta: Option<File>,
    visto: Mutex<Visto>,
    pronta: Mutex<Option<(Update, Vec<u8>)>>,
    /// Quante volte è stato detto di no: se cambia mentre si cerca o si scarica, quello che arriva si butta.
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

/// Il posto dove sta l'app si può cambiare senza la password di amministratore?
fn qui_si_puo() -> bool {
    std::env::current_exe().is_ok_and(|p| orbita_core::si_puo_sostituire(&p))
}

fn leggi_tentata(dove: &Path) -> Option<(Version, u32)> {
    let scritto = fs::read_to_string(dove).ok()?;
    let (versione, volte) = scritto.split_once(' ')?;
    Some((versione.parse().ok()?, volte.parse().ok()?))
}

impl Aggiornatore {
    pub fn nuovo(dati: &Path, versione: Version, attivo: bool) -> Aggiornatore {
        let (spenti, tentata) = (dati.join("aggiornamenti-spenti"), dati.join("aggiornamento-tentato"));
        let passo = match leggi_tentata(&tentata) {
            _ if !attivo => Passo::Assente,
            Some((v, volte)) if v > versione => Passo::NonRiuscito { perche: if volte < TENTATIVI { Perche::Installazione } else { Perche::Smesso } },
            _ => {
                let _ = fs::remove_file(&tentata);
                Passo::Fermo
            }
        };
        // Anche le copie che non si aggiornano: pure loro possono stare lavorando sui file.
        let aperta = fs::create_dir_all(dati).and_then(|()| File::options().create(true).truncate(false).write(true).open(dati.join("aperta"))).ok();
        if let Some(f) = &aperta {
            let _ = f.try_lock_shared();
        }
        let visto = Visto { versione: versione.to_string(), da_sola: !spenti.exists(), passo, controllato: None };
        Aggiornatore { spenti, tentata, aperta, visto: Mutex::new(visto), pronta: Mutex::default(), rinunce: AtomicU64::new(0), occupato: AtomicBool::new(false), riapri: AtomicBool::new(false), pagina: Mutex::default() }
    }

    /// Non ci sono altre Orbita aperte. Su Windows l'installatore le chiude tutte, anche quella che sta spostando dei file.
    ///
    /// Se è vero, finché questa non lascia il file le altre lo trovano occupato. Se non si può sapere, risponde di no.
    fn unica(&self) -> bool {
        let Some(f) = &self.aperta else { return false };
        // Il pezzo che si ha già impedirebbe di prenderlo tutto.
        let _ = f.unlock();
        let unica = f.try_lock().is_ok();
        if !unica {
            let _ = f.try_lock_shared();
        }
        unica
    }

    pub fn visto(&self) -> Visto {
        apri(&self.visto).clone()
    }

    /// La pagina vuole sapere come va, adesso e ogni volta che cambia.
    pub fn segui(&self, canale: Channel<Visto>) {
        let mut pagina = apri(&self.pagina);
        let _ = canale.send(self.visto());
        *pagina = Some(canale);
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
            if let (false, Passo::Pronta { nuova }) = (si, &v.passo) {
                v.passo = Passo::Trovata { nuova: nuova.clone() };
            }
        });
        Ok(())
    }

    /// Cerca una versione nuova e, se c'è, la scarica e ne controlla la firma. Non installa niente.
    ///
    /// A interruttore spento la scarica solo se qualcuno l'ha chiesto apposta: `voluta`.
    pub async fn cerca<R: Runtime>(&self, app: &AppHandle<R>, voluta: bool) {
        if self.visto().passo == Passo::Assente || self.occupato.swap(true, Relaxed) {
            return;
        }
        let prima = self.visto().passo;
        self.segna(|v| v.passo = Passo::Cerca);
        let esito = self.trova(app, voluta).await;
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

    async fn trova<R: Runtime>(&self, app: &AppHandle<R>, voluta: bool) -> Result<Passo, Perche> {
        let rinunce = self.rinunce.load(Relaxed);
        let rinunciato = || self.rinunce.load(Relaxed) != rinunce;
        // Prima di scaricare: senza permesso il sistema chiederebbe la password, e Orbita non la vuole.
        if !qui_si_puo() {
            return Err(Perche::Cartella);
        }
        let trovata = app.updater_builder().timeout(RISPOSTA).build().map_err(perche)?.check().await.map_err(perche)?;
        let ora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        self.segna(|v| v.controllato = Some(ora));
        let Some(mut nuova) = trovata else { return Ok(Passo::Fermo) };
        let (passo, trovata) = (Passo::Pronta { nuova: nuova.version.clone() }, Passo::Trovata { nuova: nuova.version.clone() });
        if apri(&self.pronta).as_ref().is_some_and(|(gia, _)| gia.version == nuova.version) {
            return Ok(passo);
        }
        if rinunciato() || !(voluta || self.visto().da_sola) {
            return Ok(trovata);
        }
        if !voluta && self.andate_male(&nuova.version) >= TENTATIVI {
            return Err(Perche::Smesso);
        }
        self.segna(|v| v.passo = Passo::Scarica { nuova: nuova.version.clone() });
        nuova.timeout = Some(SCARICO);
        // Finisce bene solo se la firma è la nostra ed è per questa versione.
        let pacchetto = nuova.download(|_, _| {}, || {}).await.map_err(perche)?;
        let mut pronta = apri(&self.pronta);
        if rinunciato() {
            return Ok(trovata);
        }
        *pronta = Some((nuova, pacchetto));
        Ok(passo)
    }

    /// Quante volte si è provato a installare proprio questa versione.
    fn andate_male(&self, versione: &str) -> u32 {
        leggi_tentata(&self.tentata).filter(|(v, _)| v.to_string() == versione).map_or(0, |(_, volte)| volte)
    }

    /// L'app si sta chiudendo. `fermo`: nessun lavoro sui file è rimasto a metà.
    ///
    /// Su Windows, se riesce, non torna: l'installatore parte e l'app esce.
    pub fn installa(&self, fermo: bool) {
        if fermo
            && !orbita_core::computer_in_spegnimento()
            && self.unica()
            && qui_si_puo()
            && let Some((nuova, pacchetto)) = apri(&self.pronta).take()
        {
            // Senza questo appunto non si saprebbe se è andata male: niente appunto, niente installazione.
            let volte = self.andate_male(&nuova.version) + 1;
            let esito = fs::write(&self.tentata, format!("{} {volte}", nuova.version)).map_err(Error::from).and_then(|()| nuova.restart_after_install(self.riapri.load(Relaxed)).install(pacchetto));
            if let Err(e) = esito {
                sonda(format!("NON INSTALLATO {e}"));
                eprintln!("aggiornamento non installato: {e}");
            }
        }
        // Su Mac quella nuova può partire prima che questa sia uscita del tutto, e deve trovare il file libero.
        if let Some(f) = &self.aperta {
            let _ = f.unlock();
        }
    }

    /// Da qui in poi, chiudendo, l'app si riapre. Falso se non c'è niente da installare.
    pub fn riaprendo(&self) -> Result<bool, &'static str> {
        self.riapri.store(false, Relaxed);
        if apri(&self.pronta).is_none() {
            return Ok(false);
        }
        if !qui_si_puo() {
            return Err("Orbita non può scrivere nella cartella dove si trova: così non può aggiornarsi.");
        }
        if !self.unica() {
            return Err("Orbita è aperta due volte, e l’altra potrebbe stare lavorando. Chiudi l’altra, poi riprova.");
        }
        self.riapri.store(true, Relaxed);
        Ok(true)
    }
}

fn perche(e: Error) -> Perche {
    eprintln!("aggiornamenti: {e}");
    match e {
        Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => Perche::Firma,
        _ => Perche::Rete,
    }
}

/// Solo nella sonda: lascia scritto cosa succede, e fa quello che farebbe una persona.
fn sonda(cosa: String) {
    use std::io::Write;
    let f = fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("orbita-sonda.log"));
    let _ = f.and_then(|mut f| writeln!(f, "{cosa}"));
}

/// Cerca da sola, poco dopo l'avvio e poi ogni sei ore. Nel frattempo dorme.
pub fn avvia(app: AppHandle) {
    thread::spawn(move || {
        let v = app.state::<Aggiornatore>().visto();
        sonda(format!("PARTITA {} passo {:?} cestino {:?}", v.versione, v.passo, orbita_core::cestino_del_sistema().pronto().is_ok()));
        thread::sleep(DOPO_L_AVVIO);
        loop {
            let a = app.state::<Aggiornatore>();
            if a.visto().da_sola {
                block_on(a.cerca(&app, false));
                sonda(format!("CERCATO {:?}", a.visto().passo));
                match std::env::var("ORBITA_SONDA").as_deref() {
                    Ok("chiudi") => app.exit(0),
                    Ok("resta") => { thread::sleep(Duration::from_secs(40)); sonda("ESCO PER ULTIMA".into()); app.exit(0) }
                    Ok("riavvia") => {
                        let r = a.riaprendo();
                        sonda(format!("RIAPRENDO {r:?}"));
                        if r == Ok(true) { app.request_restart() } else { app.exit(0) }
                    }
                    _ => {}
                }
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
        github_che(versione, firma, pacchetto, |_| {})
    }

    /// Come `github`, ma prima di rispondere fa anche altro: `true` se gli chiedono il pacchetto, `false` se l'annuncio.
    fn github_che(versione: &str, firma: &str, pacchetto: &'static [u8], prima: impl Fn(bool) + Send + 'static) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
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
                let vuole_il_pacchetto = b[..n].starts_with(b"GET /pacchetto");
                prima(vuole_il_pacchetto);
                let corpo = if vuole_il_pacchetto {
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

    fn aperta(dati: &Path, versione: &str, attivo: bool) -> Aggiornatore {
        Aggiornatore::nuovo(dati, versione.parse().unwrap(), attivo)
    }

    fn dopo_aver_cercato(versione: &str, firma: &str, pacchetto: &'static [u8]) -> (Aggiornatore, tempfile::TempDir) {
        let d = tempfile::tempdir().unwrap();
        let a = aperta(d.path(), "0.3.0", true);
        block_on(a.cerca(app(&github(versione, firma, pacchetto).0).handle(), false));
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
            assert_eq!(a.riaprendo(), Ok(false), "{cosa}");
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
        let a = aperta(d.path(), "0.3.0", true);
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        let app_ = app(&dove);
        block_on(a.cerca(app_.handle(), false));
        block_on(a.cerca(app_.handle(), false));
        assert_eq!(scaricati.load(Relaxed), 1);
        let senza_rete = app("http://127.0.0.1:1/latest.json");
        block_on(a.cerca(senza_rete.handle(), false));
        assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
        // Chi non ha niente di pronto, invece, lo viene a sapere.
        let b = aperta(d.path(), "0.3.0", true);
        block_on(b.cerca(senza_rete.handle(), false));
        assert_eq!(b.visto().passo, Passo::NonRiuscito { perche: Perche::Rete });
        assert_eq!(b.visto().controllato, None);
    }

    #[test]
    fn chi_dice_no_non_si_ritrova_una_versione_nuova() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        a.da_sola(false).unwrap();
        assert!(apri(&a.pronta).is_none());
        // E non si dice che questa è la più nuova: non è vero.
        assert_eq!(a.visto().passo, Passo::Trovata { nuova: "9.0.0".into() });
        // La scelta vale anche alla prossima apertura, finché non si cambia idea.
        assert!(!aperta(d.path(), "0.3.0", true).visto().da_sola);
        a.da_sola(false).unwrap();
        a.da_sola(true).unwrap();
        a.da_sola(true).unwrap();
        assert!(aperta(d.path(), "0.3.0", true).visto().da_sola);
    }

    #[test]
    fn dire_no_mentre_controlla_o_mentre_scarica_vale_lo_stesso() {
        for mentre_scarica in [false, true] {
            // Anche se a cercare è stata una persona, con il pulsante.
            for voluta in [false, true] {
                let d = tempfile::tempdir().unwrap();
                let a = std::sync::Arc::new(aperta(d.path(), "0.3.0", true));
                let di_la = a.clone();
                let (dove, scaricati) = github_che("9.0.0", BUONA, PACCHETTO, move |pacchetto| if pacchetto == mentre_scarica { di_la.da_sola(false).unwrap() });
                block_on(a.cerca(app(&dove).handle(), voluta));
                assert_eq!(scaricati.load(Relaxed), usize::from(mentre_scarica));
                assert!(apri(&a.pronta).is_none());
                assert_eq!(a.visto().passo, Passo::Trovata { nuova: "9.0.0".into() });
            }
        }
    }

    #[test]
    fn da_spenta_controlla_senza_scaricare_se_non_glielo_si_chiede() {
        let d = tempfile::tempdir().unwrap();
        let a = aperta(d.path(), "0.3.0", true);
        a.da_sola(false).unwrap();
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        let app_ = app(&dove);
        block_on(a.cerca(app_.handle(), false));
        assert_eq!((scaricati.load(Relaxed), a.visto().passo), (0, Passo::Trovata { nuova: "9.0.0".into() }));
        block_on(a.cerca(app_.handle(), true));
        assert_eq!((scaricati.load(Relaxed), a.visto().passo), (1, Passo::Pronta { nuova: "9.0.0".into() }));
    }

    #[test]
    fn se_un_lavoro_sui_file_e_a_meta_non_si_installa() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        a.installa(false);
        assert!(apri(&a.pronta).is_some());
        assert!(!d.path().join("aggiornamento-tentato").exists());
    }

    #[test]
    fn se_c_e_un_altra_orbita_aperta_non_si_installa() {
        let (a, d) = dopo_aver_cercato("9.0.0", BUONA, PACCHETTO);
        // L'installatore di Windows chiuderebbe anche l'altra, magari mentre sposta dei file. Vale anche se l'altra è una copia di prova.
        let altra = aperta(d.path(), "0.3.0", false);
        assert!(a.riaprendo().is_err());
        a.installa(true);
        assert!(apri(&a.pronta).is_some());
        assert!(!d.path().join("aggiornamento-tentato").exists());
        // Quella che se n'è andata non conta più: l'ultima che resta è unica, e chiuse tutte e due se ne può aprire un'altra.
        assert!(altra.unica());
        drop(altra);
        assert!(aperta(d.path(), "0.3.0", true).unica());
        assert_eq!(a.riaprendo(), Ok(true));
        assert!(!aperta(d.path(), "0.3.0", true).unica());
    }

    /// Il pacchetto di prova non è un'app: non si installa, su nessun sistema.
    fn chiudi(a: Aggiornatore) {
        #[cfg(not(windows))]
        a.installa(true);
        // Qui l'installatore non partirebbe, e uscirebbe il programma delle prove.
        #[cfg(windows)]
        if apri(&a.pronta).is_some() {
            fs::write(&a.tentata, format!("9.0.0 {}", a.andate_male("9.0.0") + 1)).unwrap();
        }
    }

    #[test]
    fn se_l_installazione_non_riesce_lo_dice_e_dopo_due_volte_smette() {
        let d = tempfile::tempdir().unwrap();
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        let app_ = app(&dove);
        let riaperta = || aperta(d.path(), "0.3.0", true);
        for (volta, poi) in [(1, Perche::Installazione), (2, Perche::Smesso)] {
            let a = riaperta();
            block_on(a.cerca(app_.handle(), false));
            assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
            assert_eq!(scaricati.load(Relaxed), volta);
            chiudi(a);
            assert_eq!(riaperta().visto().passo, Passo::NonRiuscito { perche: poi });
        }
        // Da sola non la riscarica, e il controllo automatico non copre il messaggio.
        let a = riaperta();
        block_on(a.cerca(app_.handle(), false));
        assert_eq!((scaricati.load(Relaxed), a.visto().passo), (2, Passo::NonRiuscito { perche: Perche::Smesso }));
        // Se glielo si chiede, sì.
        block_on(a.cerca(app_.handle(), true));
        assert_eq!((scaricati.load(Relaxed), a.visto().passo), (3, Passo::Pronta { nuova: "9.0.0".into() }));
        // Una versione ancora più nuova ricomincia da capo.
        fs::write(d.path().join("aggiornamento-tentato"), "8.0.0 2").unwrap();
        drop(a);
        let a = riaperta();
        block_on(a.cerca(app_.handle(), false));
        assert_eq!(a.visto().passo, Passo::Pronta { nuova: "9.0.0".into() });
        drop(a);
        // Riuscita, o installata a mano una ancora più nuova: non c'è più niente da dire.
        for v in ["8.0.0", "8.0.1"] {
            fs::write(d.path().join("aggiornamento-tentato"), "8.0.0 2").unwrap();
            assert_eq!(aperta(d.path(), v, true).visto().passo, Passo::Fermo);
            assert!(!d.path().join("aggiornamento-tentato").exists());
        }
    }

    #[test]
    fn una_copia_senza_chiave_non_usa_la_rete() {
        assert!(!ha_la_chiave(&mock_context::<MockRuntime, _>(noop_assets())));
        let d = tempfile::tempdir().unwrap();
        let a = aperta(d.path(), "0.3.0", false);
        let (dove, scaricati) = github("9.0.0", BUONA, PACCHETTO);
        block_on(a.cerca(app(&dove).handle(), false));
        assert_eq!(a.visto(), Visto { versione: "0.3.0".into(), da_sola: true, passo: Passo::Assente, controllato: None });
        assert_eq!(scaricati.load(Relaxed), 0);
    }
}
