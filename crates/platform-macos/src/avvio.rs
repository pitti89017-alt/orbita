//! Quello che su un Mac parte da solo: le voci in `LaunchAgents` e `LaunchDaemons`. Gli «Elementi login» li ha il sistema.

use orbita_platform::{Origine, VoceAvvio};
#[cfg(unix)]
use orbita_platform::comando::{Guasto, Uscita};
#[cfg(unix)]
use std::io;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// Per etichetta, se la voce è accesa. `None`: nell'elenco c'è, ma non si capisce cosa ne dice.
pub type Stati = HashMap<String, Option<bool>>;

/// Quello che il file di una voce dice di sé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoAvvio {
    pub etichetta: String,
    pub programma: Option<PathBuf>,
    /// Il file la vuole spenta, se nessuno ha detto altro.
    pub spenta: bool,
}

/// Le cartelle delle voci. Quelle di macOS stanno sotto `/System` e non si guardano.
pub fn posti(personale: &Path) -> [(PathBuf, Origine); 3] {
    [
        (personale.join("Library/LaunchAgents"), Origine::Tua),
        (PathBuf::from("/Library/LaunchAgents"), Origine::DiTutti),
        (PathBuf::from("/Library/LaunchDaemons"), Origine::Sistema),
    ]
}

/// La prima app che si incontra lungo il percorso del programma.
pub fn app_del_programma(programma: &Path) -> Option<String> {
    // La radice e non «assoluto»: sono percorsi del Mac, e le prove girano anche su Windows, dove senza la lettera non lo sarebbero.
    if !programma.has_root() {
        return None;
    }
    programma.components().map(|c| Path::new(c.as_os_str())).find(|c| c.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))?.file_stem().map(|n| n.to_string_lossy().into_owned())
}

/// Quello che scrive `launchctl print-disabled`. macOS non promette questa forma: se non si riconosce tutta, non si sa niente.
pub fn stati(uscita: &str) -> Option<Stati> {
    let mut righe = uscita.lines().map(str::trim).skip_while(|r| *r != "disabled services = {");
    righe.next()?;
    let mut stati = Stati::new();
    for riga in righe {
        if riga == "}" {
            return Some(stati);
        }
        let (etichetta, detto) = riga.strip_prefix('"')?.rsplit_once("\" => ")?;
        // Le versioni vecchie scrivono se è spenta con vero o falso.
        let accesa = match detto {
            "disabled" | "true" => Some(false),
            "enabled" | "false" => Some(true),
            _ => None,
        };
        stati.insert(etichetta.to_string(), accesa);
    }
    None
}

/// Quello che è stato detto a parte vince sul file.
pub fn accesa(etichetta: &str, spenta_di_suo: bool, stati: Option<&Stati>) -> Option<bool> {
    stati?.get(etichetta).copied().unwrap_or(Some(!spenta_di_suo))
}

/// Un'etichetta che si può dare a `launchctl` senza che diventi altro, e che non è di Apple né di Orbita.
pub fn etichetta_sicura(etichetta: &str) -> bool {
    let e = etichetta.to_ascii_lowercase();
    !e.is_empty()
        && e.len() <= 200
        && !e.starts_with(['-', '.'])
        && e.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !e.starts_with("com.apple.")
        && !e.starts_with("com.orbita.")
}

/// Le parole per `launchctl`, che le riceve una per una, senza nessuna shell. `None`: con questa etichetta non si fa niente.
pub fn parole(etichetta: &str, utente: u32, accesa: bool) -> Option<[String; 2]> {
    etichetta_sicura(etichetta).then(|| [if accesa { "enable" } else { "disable" }.to_string(), format!("gui/{utente}/{etichetta}")])
}

/// Le voci delle cartelle, per etichetta. `utente` e `sistema` sono gli stati dei due ambiti di `launchctl`.
pub fn elenca(posti: &[(PathBuf, Origine)], leggi: &dyn Fn(&Path) -> Option<InfoAvvio>, utente: Option<&Stati>, sistema: Option<&Stati>) -> Vec<VoceAvvio> {
    let mut elenco = Vec::new();
    for (cartella, da) in posti {
        for via in std::fs::read_dir(cartella).into_iter().flatten().flatten().map(|v| v.path()) {
            if via.extension().is_none_or(|e| !e.eq_ignore_ascii_case("plist")) || !via.is_file() {
                continue;
            }
            let stati = if *da == Origine::Sistema { sistema } else { utente };
            let voce = match leggi(&via) {
                Some(i) => VoceAvvio {
                    app: i.programma.as_deref().and_then(app_del_programma),
                    accesa: accesa(&i.etichetta, i.spenta, stati),
                    spegnibile: *da == Origine::Tua && etichetta_sicura(&i.etichetta),
                    etichetta: i.etichetta,
                    da: *da,
                    via,
                },
                // Il file non si capisce: si vede col suo nome, e non si tocca.
                None => VoceAvvio { etichetta: via.file_stem().unwrap_or_default().to_string_lossy().into_owned(), da: *da, via, ..Default::default() },
            };
            elenco.push(voce);
        }
    }
    // Senza uno stato non c'è il tasto. E un'etichetta che compare anche altrove spegnerebbe anche quella.
    let mut quante = HashMap::<String, usize>::new();
    for v in &elenco {
        *quante.entry(v.etichetta.clone()).or_default() += 1;
    }
    for v in &mut elenco {
        v.spegnibile &= v.accesa.is_some() && quante[&v.etichetta] == 1;
    }
    elenco.sort_by_cached_key(|v| (v.etichetta.to_lowercase(), v.via.clone()));
    elenco
}

/// Com'è andato il comando. `TimedOut` vuol dire che non si sa: `launchctl` lento non viene fermato, e può ancora farlo.
#[cfg(unix)]
fn esito(risposta: Result<Uscita, Guasto>) -> io::Result<()> {
    match risposta {
        Ok(u) if u.codice == 0 => Ok(()),
        Ok(u) => Err(io::Error::other(String::from_utf8_lossy(&u.errori).trim().to_string())),
        Err(Guasto::Lento) => Err(io::ErrorKind::TimedOut.into()),
        Err(Guasto::Altro(e)) => Err(e),
        Err(Guasto::NonCe) => Err(io::ErrorKind::NotFound.into()),
    }
}

#[cfg(target_os = "macos")]
pub use di_macos::{apri_elementi_login, cambia, voci};

#[cfg(target_os = "macos")]
mod di_macos {
    use super::{InfoAvvio, Stati, elenca, parole, posti, stati};
    use crate::installate::{plist, plist_dice_si, programma_di};
    use objc2::{msg_send, runtime::AnyClass};
    use orbita_platform::{VoceAvvio, comando};
    use std::{io, path::Path, time::Duration};

    const LAUNCHCTL: &str = "/bin/launchctl";
    const PAZIENZA: Duration = Duration::from_secs(10);

    fn leggi(via: &Path) -> Option<InfoAvvio> {
        Some(InfoAvvio { etichetta: plist(via)?("Label")?, programma: programma_di(via), spenta: plist_dice_si(via, "Disabled") })
    }

    fn utente() -> u32 {
        // SAFETY: non prende niente e non può fallire.
        unsafe { libc::getuid() }
    }

    fn stati_di(ambito: &str) -> Option<Stati> {
        let u = comando::chiedi(Path::new(LAUNCHCTL), &["print-disabled", ambito], PAZIENZA).ok()?;
        (u.codice == 0).then(|| stati(&String::from_utf8_lossy(&u.testo))).flatten()
    }

    /// Le voci di questo Mac, con lo stato letto adesso.
    pub fn voci(personale: &Path) -> Vec<VoceAvvio> {
        elenca(&posti(personale), &leggi, stati_di(&format!("gui/{}", utente())).as_ref(), stati_di("system").as_ref())
    }

    /// Spegne o riaccende, dal prossimo accesso. Nessun file si tocca, e quello che è acceso adesso continua.
    pub fn cambia(etichetta: &str, accesa: bool) -> io::Result<()> {
        let parole = parole(etichetta, utente(), accesa).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "questa voce non si cambia da qui"))?;
        let parole: Vec<&str> = parole.iter().map(String::as_str).collect();
        super::esito(comando::ordina(Path::new(LAUNCHCTL), &parole, PAZIENZA))
    }

    #[link(name = "ServiceManagement", kind = "framework")]
    unsafe extern "C" {}

    /// La pagina «Elementi login» delle Impostazioni di sistema, dove ci sono le voci che da qui non si cambiano.
    pub fn apri_elementi_login() -> io::Result<()> {
        let classe = AnyClass::get(c"SMAppService").ok_or_else(|| io::Error::other("Questo Mac non ha quella pagina."))?;
        // SAFETY: un metodo di classe senza argomenti e senza risposta, che Apple documenta da macOS 13, il minimo di Orbita.
        let () = unsafe { msg_send![classe, openSystemSettingsLoginItems] };
        Ok(())
    }

    #[cfg(test)]
    mod prove {
        use super::*;
        use crate::avvio::accesa;
        use std::fs;

        #[test]
        fn legge_un_file_di_avvio() {
            let d = tempfile::tempdir().unwrap();
            let via = d.path().join("com.orbita.prova.plist");
            fs::write(&via, r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>Label</key><string>com.ditta.prova</string><key>Disabled</key><true/>
<key>ProgramArguments</key><array><string>/Applications/Prova.app/Contents/MacOS/a</string></array></dict></plist>"#).unwrap();
            let letto = leggi(&via).unwrap();
            assert_eq!((letto.etichetta.as_str(), letto.spenta), ("com.ditta.prova", true));
            assert_eq!(letto.programma.as_deref(), Some(Path::new("/Applications/Prova.app/Contents/MacOS/a")));
            fs::write(&via, "non è un plist").unwrap();
            assert_eq!(leggi(&via), None);
        }

        #[test]
        fn la_pagina_degli_elementi_login_si_trova() {
            // Aprirla davvero su una macchina senza nessuno davanti non dice niente: basta che il sistema la conosca.
            assert!(AnyClass::get(c"SMAppService").is_some());
        }

        /// Con il `launchctl` vero, e solo sulle macchine di GitHub: spegne un'etichetta finta, rilegge, riaccende.
        #[test]
        fn si_spegne_e_si_riaccende_davvero() {
            if std::env::var_os("ORBITA_CESTINO_VERO").is_none() {
                println!("saltata: serve ORBITA_CESTINO_VERO=1");
                return;
            }
            let etichetta = "com.ditta.orbita-prova-avvio";
            let gui = format!("gui/{}", utente());
            let letta = || accesa(etichetta, false, Some(&stati_di(&gui).expect("print-disabled non si capisce più")));
            println!("{}", String::from_utf8_lossy(&comando::chiedi(Path::new(LAUNCHCTL), &["print-disabled", &gui], PAZIENZA).unwrap().testo));
            cambia(etichetta, false).unwrap();
            let spenta = letta();
            cambia(etichetta, true).unwrap();
            assert_eq!((spenta, letta()), (Some(false), Some(true)));
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::fs;

    #[test]
    fn di_quale_app_e_una_voce() {
        let app = |p: &str| app_del_programma(Path::new(p));
        assert_eq!(app("/Applications/Prova.app/Contents/MacOS/aiuto").as_deref(), Some("Prova"));
        // Un aiutante dentro un'app è dell'app, non di sé stesso.
        assert_eq!(app("/Applications/Uno.app/Contents/Library/LoginItems/Due.app/Contents/MacOS/Due").as_deref(), Some("Uno"));
        assert_eq!(app("/Library/Application Support/Ditta/Aggiorna.APP/Contents/MacOS/x").as_deref(), Some("Aggiorna"));
        for senza in ["/usr/local/bin/redis-server", "Prova.app.plist", "/opt/x.appendice/y", ""] {
            assert_eq!(app(senza), None, "{senza}");
        }
    }

    #[test]
    fn uno_stato_che_non_capisco_resta_non_noto() {
        let uscita = "\tdisabled services = {\n\t\t\"com.ditta.spenta\" => disabled\n\t\t\"com.ditta.accesa\" => enabled\n\t\t\"com.ditta.vecchia\" => true\n\t\t\"com.ditta.vecchia2\" => false\n\t\t\"com.ditta.strana\" => forse\n\t}\n\tlogin item associations = {\n\t\t\"altro\" => boh\n\t}\n";
        let s = stati(uscita).unwrap();
        assert_eq!(s.len(), 5);
        assert_eq!(accesa("com.ditta.spenta", false, Some(&s)), Some(false));
        assert_eq!(accesa("com.ditta.accesa", true, Some(&s)), Some(true));
        assert_eq!(accesa("com.ditta.vecchia", false, Some(&s)), Some(false));
        assert_eq!(accesa("com.ditta.vecchia2", false, Some(&s)), Some(true));
        assert_eq!(accesa("com.ditta.strana", false, Some(&s)), None);
        // Chi non è nell'elenco fa quello che dice il suo file.
        assert_eq!(accesa("com.ditta.altra", false, Some(&s)), Some(true));
        assert_eq!(accesa("com.ditta.altra", true, Some(&s)), Some(false));
        // Se l'elenco non c'è, o non si capisce, non si sa niente di nessuno.
        assert_eq!(accesa("com.ditta.altra", false, None), None);
        for no in ["", "Could not print: 125", "disabled services = {\n\t\"a\" => disabled\n", "disabled services = {\n\tuna riga a caso\n}\n"] {
            assert_eq!(stati(no), None, "{no}");
        }
        assert_eq!(stati("disabled services = {\n}\n"), Some(HashMap::new()));
    }

    /// Voci finte: nel file c'è `etichetta|programma|spenta`.
    fn leggi(via: &Path) -> Option<InfoAvvio> {
        let testo = fs::read_to_string(via).ok()?;
        let mut pezzi = testo.split('|');
        let etichetta = pezzi.next()?.to_string();
        if etichetta.starts_with('<') {
            return None;
        }
        Some(InfoAvvio { etichetta, programma: pezzi.next().map(PathBuf::from), spenta: pezzi.next() == Some("spenta") })
    }

    #[test]
    fn l_elenco_mette_insieme_le_tre_cartelle() {
        let d = tempfile::tempdir().unwrap();
        let posti = posti(d.path()).map(|(_, da)| {
            let cartella = d.path().join(format!("{da:?}"));
            fs::create_dir_all(&cartella).unwrap();
            (cartella, da)
        });
        let scrivi = |i: usize, nome: &str, dentro: &str| {
            let via = posti[i].0.join(nome);
            fs::write(&via, dentro).unwrap();
            via
        };
        let mia = scrivi(0, "com.ditta.mia.plist", "com.ditta.mia|/Applications/Mia.app/Contents/MacOS/a");
        scrivi(0, "rotta.plist", "<non si capisce");
        scrivi(0, "appunti.txt", "com.ditta.no");
        scrivi(1, "com.ditta.tutti.plist", "com.ditta.tutti|/usr/local/bin/x|spenta");
        scrivi(2, "com.ditta.demone.plist", "com.ditta.demone|/usr/local/bin/y");

        let detti = HashMap::from([("com.ditta.mia".to_string(), Some(false))]);
        let elenco = elenca(&posti, &leggi, Some(&detti), None);
        let visto: Vec<_> = elenco.iter().map(|v| (v.etichetta.as_str(), v.app.as_deref(), v.da, v.accesa, v.spegnibile)).collect();
        assert_eq!(visto, [
            ("com.ditta.demone", None, Origine::Sistema, None, false),
            ("com.ditta.mia", Some("Mia"), Origine::Tua, Some(false), true),
            ("com.ditta.tutti", None, Origine::DiTutti, Some(false), false),
            // Il file che non si capisce c'è lo stesso, col suo nome, e non si tocca.
            ("rotta", None, Origine::Tua, None, false),
        ]);
        assert_eq!(elenco[1].via, mia);
    }

    fn voce(etichetta: &str, da: Origine) -> VoceAvvio {
        VoceAvvio { etichetta: etichetta.into(), da, accesa: Some(true), spegnibile: true, ..Default::default() }
    }

    #[test]
    fn le_voci_di_sistema_non_si_spengono_da_qui() {
        // Anche se qualcuno le segnasse spegnibili: conta di chi sono.
        for da in [Origine::DiTutti, Origine::Sistema] {
            assert!(!voce("com.ditta.x", da).si_cambia(), "{da:?}");
        }
        assert!(!VoceAvvio { spegnibile: false, ..voce("com.ditta.x", Origine::Tua) }.si_cambia());
        assert!(voce("com.ditta.x", Origine::Tua).si_cambia());
    }

    #[cfg(unix)]
    #[test]
    fn un_launchctl_lento_non_e_un_rifiuto() {
        use orbita_platform::comando::{Guasto, Uscita};
        let tipo = |r| esito(r).unwrap_err().kind();
        assert_eq!(tipo(Err(Guasto::Lento)), std::io::ErrorKind::TimedOut);
        let rifiuto = Uscita { codice: 1, testo: Vec::new(), errori: b"Operation not permitted\n".to_vec() };
        let errore = esito(Ok(rifiuto)).unwrap_err();
        assert_eq!((errore.kind(), errore.to_string().as_str()), (std::io::ErrorKind::Other, "Operation not permitted"));
        assert!(esito(Ok(Uscita { codice: 0, testo: Vec::new(), errori: Vec::new() })).is_ok());
    }

    #[test]
    fn il_nome_di_una_voce_non_diventa_un_comando() {
        for no in ["", "a/b", "../x", "x y", "-k", ".nascosta", "a;rm", "a\nb", "a$(b)", "com.apple.Finder", "COM.APPLE.x", "com.orbita.desktop", "è"] {
            assert_eq!(parole(no, 501, false), None, "{no:?}");
        }
        assert_eq!(parole(&"a".repeat(201), 501, false), None);
        assert_eq!(parole("com.ditta.x_2-b", 501, false), Some(["disable".to_string(), "gui/501/com.ditta.x_2-b".to_string()]));
        assert_eq!(parole("com.ditta.x", 0, true), Some(["enable".to_string(), "gui/0/com.ditta.x".to_string()]));
    }
}
