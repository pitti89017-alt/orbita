//! Come Orbita usa un programma del sistema: percorso assoluto, argomenti uno per uno, nessuna shell. I nomi non diventano mai comandi.

use std::{
    io::{self, Read},
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::{Receiver, channel},
    thread,
    time::{Duration, Instant},
};

/// Oltre, il resto della risposta si butta.
const TETTO: usize = 16 << 20;
/// Finito il programma, quanto si aspetta la fine di quello che ha scritto: può averne lasciato acceso un altro.
const CODA: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uscita {
    /// Quello del programma, o meno il numero del segnale che l'ha fermato.
    pub codice: i32,
    pub testo: Vec<u8>,
    pub errori: Vec<u8>,
}

#[derive(Debug)]
pub enum Guasto {
    NonCe,
    /// Non ha finito in tempo. Con [`chiedi`] è stato fermato, con [`ordina`] sta ancora lavorando.
    Lento,
    Altro(io::Error),
}

/// Per leggere: chi non risponde in tempo si ferma.
pub fn chiedi(programma: &Path, argomenti: &[&str], pazienza: Duration) -> Result<Uscita, Guasto> {
    lancia(programma, argomenti, pazienza, true)
}

/// Per cambiare qualcosa: non si interrompe mai a metà. Se è lento si smette di aspettarlo, e finisce da solo.
pub fn ordina(programma: &Path, argomenti: &[&str], pazienza: Duration) -> Result<Uscita, Guasto> {
    lancia(programma, argomenti, pazienza, false)
}

fn lancia(programma: &Path, argomenti: &[&str], pazienza: Duration, ferma: bool) -> Result<Uscita, Guasto> {
    if !programma.is_absolute() {
        return Err(Guasto::NonCe);
    }
    let mut comando = Command::new(programma);
    comando.args(argomenti).env_clear().env("LANG", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for nome in ["HOME", "TMPDIR"] {
        if let Some(valore) = std::env::var_os(nome) {
            comando.env(nome, valore);
        }
    }
    let mut figlio = comando.spawn().map_err(|e| if e.kind() == io::ErrorKind::NotFound { Guasto::NonCe } else { Guasto::Altro(e) })?;
    let testo = figlio.stdout.take().map(raccogli);
    let errori = figlio.stderr.take().map(raccogli);
    let inizio = Instant::now();
    let mut attesa = Duration::from_millis(1);
    let esito = loop {
        match figlio.try_wait() {
            Ok(Some(e)) => break e,
            Err(e) => return Err(Guasto::Altro(e)),
            Ok(None) if inizio.elapsed() < pazienza => {
                thread::sleep(attesa);
                attesa = (attesa * 2).min(Duration::from_millis(20));
            }
            Ok(None) => {
                if ferma {
                    let _ = figlio.kill();
                }
                // Qualcuno deve sapere che è finito, o il sistema se lo ricorda per sempre.
                thread::spawn(move || figlio.wait());
                return Err(Guasto::Lento);
            }
        }
    };
    let entro = Instant::now() + CODA;
    let tutto = |da: Option<Receiver<Vec<u8>>>| {
        let mut insieme = Vec::new();
        while let Some(pezzo) = da.as_ref().and_then(|da| da.recv_timeout(entro.saturating_duration_since(Instant::now())).ok()) {
            insieme.extend(pezzo);
        }
        insieme
    };
    Ok(Uscita { codice: esito.code().unwrap_or_else(|| -esito.signal().unwrap_or(1)), testo: tutto(testo), errori: tutto(errori) })
}

/// Legge fino in fondo anche quando non serve più a nessuno: con il tubo pieno, o chiuso, il programma si fermerebbe.
fn raccogli(mut da: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (manda, ricevi) = channel();
    thread::spawn(move || {
        let (mut pezzo, mut spazio) = (vec![0; 64 << 10], TETTO);
        loop {
            match da.read(&mut pezzo) {
                Ok(0) => break,
                Ok(n) => {
                    let buoni = n.min(spazio);
                    spazio -= buoni;
                    if buoni > 0 {
                        let _ = manda.send(pezzo[..buoni].to_vec());
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    });
    ricevi
}
