//! Quello che macOS sa dire dello spazio oltre ai numeri del disco.

/// Una riga per istantanea, dopo un'intestazione: `com.apple.TimeMachine.2026-12-01-101500.local`.
/// Si contano solo quelle di Time Machine: le altre sono del sistema.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn conta_istantanee(testo: &str) -> u32 {
    testo.lines().filter(|r| r.trim_start().starts_with("com.apple.TimeMachine.")).count() as u32
}

#[cfg(target_os = "macos")]
pub use mac::{cartelle_delle_app, dettagli};

#[cfg(target_os = "macos")]
mod mac {
    use super::conta_istantanee;
    use objc2_foundation::{
        NSNumber, NSSearchPathDirectory, NSSearchPathDomainMask, NSSearchPathForDirectoriesInDomains, NSString, NSURL,
        NSURLVolumeAvailableCapacityForImportantUsageKey,
    };
    use orbita_platform::{Dettagli, Disco};
    use std::{
        io::Read,
        path::PathBuf,
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    pub fn dettagli(disco: &Disco) -> Dettagli {
        Dettagli { istantanee: istantanee(), liberabili: disponibile(disco).map(|d| d.saturating_sub(disco.liberi)) }
    }

    /// Le applicazioni di tutti gli utenti: «/Applications».
    pub fn cartelle_delle_app() -> Vec<PathBuf> {
        let vie = NSSearchPathForDirectoriesInDomains(NSSearchPathDirectory::ApplicationDirectory, NSSearchPathDomainMask::LocalDomainMask, true);
        vie.iter().map(|v| v.to_string().into()).collect()
    }

    /// Comando fisso, senza nomi di file. Se non risponde in cinque secondi si fa senza.
    fn istantanee() -> Option<u32> {
        let mut figlio = Command::new("/usr/bin/tmutil")
            .args(["listlocalsnapshots", "/"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let inizio = Instant::now();
        let esito = loop {
            match figlio.try_wait().ok()? {
                Some(e) => break e,
                None if inizio.elapsed() > Duration::from_secs(5) => {
                    let _ = figlio.kill();
                    let _ = figlio.wait();
                    return None;
                }
                None => thread::sleep(Duration::from_millis(20)),
            }
        };
        let mut testo = String::new();
        figlio.stdout.take()?.read_to_string(&mut testo).ok()?;
        esito.success().then(|| conta_istantanee(&testo))
    }

    /// Lo spazio «disponibile» del Finder: comprende quello che macOS può liberare da solo.
    fn disponibile(disco: &Disco) -> Option<u64> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(disco.da_leggere().to_str()?));
        let mut valore = None;
        // SAFETY: la chiave è una costante di Foundation e il valore, come dice Apple, è un NSNumber: `downcast` lo controlla.
        unsafe { url.getResourceValue_forKey_error(&mut valore, NSURLVolumeAvailableCapacityForImportantUsageKey) }.ok()?;
        u64::try_from(valore?.downcast::<NSNumber>().ok()?.longLongValue()).ok()
    }
}

#[cfg(test)]
mod prove {
    use super::conta_istantanee;

    #[test]
    fn conta_solo_le_istantanee_di_time_machine() {
        // L'ultima è quella che macOS usa per i suoi aggiornamenti: c'è anche su un Mac senza Time Machine.
        let testo = "Snapshots for disk /:\ncom.apple.TimeMachine.2026-12-01-101500.local\ncom.apple.TimeMachine.2026-12-02-101500.local\ncom.apple.os.update-ABCDEF\n";
        assert_eq!(conta_istantanee(testo), 2);
        assert_eq!(conta_istantanee("Snapshots for disk /:\n"), 0);
        assert_eq!(conta_istantanee(""), 0);
    }
}
