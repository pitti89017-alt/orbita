//! Docker, attraverso il suo socket. Le risposte in `risposte/` sono vere, di Docker 29.10 con il deposito nuovo e con quello vecchio.
#![cfg(unix)]

use orbita_platform::{
    docker::Docker,
    strumento::{Adesso, Azione, Lettura, Motore, Nota, Peso, Rifiutata, Sha256, Strumento, Trovata},
};
use std::{
    io::{Read, Write},
    os::unix::net::UnixListener,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

const NUOVO: &str = include_str!("risposte/docker-29.json");
const ORIGINI: &str = include_str!("risposte/docker-29-origini.json");
const API_VECCHIA: &str = include_str!("risposte/docker-29-api-vecchia.json");
const DEPOSITO_VECCHIO: &str = include_str!("risposte/docker-deposito-vecchio.json");

/// Un Docker finto: risponde quello che gli si dice, e si ricorda cosa gli è stato chiesto.
struct Finto {
    dove: tempfile::TempDir,
    chieste: Arc<Mutex<Vec<String>>>,
}

type Copione = dyn Fn(&str) -> Vec<u8> + Send + Sync;

fn intera(codice: u16, corpo: &str) -> Vec<u8> {
    format!("HTTP/1.0 {codice} Boh\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()).into_bytes()
}

fn ping(api: &str) -> Vec<u8> {
    format!("HTTP/1.0 200 OK\r\nApi-Version: {api}\r\nContent-Length: 2\r\n\r\nOK").into_bytes()
}

impl Finto {
    fn nuovo(copione: impl Fn(&str) -> Vec<u8> + Send + Sync + 'static) -> Finto {
        Finto::chiamato("uno", copione)
    }

    /// `chi`: il numero con cui si presenta.
    fn chiamato(chi: &'static str, copione: impl Fn(&str) -> Vec<u8> + Send + Sync + 'static) -> Finto {
        let dove = tempfile::tempdir().unwrap();
        let ascolta = UnixListener::bind(dove.path().join("d.sock")).unwrap();
        let chieste = Arc::new(Mutex::new(Vec::new()));
        let (segna, copione): (_, Arc<Copione>) = (chieste.clone(), Arc::new(copione));
        thread::spawn(move || {
            for c in ascolta.incoming() {
                let (mut c, segna, copione) = (c.unwrap(), segna.clone(), copione.clone());
                thread::spawn(move || {
                    let (mut testo, mut pezzo) = (Vec::new(), [0; 1024]);
                    while !testo.windows(4).any(|w| w == b"\r\n\r\n") {
                        let n = c.read(&mut pezzo).unwrap();
                        testo.extend(&pezzo[..n]);
                    }
                    let testo = String::from_utf8(testo).unwrap();
                    let riga = testo.lines().next().unwrap().rsplit_once(' ').unwrap().0.to_string();
                    segna.lock().unwrap().push(riga.clone());
                    let _ = c.write_all(&if riga.ends_with("/info") { intera(200, &format!(r#"{{"ID":"{chi}"}}"#)) } else { copione(&riga) });
                });
            }
        });
        Finto { dove, chieste }
    }

    fn docker(&self) -> Docker {
        Docker::nuovo(vec![self.dove.path().join("non-c-e.sock"), self.dove.path().join("d.sock")], true)
    }

    fn chieste(&self) -> Vec<String> {
        self.chieste.lock().unwrap().clone()
    }
}

/// Come risponde un Docker vero, con questa versione e queste risposte.
fn vero(api: &'static str, df: &'static str) -> Finto {
    Finto::nuovo(move |r| {
        if r == "GET /_ping" {
            return ping(api);
        }
        if r.contains("/system/df") {
            return intera(200, df);
        }
        let origini: Vec<serde_json::Value> = serde_json::from_str(ORIGINI).unwrap();
        match origini.iter().find(|o| r.contains(o["Id"].as_str().unwrap())) {
            Some(o) => intera(200, &o.to_string()),
            None => intera(404, r#"{"message":"No such image"}"#),
        }
    })
}

fn voci(d: &Docker) -> Vec<Trovata> {
    match d.guarda() {
        Lettura::Fatta(v) => v,
        altro => panic!("{altro:?}"),
    }
}

fn una<'a>(voci: &'a [Trovata], nome: &str) -> &'a Trovata {
    voci.iter().find(|v| v.nome == nome).unwrap_or_else(|| panic!("{nome} non c'è: {voci:#?}"))
}

fn motore(nome: &str) -> Motore {
    Motore::da(nome).unwrap()
}

fn immagine(cifra: &str) -> Azione {
    Azione::ImmagineDocker(Sha256::da(&format!("sha256:{}", cifra.repeat(64))).unwrap(), motore("uno"))
}

fn la_cache() -> Azione {
    Azione::CacheDocker(motore("uno"))
}

/// Un'immagine sola, come la dice l'elenco e come la dice da sola.
fn con_un_immagine(chi: &'static str, prima: &'static str, dopo: &'static str) -> Finto {
    let id = "a".repeat(64);
    Finto::chiamato(chi, move |r| match r {
        "GET /_ping" => ping("1.51"),
        r if r.contains("/system/df") => intera(200, &format!(r#"{{"Images":[{{"Id":"sha256:{id}","RepoTags":{prima},"Containers":0,"Size":9,"SharedSize":0}}]}}"#)),
        r if r.starts_with("GET ") => intera(200, &format!(r#"{{"RepoTags":{dopo}}}"#)),
        _ => intera(200, "[]"),
    })
}

#[test]
fn si_vede_quello_che_c_e_con_il_suo_peso() {
    let f = vero("1.57", NUOVO);
    let v = voci(&f.docker());
    let a = una(&v, "alpine:3.20");
    assert_eq!((a.regola, a.nota, a.peso, a.quando.is_some()), ("docker-immagine", None, Peso::AlMassimo(12_182_311), true));
    assert_eq!(a.azione.as_ref().unwrap().to_string(), "immagine-docker:sha256:d9e853e87e55526f6b2917df91a2115c36dd7c696a35be12163d44e6e2a4b6bc@uno");
    // È il numero che dice Docker stesso: `Reclaimable`.
    let cache = v.iter().find(|v| v.regola == "docker-cache").unwrap();
    assert_eq!((cache.azione.clone(), cache.peso), (Some(la_cache()), Peso::Almeno(6_017_024)));
}

// Misurato: un'immagine costruita qui da 60 MB ne ha liberati 30, perché l'altra metà la teneva la cache. Docker non dice quanto è in comune.
#[test]
fn se_la_cache_ha_pezzi_in_comune_il_peso_e_un_massimo() {
    let peso = |df: String| {
        let f = vero("1.57", Box::leak(df.into_boxed_str()));
        una(&voci(&f.docker()), "sola:latest").peso
    };
    let quanto = 24_016_780;
    assert_eq!(peso(NUOVO.into()), Peso::AlMassimo(quanto));
    let da_sola = NUOVO.replace("\"Shared\": true", "\"Shared\": false").replace("\"Shared\":true", "\"Shared\":false");
    assert_ne!(da_sola, NUOVO);
    assert_eq!(peso(da_sola), Peso::Almeno(quanto));
}

#[test]
fn immagine_costruita_qui_lo_dice() {
    // Con il deposito nuovo anche quelle costruite qui hanno un `RepoDigests`: crederci vorrebbe dire promettere una cosa falsa.
    assert!(NUOVO.contains("sola@sha256:"));
    let f = vero("1.57", NUOVO);
    assert_eq!(una(&voci(&f.docker()), "sola:latest").regola, "docker-immagine-tua");
    // Con il deposito vecchio invece il segno è buono.
    let f = vero("1.51", DEPOSITO_VECCHIO);
    let v = voci(&f.docker());
    assert_eq!((una(&v, "sola:latest").regola, una(&v, "alpine:3").regola), ("docker-immagine-tua", "docker-immagine"));
}

#[test]
fn se_l_origine_non_si_sa_non_si_promette_niente() {
    // Un Docker più vecchio, con il deposito nuovo: l'origine non la dice.
    let f = vero("1.51", API_VECCHIA);
    let v = voci(&f.docker());
    assert_eq!(una(&v, "alpine:3.20").regola, "docker-immagine-tua");
    assert!(f.chieste().iter().all(|r| !r.contains("/images/")), "{:?}", f.chieste());
}

#[test]
fn usata_da_un_contenitore_fermo_non_si_propone() {
    let f = vero("1.57", NUOVO);
    assert!(voci(&f.docker()).iter().all(|v| v.nome != "alpine:3"));
}

#[test]
fn con_piu_nomi_si_vede_e_basta() {
    let f = vero("1.57", NUOVO);
    let v = voci(&f.docker());
    let mia = una(&v, "mia:due, mia:latest");
    assert_eq!((mia.azione.clone(), mia.nota), (None, Some(Nota::PiuNomi)));
}

#[test]
fn senza_nome_si_vede_lo_stesso_e_si_distingue() {
    let f = vero("1.51", DEPOSITO_VECCHIO);
    assert!(una(&voci(&f.docker()), "Senza nome, 698b460d2ae0").azione.is_some());
    // Il nome l'ha preso una più nuova: resta scritto da dove veniva.
    let vecchia = DEPOSITO_VECCHIO.replace("\"alpine:3\"", "\"<none>:<none>\"");
    assert_ne!(vecchia, DEPOSITO_VECCHIO);
    let f = vero("1.51", Box::leak(vecchia.into_boxed_str()));
    una(&voci(&f.docker()), "alpine, 846446f1570e");
}

#[test]
fn se_intanto_cambia_nome_si_vede() {
    let segni = |prima, dopo| {
        let d = con_un_immagine("uno", prima, dopo);
        let v = voci(&d.docker()).remove(0);
        (Adesso::CE(v.segno), d.docker().adesso(&v.azione.unwrap_or_else(|| immagine("a"))))
    };
    for (prima, dopo) in [(r#"["vecchia:1"]"#, r#"["vecchia:1"]"#), ("null", "[]"), (r#"["<none>:<none>"]"#, "null"), (r#"["b:1","a:1"]"#, r#"["a:1","b:1"]"#)] {
        let (vista, adesso) = segni(prima, dopo);
        assert_eq!(vista, adesso, "{prima} {dopo}");
    }
    // Qualcuno le ha dato un nome per tenerla, o gliene ha aggiunto un altro.
    for (prima, dopo) in [(r#"["vecchia:1"]"#, r#"["da-tenere:prod"]"#), ("null", r#"["da-tenere:prod"]"#), (r#"["a:1"]"#, r#"["a:1","b:1"]"#)] {
        let (vista, adesso) = segni(prima, dopo);
        assert_ne!(vista, adesso, "{prima} {dopo}");
    }
}

#[test]
fn quello_visto_in_un_docker_non_si_chiede_a_un_altro() {
    let (primo, secondo) = (con_un_immagine("uno", r#"["a:1"]"#, r#"["a:1"]"#), con_un_immagine("due", r#"["b:1"]"#, r#"["b:1"]"#));
    let d = Docker::nuovo(vec![primo.dove.path().join("d.sock"), secondo.dove.path().join("d.sock")], true);
    let vista = una(&voci(&d), "a:1").azione.clone().unwrap();
    assert_eq!(d.adesso(&vista), Adesso::CE("a:1".into()));
    // Il primo si chiude: adesso risponde solo l'altro, che ha la stessa immagine.
    std::fs::remove_file(primo.dove.path().join("d.sock")).unwrap();
    for azione in [vista, la_cache()] {
        assert_eq!(d.adesso(&azione), Adesso::NonSiSa);
        assert_eq!(d.fai(&azione), Err(Rifiutata::Spento));
    }
    assert!(secondo.chieste().iter().all(|r| r == "GET /_ping" || r.ends_with("/info")), "{:?}", secondo.chieste());
    // Quello che c'è nell'altro si vede, ed è suo.
    assert!(una(&voci(&d), "b:1").azione.as_ref().unwrap().to_string().ends_with("@due"));
}

#[test]
fn volumi_e_contenitori_non_hanno_azione() {
    for (api, df) in [("1.57", NUOVO), ("1.51", API_VECCHIA)] {
        let v = voci(&vero(api, df).docker());
        for regola in ["docker-volumi", "docker-contenitori"] {
            let r = v.iter().find(|v| v.regola == regola).unwrap();
            assert_eq!((r.azione.clone(), r.quante), (None, 1), "{regola} {api}");
        }
    }
}

#[test]
fn si_parla_la_versione_che_docker_capisce() {
    let prima = |api: &'static str, df| {
        let f = vero(api, df);
        let _ = f.docker().guarda();
        f.chieste()[2].clone()
    };
    // La più nuova di cui Orbita conosce le risposte, anche se Docker ne ha una più nuova.
    assert!(prima("1.57", NUOVO).starts_with("GET /v1.55/system/df?"));
    assert!(prima("1.51", API_VECCHIA).starts_with("GET /v1.51/system/df?"));
    let f = vero("1.43", API_VECCHIA);
    assert!(matches!(f.docker().guarda(), Lettura::NonRisponde(_)));
    assert_eq!(f.chieste(), ["GET /_ping"]);
}

#[test]
fn spento_o_assente_non_sono_la_stessa_cosa() {
    let d = tempfile::tempdir().unwrap();
    let niente = || vec![d.path().join("d.sock")];
    assert_eq!(Docker::nuovo(niente(), true).guarda(), Lettura::Spento);
    assert_eq!(Docker::nuovo(niente(), false).guarda(), Lettura::NonCe);
    // Docker chiuso male lascia il suo socket, e nessuno risponde.
    drop(UnixListener::bind(d.path().join("d.sock")).unwrap());
    assert_eq!(Docker::nuovo(niente(), true).guarda(), Lettura::Spento);
    assert_eq!(Docker::nuovo(niente(), true).fai(&la_cache()), Err(Rifiutata::Spento));
    assert_eq!(Docker::nuovo(niente(), true).adesso(&la_cache()), Adesso::NonSiSa);
}

#[test]
fn risposta_a_meta_o_non_json_non_rompe() {
    let a_meta = intera(200, NUOVO)[..3000].to_vec();
    let casi: Vec<Vec<u8>> = vec![
        a_meta,
        intera(200, "<html>"),
        intera(200, "[]"),
        intera(200, r#"{"ImageUsage":{"Items":[{"Id":7,"Containers":"no"},{},null]},"BuildCacheUsage":3}"#),
        intera(500, r#"{"message":"rotto"}"#),
        b"ciao".to_vec(),
        Vec::new(),
        b"HTTP/1.0 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n".to_vec(),
        b"HTTP/1.0 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\nx".to_vec(),
        b"HTTP/1.0 200 OK\r\nContent-Length: 99999999999999999999\r\n\r\n{}".to_vec(),
    ];
    for caso in casi {
        let detto = String::from_utf8_lossy(&caso[..caso.len().min(90)]).into_owned();
        let f = Finto::nuovo(move |r| if r == "GET /_ping" { ping("1.57") } else { caso.clone() });
        match f.docker().guarda() {
            Lettura::NonRisponde(_) => {}
            Lettura::Fatta(v) => assert!(v.iter().all(|v| v.azione.is_none()), "{detto}: {v:?}"),
            altro => panic!("{detto}: {altro:?}"),
        }
    }
}

#[test]
fn un_id_falso_non_arriva_a_un_comando() {
    let df = r#"{"ImageUsage":{"Items":[{"Id":"sha256:../../containers/x?force=1","RepoTags":["a:1"],"Containers":0,"Size":5,"SharedSize":0}]}}"#;
    let f = Finto::nuovo(move |r| if r == "GET /_ping" { ping("1.57") } else { intera(200, df) });
    assert_eq!(f.docker().guarda(), Lettura::Fatta(vec![]));
    assert_eq!(f.chieste().len(), 3);
}

#[test]
fn si_capisce_anche_una_risposta_a_pezzi_con_la_linea_aperta() {
    let f = Finto::nuovo(|r| {
        if r == "GET /_ping" {
            return ping("1.57");
        }
        // Chi sta in mezzo, come Docker Desktop, può rispondere così anche a chi non l'ha chiesto.
        let (a, b) = NUOVO.split_at(1000);
        format!("HTTP/1.1 200 OK\r\ntransfer-encoding: Chunked\r\n\r\n{:x};nota=1\r\n{a}\r\n{:X}\r\n{b}\r\n0\r\n\r\n", a.len(), b.len()).into_bytes()
    });
    assert!(voci(&f.docker()).iter().any(|v| v.nome == "alpine:3.20"));
}

#[test]
fn toglie_solo_quello_e_non_forza_mai() {
    let f = Finto::nuovo(|r| if r == "GET /_ping" { ping("1.57") } else { intera(200, "[]") });
    assert_eq!(f.docker().fai(&immagine("a")), Ok(()));
    assert_eq!(f.docker().fai(&la_cache()), Ok(()));
    let cambiano: Vec<_> = f.chieste().into_iter().filter(|r| !r.starts_with("GET ")).collect();
    assert_eq!(cambiano, [format!("DELETE /v1.55/images/sha256:{}", "a".repeat(64)), "POST /v1.55/build/prune".to_string()]);
}

#[test]
fn ogni_rifiuto_di_docker_ha_il_suo_motivo() {
    let con = |codice, messaggio: &'static str| {
        let f = Finto::nuovo(move |r| if r == "GET /_ping" { ping("1.57") } else { intera(codice, &format!(r#"{{"message":"{messaggio}"}}"#)) });
        f.docker().fai(&immagine("a"))
    };
    assert_eq!(con(409, "conflict: unable to delete x (must be forced) - image is being used by stopped container y"), Err(Rifiutata::InUso));
    assert_eq!(con(409, "conflict: unable to delete x (cannot be forced) - image is being used by running container y"), Err(Rifiutata::InUso));
    assert_eq!(con(409, "conflict: unable to delete x (cannot be forced) - image has dependent child images"), Err(Rifiutata::Altro("altre immagini sono fatte a partire da questa.".into())));
    assert_eq!(con(409, "conflict: unable to delete x (must be forced) - image is referenced in multiple repositories"), Err(Rifiutata::Altro("ha più nomi, e la toglie solo se forzato.".into())));
    assert_eq!(con(409, "conflict: boh"), Err(Rifiutata::Altro("conflict: boh".into())));
    assert_eq!(con(404, "No such image: x"), Err(Rifiutata::Sparita));
    assert_eq!(con(500, "boh"), Err(Rifiutata::Altro("boh".into())));
    // Le azioni degli altri strumenti non sono le sue.
    let f = Finto::nuovo(|_| ping("1.57"));
    let altra = "simulatore:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131".parse().unwrap();
    assert!(matches!(f.docker().fai(&altra), Err(Rifiutata::Altro(_))));
    assert!(f.chieste().is_empty());
}

#[test]
fn se_nella_cache_non_c_era_niente_non_si_dice_tolta() {
    let con = |detto: &'static str| Finto::nuovo(move |r| if r == "GET /_ping" { ping("1.57") } else { intera(200, detto) }).docker().fai(&la_cache());
    assert_eq!(con(r#"{"CachesDeleted":null,"SpaceReclaimed":0}"#), Err(Rifiutata::Sparita));
    assert_eq!(con(r#"{"CachesDeleted":["x"],"SpaceReclaimed":0}"#), Ok(()));
    assert_eq!(con(r#"{"CachesDeleted":["x"],"SpaceReclaimed":7}"#), Ok(()));
}

#[test]
fn chi_non_finisce_in_tempo_non_viene_interrotto() {
    let finito = Arc::new(Mutex::new(false));
    let segna = finito.clone();
    let f = Finto::nuovo(move |r| {
        if r == "GET /_ping" {
            return ping("1.57");
        }
        thread::sleep(Duration::from_millis(500));
        *segna.lock().unwrap() = true;
        intera(200, "{}")
    });
    assert_eq!(f.docker().con_pazienza(Duration::from_millis(100)).fai(&la_cache()), Err(Rifiutata::Lento));
    thread::sleep(Duration::from_millis(800));
    assert!(*finito.lock().unwrap());
}

/// Con un Docker vero: solo sulle macchine usa e getta, con `ORBITA_STRUMENTI_VERI=1`. `ORBITA_DOCKER` dice dov'è il socket. I Mac di GitHub non hanno Docker.
#[cfg(target_os = "linux")]
#[test]
fn con_un_docker_vero() {
    if std::env::var_os("ORBITA_STRUMENTI_VERI").is_none() {
        return;
    }
    let socket = std::env::var_os("ORBITA_DOCKER").map_or_else(|| "/var/run/docker.sock".into(), std::path::PathBuf::from);
    let docker = |argomenti: &[&str], dentro: &[u8]| {
        let mut c = std::process::Command::new("docker")
            .env("DOCKER_HOST", format!("unix://{}", socket.display()))
            .args(argomenti)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(dentro).unwrap();
        let u = c.wait_with_output().unwrap();
        assert!(u.status.success(), "docker {argomenti:?}");
        String::from_utf8(u.stdout).unwrap().trim().to_string()
    };
    let costruisci = |nome: &str, seme: &str| {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("Dockerfile"), format!("FROM scratch\nCOPY peso /{seme}\nCMD [\"/x\"]\n")).unwrap();
        std::fs::write(d.path().join("peso"), seme.repeat(400_000)).unwrap();
        docker(&["build", "-q", "-t", nome, d.path().to_str().unwrap()], b"");
    };
    costruisci("orbita-prova:libera", "libera");
    costruisci("orbita-prova-usata:1", "usata");
    let contenitore = docker(&["create", "orbita-prova-usata:1"], b"");
    let volume = docker(&["volume", "create"], b"");
    let d = Docker::nuovo(vec![socket.clone()], true);
    let v = voci(&d);
    assert!(v.iter().all(|v| v.nome != "orbita-prova-usata:1"));
    let libera = una(&v, "orbita-prova:libera").clone();
    assert_eq!(libera.regola, "docker-immagine-tua");
    let azione = libera.azione.unwrap();
    assert_eq!(d.adesso(&azione), Adesso::CE(libera.segno.clone()));
    // Con un altro nome è la stessa immagine, ma non più quella che si è vista.
    docker(&["tag", "orbita-prova:libera", "da-tenere:prod"], b"");
    docker(&["rmi", "orbita-prova:libera"], b"");
    assert_eq!(d.adesso(&azione), Adesso::CE("da-tenere:prod".into()));
    assert_eq!(d.fai(&azione), Ok(()));
    assert_eq!(d.adesso(&azione), Adesso::NonCePiu);
    assert_eq!(d.fai(&azione), Err(Rifiutata::Sparita));
    // Quella usata, anche se qualcuno la chiede lo stesso.
    let chi = Motore::da(&docker(&["info", "-f", "{{.ID}}"], b"")).unwrap();
    let usata = Azione::ImmagineDocker(Sha256::da(&docker(&["image", "inspect", "-f", "{{.Id}}", "orbita-prova-usata:1"], b"")).unwrap(), chi.clone());
    assert_eq!(d.fai(&usata), Err(Rifiutata::InUso));
    assert_eq!(d.adesso(&usata), Adesso::CE("orbita-prova-usata:1".into()));
    let cache = Azione::CacheDocker(chi);
    assert_eq!(d.fai(&cache), Ok(()));
    assert_eq!(d.adesso(&cache), Adesso::NonCePiu);
    assert_eq!(d.fai(&cache), Err(Rifiutata::Sparita));
    assert!(voci(&d).iter().all(|v| v.regola != "docker-cache"));
    // Volume e contenitore sono ancora lì.
    assert_eq!(docker(&["volume", "inspect", "-f", "{{.Name}}", &volume], b""), volume);
    docker(&["rm", &contenitore], b"");
    docker(&["volume", "rm", &volume], b"");
    docker(&["rmi", "orbita-prova-usata:1"], b"");
}
