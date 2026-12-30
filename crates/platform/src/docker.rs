//! Docker, chiesto a lui: parla con il suo socket su questo computer, mai con un altro. Non legge `DOCKER_HOST` e non lancia `docker`.
//!
//! Quello che usa è scritto in <https://github.com/moby/moby/tree/master/api/docs>.

use crate::strumento::{Adesso, Azione, Lettura, Motore, Nota, Peso, Rifiutata, Sha256, Strumento, Trovata};
use serde_json::Value;
use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{RecvTimeoutError, channel},
    thread,
    time::{Duration, Instant},
};

/// Le versioni dell'API di cui Orbita conosce le risposte: da Docker 25 in poi.
const LA_PIU_VECCHIA: u32 = 44;
const LA_PIU_NUOVA: u32 = 55;
/// Da questa l'elenco di quello che c'è ha un'altra forma.
const FORMA_NUOVA: u32 = 52;
/// Da questa ogni immagine dice da dove viene davvero.
const CON_L_ORIGINE: u32 = 53;

/// Oltre, la risposta non si legge.
const TETTO: usize = 32 << 20;
const SALUTO: Duration = Duration::from_secs(5);
/// Docker pesa i volumi uno per uno: con tanti file ci mette.
const ELENCO: Duration = Duration::from_secs(60);
/// Per sapere da dove vengono tutte le immagini, che si chiede una per una. Di quelle che restano si dice che non si sa.
const ORIGINI: Duration = Duration::from_secs(10);
const AZIONE: Duration = Duration::from_secs(10 * 60);

pub struct Docker {
    socket: Vec<PathBuf>,
    installato: bool,
    pazienza: Duration,
}

struct Risposta {
    codice: u16,
    api: Option<String>,
    corpo: Vec<u8>,
}

/// Un Docker che risponde, e la versione da parlare: la più nuova che conoscono tutti e due.
struct Vivo<'a> {
    socket: &'a Path,
    api: u32,
    chi: Motore,
}

impl Vivo<'_> {
    fn chiedi(&self, metodo: &'static str, via: &str, pazienza: Duration) -> Result<Risposta, Guasto> {
        parla(self.socket, metodo, &format!("/v1.{}{via}", self.api), pazienza)
    }
}

enum Guasto {
    Spento,
    Lento,
    Rotto(String),
}

impl Docker {
    /// Il primo di questi socket che risponde. `installato`: se non risponde nessuno, è solo spento.
    pub fn nuovo(socket: Vec<PathBuf>, installato: bool) -> Docker {
        Docker { socket, installato, pazienza: AZIONE }
    }

    /// Quanto si aspetta che finisca di togliere una cosa. Poi va avanti da solo.
    pub fn con_pazienza(self, pazienza: Duration) -> Docker {
        Docker { pazienza, ..self }
    }

    /// Il primo che risponde, o solo questo: se è chiuso non si va a chiedere a un altro.
    fn trova(&self, chi: Option<&Motore>) -> Result<Vivo<'_>, Guasto> {
        let mut guasto = Guasto::Spento;
        for socket in &self.socket {
            match saluta(socket) {
                Ok(v) if chi.is_none_or(|c| *c == v.chi) => return Ok(v),
                Ok(_) | Err(Guasto::Spento) => {}
                Err(g) if matches!(guasto, Guasto::Spento) => guasto = g,
                Err(_) => {}
            }
        }
        Err(guasto)
    }

    fn elenco(&self) -> Result<Vec<Trovata>, Guasto> {
        let docker = self.trova(None)?;
        let (api, chi) = (docker.api, &docker.chi);
        let tutto = contenuto(&docker.chiedi("GET", "/system/df?type=image&type=build-cache&type=container&type=volume&verbose=1", ELENCO)?)?;
        let parte = |nuova: &str, vecchia: &str| if api >= FORMA_NUOVA { &tutto[nuova]["Items"] } else { &tutto[vecchia] };
        if tutto.get(if api >= FORMA_NUOVA { "ImageUsage" } else { "Images" }).is_none() {
            return Err(Guasto::Rotto(String::new()));
        }
        let entro = Instant::now() + ORIGINI;
        let origine = |id: &Sha256| {
            let resta = entro.checked_duration_since(Instant::now())?;
            let r = docker.chiedi("GET", &format!("/images/{}/json", id.as_str()), resta.min(SALUTO)).ok()?;
            Some(!righe(&contenuto(&r).ok()?["Identity"]["Pull"]).is_empty())
        };
        let in_comune = righe(parte("BuildCacheUsage", "BuildCache")).iter().any(|v| v["Shared"] != false);
        let mut voci: Vec<_> = righe(parte("ImageUsage", "Images"))
            .iter()
            .filter_map(|i| {
                immagine(i, chi, in_comune, |id| match i.get("Descriptor") {
                    // Con il deposito nuovo ogni immagine ha un `RepoDigests`, anche quelle costruite qui: non dice niente.
                    Some(_) => api >= CON_L_ORIGINE && origine(id).unwrap_or(false),
                    None => !righe(&i["RepoDigests"]).is_empty(),
                })
            })
            .collect();
        voci.sort_by_key(|v| std::cmp::Reverse(v.peso.byte()));
        voci.extend(cache(parte("BuildCacheUsage", "BuildCache"), chi));
        let fermi: Vec<_> = righe(parte("ContainerUsage", "Containers")).iter().filter(|c| matches!(c["State"].as_str(), Some("created" | "exited" | "dead"))).collect();
        voci.extend(insieme("docker-contenitori", fermi.iter().map(|c| &c["SizeRw"])));
        voci.extend(insieme("docker-volumi", righe(parte("VolumeUsage", "Volumes")).iter().map(|v| &v["UsageData"]["Size"])));
        Ok(voci)
    }
}

impl Strumento for Docker {
    fn guarda(&self) -> Lettura {
        match self.elenco() {
            Ok(voci) => Lettura::Fatta(voci),
            Err(Guasto::Spento) if self.installato => Lettura::Spento,
            Err(Guasto::Spento) => Lettura::NonCe,
            Err(Guasto::Lento) => Lettura::NonRisponde(String::new()),
            Err(Guasto::Rotto(perche)) => Lettura::NonRisponde(perche),
        }
    }

    fn adesso(&self, azione: &Azione) -> Adesso {
        match azione {
            Azione::ImmagineDocker(id, chi) => match self.trova(Some(chi)).and_then(|d| d.chiedi("GET", &format!("/images/{}/json", id.as_str()), SALUTO)) {
                Ok(r) if r.codice == 404 => Adesso::NonCePiu,
                Ok(r) => contenuto(&r).map_or(Adesso::NonSiSa, |i| Adesso::CE(nomi(&i))),
                Err(_) => Adesso::NonSiSa,
            },
            Azione::CacheDocker(chi) => {
                let letta = self.trova(Some(chi)).and_then(|d| {
                    let tutto = contenuto(&d.chiedi("GET", "/system/df?type=build-cache&verbose=1", ELENCO)?)?;
                    let voci = if d.api >= FORMA_NUOVA { &tutto["BuildCacheUsage"]["Items"] } else { &tutto["BuildCache"] };
                    Ok(cache(voci, chi))
                });
                letta.map_or(Adesso::NonSiSa, |c| c.map_or(Adesso::NonCePiu, |c| Adesso::CE(c.segno)))
            }
            _ => Adesso::NonSiSa,
        }
    }

    fn fai(&self, azione: &Azione) -> Result<(), Rifiutata> {
        // Senza `force` è Docker stesso a rifiutare quello che serve a qualcuno, anche se la situazione è appena cambiata.
        let (chi, metodo, via) = match azione {
            Azione::ImmagineDocker(id, chi) => (chi, "DELETE", format!("/images/{}", id.as_str())),
            Azione::CacheDocker(chi) => (chi, "POST", "/build/prune".to_string()),
            _ => return Err(Rifiutata::Altro(String::new())),
        };
        match self.trova(Some(chi)).and_then(|d| d.chiedi(metodo, &via, self.pazienza)) {
            // Docker dice di sì anche quando non c'era niente da togliere.
            Ok(r) if r.codice == 200 && matches!(azione, Azione::CacheDocker(_)) && contenuto(&r).is_ok_and(|v| v["SpaceReclaimed"] == 0 && righe(&v["CachesDeleted"]).is_empty()) => Err(Rifiutata::Sparita),
            Ok(r) if r.codice == 200 => Ok(()),
            Ok(r) if r.codice == 404 => Err(Rifiutata::Sparita),
            Ok(r) => match parole(&r) {
                p if r.codice == 409 && p.contains("is being used by") => Err(Rifiutata::InUso),
                p if r.codice == 409 && p.contains("dependent child images") => Err(Rifiutata::Altro("altre immagini sono fatte a partire da questa.".into())),
                p if r.codice == 409 && p.contains("multiple repositories") => Err(Rifiutata::Altro("ha più nomi, e la toglie solo se forzato.".into())),
                p => Err(Rifiutata::Altro(p)),
            },
            Err(Guasto::Spento) => Err(Rifiutata::Spento),
            Err(Guasto::Lento) => Err(Rifiutata::Lento),
            Err(Guasto::Rotto(perche)) => Err(Rifiutata::Altro(perche)),
        }
    }
}

fn saluta(socket: &Path) -> Result<Vivo<'_>, Guasto> {
    let r = parla(socket, "GET", "/_ping", SALUTO)?;
    let api = match r.api.as_deref().and_then(|a| a.strip_prefix("1.")).and_then(|n| n.parse::<u32>().ok()) {
        Some(n) if n >= LA_PIU_VECCHIA => n.min(LA_PIU_NUOVA),
        Some(_) => return Err(Guasto::Rotto("Questa versione di Docker è troppo vecchia: aggiornalo.".into())),
        None => return Err(Guasto::Rotto(parole(&r))),
    };
    let info = contenuto(&parla(socket, "GET", &format!("/v1.{api}/info"), SALUTO)?)?;
    let chi = info["ID"].as_str().and_then(Motore::da).ok_or(Guasto::Rotto(String::new()))?;
    Ok(Vivo { socket, api, chi })
}

fn righe(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

/// Un'immagine che nessun contenitore usa. Se non si capisce fino in fondo, non c'è.
/// `in_comune`: la cache delle compilazioni ha pezzi che servono anche alle immagini. Toglierne una li lascia lì, e Docker non dice quanti sono i suoi.
fn immagine(i: &Value, chi: &Motore, in_comune: bool, si_riprende: impl Fn(&Sha256) -> bool) -> Option<Trovata> {
    let id = Sha256::da(i["Id"].as_str()?)?;
    if i["Containers"].as_i64()? != 0 {
        return None;
    }
    let segno = nomi(i);
    let solo_suo = i["Size"].as_u64().zip(i["SharedSize"].as_u64()).map(|(tutto, diviso)| tutto.saturating_sub(diviso));
    let regola = if si_riprende(&id) { "docker-immagine" } else { "docker-immagine-tua" };
    let piu_nomi = segno.contains(", ");
    let nome = if segno.is_empty() { format!("{}, {}", di_chi_era(i), &id.as_str()[7..19]) } else { segno.clone() };
    Some(Trovata {
        azione: (!piu_nomi).then(|| Azione::ImmagineDocker(id, chi.clone())),
        nota: piu_nomi.then_some(Nota::PiuNomi),
        regola,
        nome,
        quante: 1,
        peso: solo_suo.map_or(Peso::NonSiSa, if in_comune { Peso::AlMassimo } else { Peso::Almeno }),
        quando: i["Created"].as_i64().filter(|q| *q > 0),
        segno,
    })
}

/// I suoi nomi, sempre nello stesso ordine. Vuoto se non ne ha.
fn nomi(i: &Value) -> String {
    let mut nomi: Vec<_> = righe(&i["RepoTags"]).iter().filter_map(Value::as_str).filter(|n| !n.contains("<none>")).collect();
    nomi.sort_unstable();
    nomi.join(", ")
}

/// Quelle senza nome sono tante, e vanno distinte. Se una l'aveva, e l'ha presa una più nuova, almeno si sa di cosa era.
fn di_chi_era(i: &Value) -> &str {
    righe(&i["RepoDigests"]).iter().filter_map(|d| Some(d.as_str()?.split_once('@')?.0)).find(|n| !n.contains('<')).unwrap_or("Senza nome")
}

/// Quello che toglie `/build/prune` da solo: non la cache in uso, né quella che serve anche a un'immagine.
fn cache(voci: &Value, chi: &Motore) -> Option<Trovata> {
    let si_toglie = |v: &&Value| v["InUse"] == false && v["Shared"] == false && !matches!(v["Type"].as_str(), Some("internal" | "frontend"));
    let pesi: Vec<_> = righe(voci).iter().filter(si_toglie).filter_map(|v| v["Size"].as_u64()).collect();
    let peso = pesi.iter().fold(0u64, |a, b| a.saturating_add(*b));
    (peso > 0).then(|| Trovata { azione: Some(Azione::CacheDocker(chi.clone())), nota: None, regola: "docker-cache", nome: String::new(), quante: pesi.len() as u32, peso: Peso::Almeno(peso), quando: None, segno: String::new() })
}

/// Tante cose in una riga sola, che si vedono e basta. Se di una non si sa il peso, non si sa neanche il totale.
fn insieme<'a>(regola: &'static str, pesi: impl Iterator<Item = &'a Value>) -> Option<Trovata> {
    let pesi: Vec<_> = pesi.map(Value::as_u64).collect();
    let peso = pesi.iter().copied().try_fold(0u64, |a, b| Some(a.saturating_add(b?)));
    (!pesi.is_empty()).then(|| Trovata { azione: None, nota: None, regola, nome: String::new(), quante: pesi.len() as u32, peso: peso.map_or(Peso::NonSiSa, Peso::Esatto), quando: None, segno: String::new() })
}

fn contenuto(r: &Risposta) -> Result<Value, Guasto> {
    match serde_json::from_slice(&r.corpo) {
        Ok(v) if r.codice == 200 => Ok(v),
        _ => Err(Guasto::Rotto(parole(r))),
    }
}

/// Il motivo, detto da Docker.
fn parole(r: &Risposta) -> String {
    serde_json::from_slice::<Value>(&r.corpo).ok().and_then(|v| Some(v["message"].as_str()?.trim().chars().take(300).collect())).unwrap_or_default()
}

/// Una richiesta, una risposta. Se passa il tempo si smette di aspettare, ma la linea resta aperta: chiuderla fermerebbe Docker a metà.
fn parla(socket: &Path, metodo: &'static str, via: &str, pazienza: Duration) -> Result<Risposta, Guasto> {
    let (socket, richiesta) = (socket.to_path_buf(), format!("{metodo} {via} HTTP/1.0\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"));
    let (manda, ricevi) = channel();
    thread::spawn(move || {
        let fatto = apri(&socket).and_then(|mut linea| {
            linea.write_all(richiesta.as_bytes())?;
            leggi(&mut linea)
        });
        let _ = manda.send(fatto);
    });
    match ricevi.recv_timeout(pazienza) {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(e)) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused) => Err(Guasto::Spento),
        Ok(Err(e)) if e.kind() == io::ErrorKind::PermissionDenied => Err(Guasto::Rotto("Docker non lascia entrare questo utente.".into())),
        Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => Err(Guasto::Rotto(String::new())),
        Err(RecvTimeoutError::Timeout) => Err(Guasto::Lento),
    }
}

#[cfg(unix)]
fn apri(socket: &Path) -> io::Result<impl Read + Write> {
    std::os::unix::net::UnixStream::connect(socket)
}

/// Su Windows il socket è un «named pipe», che si apre come un file. Se è occupato si riprova.
#[cfg(windows)]
fn apri(socket: &Path) -> io::Result<impl Read + Write> {
    use std::os::windows::fs::OpenOptionsExt;
    const OCCUPATO: i32 = 231;
    /// `SECURITY_IDENTIFICATION`: a Docker spento un altro programma potrebbe prenderne il posto. Vedrebbe chi siamo, senza poter agire a nome nostro.
    const SOLO_CHI_SONO: u32 = 0x0001_0000;
    let mut volte = 0;
    loop {
        match std::fs::OpenOptions::new().read(true).write(true).security_qos_flags(SOLO_CHI_SONO).open(socket) {
            Err(e) if e.raw_os_error() == Some(OCCUPATO) && volte < 20 => {
                volte += 1;
                thread::sleep(Duration::from_millis(100));
            }
            altro => return altro,
        }
    }
}

fn leggi(linea: &mut impl Read) -> io::Result<Risposta> {
    let (mut dati, mut pezzo) = (Vec::new(), vec![0; 64 << 10]);
    loop {
        let n = match linea.read(&mut pezzo) {
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            // Su Windows un pipe chiuso dall'altra parte non è la fine, è un errore.
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => 0,
            Err(e) => return Err(e),
        };
        dati.extend(&pezzo[..n]);
        if let Some(r) = capisci(&dati, n == 0)? {
            return Ok(r);
        }
        if n == 0 || dati.len() > TETTO {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
}

/// La risposta, se c'è tutta. `finita`: non arriverà altro.
fn capisci(dati: &[u8], finita: bool) -> io::Result<Option<Risposta>> {
    let storta = || io::Error::from(io::ErrorKind::InvalidData);
    let Some(fine) = dati.windows(4).position(|w| w == b"\r\n\r\n") else { return Ok(None) };
    let testa = std::str::from_utf8(&dati[..fine]).map_err(|_| storta())?;
    let mut righe = testa.split("\r\n");
    let codice = righe.next().and_then(|r| r.strip_prefix("HTTP/1.")?.split(' ').nth(1)?.parse().ok()).ok_or_else(storta)?;
    let campo = |nome: &str| righe.clone().find_map(|r| r.split_once(':').filter(|(n, _)| n.eq_ignore_ascii_case(nome)).map(|(_, v)| v.trim()));
    let dopo = &dati[fine + 4..];
    let corpo = if campo("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        a_pezzi(dopo).map_err(|()| storta())?
    } else if let Some(lungo) = campo("content-length") {
        let lungo = lungo.parse::<usize>().map_err(|_| storta())?;
        dopo.get(..lungo).map(<[u8]>::to_vec)
    } else {
        finita.then(|| dopo.to_vec())
    };
    Ok(corpo.map(|corpo| Risposta { codice, api: campo("api-version").map(str::to_string), corpo }))
}

/// Ogni pezzo ha davanti la sua lunghezza. L'ultimo è lungo zero.
fn a_pezzi(mut dati: &[u8]) -> Result<Option<Vec<u8>>, ()> {
    let mut insieme = Vec::new();
    loop {
        let Some(fine) = dati.windows(2).position(|w| w == b"\r\n") else { return Ok(None) };
        let riga = std::str::from_utf8(&dati[..fine]).map_err(drop)?;
        let lungo = usize::from_str_radix(riga.split(';').next().unwrap_or("").trim(), 16).map_err(drop)?;
        if lungo == 0 {
            return Ok(Some(insieme));
        }
        if lungo > TETTO {
            return Err(());
        }
        let Some(pezzo) = dati.get(fine + 2..fine + 2 + lungo + 2) else { return Ok(None) };
        insieme.extend(&pezzo[..lungo]);
        dati = &dati[fine + 2 + lungo + 2..];
    }
}
