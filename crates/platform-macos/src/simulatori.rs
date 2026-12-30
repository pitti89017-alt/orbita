//! I simulatori di Xcode, e i sistemi che usano. Si leggono e si tolgono con `simctl`, il programma di Apple che sta dentro Xcode.
//!
//! Una cosa per volta, con il suo identificativo. Mai `all`, `unavailable` o `--notUsedSinceDays`: a scegliere sarebbe lui.

use orbita_platform::strumento::{Azione, Nota, Peso, Trovata, Uuid};
use serde_json::Value;

/// Quello che `simctl` racconta, messo in righe. Niente se una delle due risposte non si capisce.
pub fn capisci(simulatori: &[u8], sistemi: &[u8]) -> Option<Vec<Trovata>> {
    let simulatori: Value = serde_json::from_slice(simulatori).ok()?;
    let sistemi: Value = serde_json::from_slice(sistemi).ok()?;
    let per_sistema = simulatori["devices"].as_object()?;
    let tutti = || per_sistema.iter().flat_map(|(sistema, v)| v.as_array().into_iter().flatten().map(move |v| (sistema.as_str(), v)));
    let sistemi = sistemi.as_object()?;
    let pronto = |sistema: &str| sistemi.values().any(|v| v["runtimeIdentifier"] == sistema && v["state"] == "Ready");
    let mut voci: Vec<_> = tutti().filter_map(|(sistema, v)| simulatore(sistema, v, pronto(sistema))).collect();
    let acceso = |sistema: &str| tutti().any(|(s, v)| s == sistema && v["state"] != "Shutdown");
    voci.extend(sistemi.values().filter_map(|v| sistema_simulato(v, acceso)));
    let mut voci = distinti(voci);
    voci.sort_by_key(|v| (v.regola == "sistema-simulato", std::cmp::Reverse(v.peso.byte())));
    Some(voci)
}

/// A quelli con lo stesso nome si aggiunge quello che hanno di diverso: sbagliarsi vorrebbe dire togliere l'altro.
fn distinti(voci: Vec<(Trovata, String)>) -> Vec<Trovata> {
    let nomi: Vec<_> = voci.iter().map(|(t, _)| t.nome.clone()).collect();
    let doppio = |nome: &str| nomi.iter().filter(|n| *n == nome).count() > 1;
    voci.into_iter().map(|(t, di_suo)| if doppio(&t.nome) { Trovata { nome: format!("{} ({di_suo})", t.nome), ..t } } else { t }).collect()
}

/// Com'è fatto e quando si è acceso l'ultima volta: se cambia, dentro può esserci altro.
fn segno(v: &Value) -> String {
    format!("{} {}", v["name"], v["lastBootedAt"])
}

/// `pronto`: il suo sistema c'è.
fn simulatore(sistema: &str, v: &Value, pronto: bool) -> Option<(Trovata, String)> {
    let udid = Uuid::da(v["udid"].as_str()?)?;
    let spento = v["state"] == "Shutdown";
    let di_suo = udid.as_str()[..8].to_string();
    let trovata = Trovata {
        azione: spento.then_some(Azione::Simulatore(udid)),
        nota: (!spento).then_some(Nota::Acceso),
        regola: if v["isAvailable"] == false && !pronto { "simulatore-rotto" } else { "simulatore" },
        nome: format!("{}, {}", v["name"].as_str()?, nome_del_sistema(sistema)),
        quante: 1,
        peso: v["dataPathSize"].as_u64().map_or(Peso::NonSiSa, Peso::Esatto),
        quando: v["lastBootedAt"].as_str().and_then(secondi),
        segno: segno(v),
    };
    Some((trovata, di_suo))
}

/// Se ne va anche la sua cache, che `simctl` non conta: per questo il peso è «almeno».
fn sistema_simulato(v: &Value, acceso: impl Fn(&str) -> bool) -> Option<(Trovata, String)> {
    let (quale, id) = (v["runtimeIdentifier"].as_str()?, Uuid::da(v["identifier"].as_str()?)?);
    if v["deletable"] != true || v["state"] != "Ready" {
        return None;
    }
    let acceso = acceso(quale);
    let di_suo = v["build"].as_str().unwrap_or(&id.as_str()[..8]).to_string();
    let trovata = Trovata {
        azione: (!acceso).then_some(Azione::SistemaSimulato(id)),
        nota: acceso.then_some(Nota::Acceso),
        regola: "sistema-simulato",
        nome: nome_del_sistema(quale),
        quante: 1,
        peso: v["sizeBytes"].as_u64().map_or(Peso::NonSiSa, Peso::Almeno),
        quando: None,
        segno: String::new(),
    };
    Some((trovata, di_suo))
}

/// `com.apple.CoreSimulator.SimRuntime.iOS-26-5` è «iOS 26.5».
fn nome_del_sistema(lungo: &str) -> String {
    let corto = lungo.rsplit('.').next().unwrap_or(lungo);
    let (nome, versione) = corto.split_once('-').unwrap_or((corto, ""));
    format!("{} {}", if nome == "xrOS" { "visionOS" } else { nome }, versione.replace('-', ".")).trim_end().into()
}

/// `2026-11-02T09:30:05Z` in secondi dal 1970.
fn secondi(testo: &str) -> Option<i64> {
    let b = testo.as_bytes();
    let giusta = b.len() == 20 && b.iter().zip(b"0000-00-00T00:00:00Z").all(|(c, f)| if *f == b'0' { c.is_ascii_digit() } else { c == f });
    let n = |da: usize, a: usize| testo.get(da..a)?.parse::<i64>().ok();
    if !giusta {
        return None;
    }
    let (anno, mese, giorno) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    // Con l'anno che comincia a marzo il giorno in più cade in fondo.
    let (a, m) = if mese > 2 { (anno, mese - 3) } else { (anno - 1, mese + 9) };
    let giorni = a * 365 + a / 4 - a / 100 + a / 400 + (153 * m + 2) / 5 + giorno - 1 - 719_468;
    Some(giorni * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?)
}

#[cfg(target_os = "macos")]
pub use mac::Simulatori;

#[cfg(target_os = "macos")]
mod mac {
    use super::{capisci, segno};
    use orbita_platform::{
        comando::{Guasto, Uscita, chiedi, ordina},
        strumento::{Adesso, Azione, Lettura, Rifiutata, Strumento},
    };
    use serde_json::Value;
    use std::{
        path::{Path, PathBuf},
        time::Duration,
    };

    /// La prima volta `simctl` deve svegliare il servizio dei simulatori.
    const LETTURA: Duration = Duration::from_secs(60);
    const AZIONE: Duration = Duration::from_secs(5 * 60);

    pub struct Simulatori {
        /// La cartella degli strumenti. Manca se va chiesta al sistema.
        strumenti: Option<PathBuf>,
    }

    impl Simulatori {
        pub fn del_sistema() -> Simulatori {
            Simulatori { strumenti: None }
        }

        pub fn con(strumenti: PathBuf) -> Simulatori {
            Simulatori { strumenti: Some(strumenti) }
        }

        /// Il programma dentro Xcode, se c'è. Non si passa da `xcrun`: senza Xcode macOS proporrebbe di installare gli strumenti.
        fn simctl(&self) -> Option<PathBuf> {
            let strumenti = match &self.strumenti {
                Some(s) => s.clone(),
                None => {
                    let u = chiedi(Path::new("/usr/bin/xcode-select"), &["-p"], Duration::from_secs(5)).ok()?;
                    PathBuf::from(String::from_utf8(u.testo).ok().filter(|_| u.codice == 0)?.trim_end())
                }
            };
            Some(strumenti.join("usr/bin/simctl")).filter(|s| s.is_absolute() && s.is_file())
        }
    }

    impl Strumento for Simulatori {
        fn guarda(&self) -> Lettura {
            let Some(simctl) = self.simctl() else { return Lettura::NonCe };
            let leggi = |argomenti: &[&str]| match chiedi(&simctl, argomenti, LETTURA) {
                Ok(u) if u.codice == 0 => Ok(u.testo),
                Ok(u) => Err(Lettura::NonRisponde(parole(&u))),
                Err(_) => Err(Lettura::NonRisponde(String::new())),
            };
            let insieme = leggi(&["list", "-j", "devices"]).and_then(|s| Ok(capisci(&s, &leggi(&["runtime", "list", "-j"])?)));
            match insieme {
                Ok(voci) => voci.map_or(Lettura::NonRisponde(String::new()), Lettura::Fatta),
                Err(perche) => perche,
            }
        }

        fn adesso(&self, azione: &Azione) -> Adesso {
            // `simctl` può metterci: per le cose degli altri non si sveglia.
            if !matches!(azione, Azione::Simulatore(_) | Azione::SistemaSimulato(_)) {
                return Adesso::NonSiSa;
            }
            let Some(simctl) = self.simctl() else { return Adesso::NonSiSa };
            let leggi = |argomenti: &[&str]| chiedi(&simctl, argomenti, LETTURA).ok().filter(|u| u.codice == 0).and_then(|u| serde_json::from_slice::<Value>(&u.testo).ok());
            let simulatori = leggi(&["list", "-j", "devices"]);
            let Some(simulatori) = simulatori.as_ref().and_then(|v| v["devices"].as_object()) else { return Adesso::NonSiSa };
            match azione {
                Azione::Simulatore(udid) => match simulatori.values().filter_map(Value::as_array).flatten().find(|v| v["udid"] == udid.as_str()) {
                    None => Adesso::NonCePiu,
                    Some(v) if v["state"] == "Shutdown" => Adesso::CE(segno(v)),
                    Some(_) => Adesso::InUso,
                },
                Azione::SistemaSimulato(id) => {
                    let Some(Value::Object(sistemi)) = leggi(&["runtime", "list", "-j"]) else { return Adesso::NonSiSa };
                    match sistemi.values().find(|v| v["identifier"] == id.as_str()) {
                        None => Adesso::NonCePiu,
                        // Il comando finisce prima del lavoro: per un po' può restare in elenco come uno che se ne sta andando.
                        Some(v) if v["state"].as_str().is_some_and(|s| s.starts_with("Delet")) => Adesso::NonCePiu,
                        Some(v) => {
                            let suoi = v["runtimeIdentifier"].as_str().and_then(|r| simulatori.get(r)).and_then(Value::as_array);
                            if suoi.into_iter().flatten().any(|s| s["state"] != "Shutdown") { Adesso::InUso } else { Adesso::CE(String::new()) }
                        }
                    }
                }
                _ => Adesso::NonSiSa,
            }
        }

        fn fai(&self, azione: &Azione) -> Result<(), Rifiutata> {
            let simctl = self.simctl().ok_or(Rifiutata::Spento)?;
            let fatto = match azione {
                Azione::Simulatore(udid) => ordina(&simctl, &["delete", udid.as_str()], AZIONE),
                Azione::SistemaSimulato(id) => ordina(&simctl, &["runtime", "delete", id.as_str()], AZIONE),
                _ => return Err(Rifiutata::Altro(String::new())),
            };
            match fatto {
                Ok(u) if u.codice == 0 => Ok(()),
                Ok(u) => Err(match self.adesso(azione) {
                    Adesso::NonCePiu => Rifiutata::Sparita,
                    Adesso::InUso => Rifiutata::InUso,
                    _ => Rifiutata::Altro(parole(&u)),
                }),
                Err(Guasto::Lento) => Err(Rifiutata::Lento),
                Err(Guasto::NonCe) => Err(Rifiutata::Spento),
                Err(Guasto::Altro(e)) => Err(Rifiutata::Altro(e.to_string())),
            }
        }
    }

    /// Il motivo, detto da `simctl`: l'ultima riga è quella in chiaro.
    fn parole(u: &Uscita) -> String {
        String::from_utf8_lossy(&u.errori).lines().map(str::trim).rfind(|r| !r.is_empty()).unwrap_or_default().chars().take(300).collect()
    }
}
