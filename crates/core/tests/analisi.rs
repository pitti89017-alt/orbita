use orbita_bench::{Ricetta, genera};
use orbita_core::{Controllo, Esito, Progresso, analizza};
use orbita_platform::{IdFile, Lettore, LettoreNormale, Tipo, Voce};
use std::{fs, io, path::Path, sync::atomic::Ordering::Relaxed, time::Duration};

fn scansiona(radice: &Path, thread: usize) -> Esito {
    analizza(radice, &LettoreNormale, thread, &Controllo::default(), &Progresso::default()).unwrap()
}

#[test]
fn i_totali_sono_quelli_della_cartella_generata() {
    let d = tempfile::tempdir().unwrap();
    let atteso = genera(d.path(), Ricetta { file: 800, seme: 3 }).unwrap();
    for thread in [1, 4] {
        let e = scansiona(d.path(), thread);
        assert_eq!(e.totale.cartelle, atteso.cartelle, "{thread} thread");
        assert_eq!(e.illeggibili, 0);
        assert!(!e.annullata);
        #[cfg(unix)]
        assert_eq!((e.totale.file, e.totale.logica), (atteso.file, atteso.logica), "{thread} thread");
    }
}

#[test]
fn le_parti_sommate_danno_il_totale() {
    let d = tempfile::tempdir().unwrap();
    genera(d.path(), Ricetta { file: 400, seme: 5 }).unwrap();
    fs::write(d.path().join("in cima.bin"), [0u8; 777]).unwrap();
    let e = scansiona(d.path(), 4);
    assert_eq!(e.parti.iter().map(|p| p.1.logica).sum::<u64>(), e.totale.logica);
    assert_eq!(e.parti.iter().map(|p| p.1.file).sum::<u64>(), e.totale.file);
}

#[cfg(unix)]
#[test]
fn un_hard_link_conta_una_volta_sola() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("altrove")).unwrap();
    fs::write(d.path().join("a"), [1u8; 10_000]).unwrap();
    fs::hard_link(d.path().join("a"), d.path().join("altrove/b")).unwrap();
    let e = scansiona(d.path(), 4);
    assert_eq!((e.totale.file, e.totale.logica), (1, 10_000));
}

#[cfg(unix)]
#[test]
fn un_collegamento_alla_cartella_madre_non_blocca() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("dentro")).unwrap();
    std::os::unix::fs::symlink(d.path(), d.path().join("dentro/giro")).unwrap();
    assert_eq!(scansiona(d.path(), 2).totale.cartelle, 1);
}

#[test]
fn percorsi_molto_lunghi() {
    let d = tempfile::tempdir().unwrap();
    let mut p = d.path().to_path_buf();
    for _ in 0..8 {
        p.push("cartella con un nome piuttosto lungo per superare i duecentosessanta caratteri");
    }
    fs::create_dir_all(&p).unwrap();
    fs::write(p.join("in fondo.txt"), "eccomi").unwrap();
    let e = scansiona(d.path(), 2);
    assert_eq!((e.totale.file, e.totale.logica, e.illeggibili), (1, 6, 0));
}

/// Un disco finto per i casi che un test non può creare in modo affidabile su ogni sistema.
struct Finto;
fn voce(nome: &str, tipo: Tipo, solo_cloud: bool) -> Voce {
    Voce { nome: nome.into(), tipo, logica: 100, occupata: 100, modificata: 0, id: None::<IdFile>, nomi: 1, solo_cloud, clone: None }
}
impl Lettore for Finto {
    fn nome(&self) -> &'static str { "finto" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        match c.file_name().and_then(|n| n.to_str()) {
            Some("radice") => {
                f(voce("vietata", Tipo::Cartella, false));
                f(voce("di un altro utente", Tipo::Cartella, false));
                f(voce("nel cloud", Tipo::Cartella, true));
                f(voce("foto.heic", Tipo::File, true));
                f(voce("mio.txt", Tipo::File, false));
                Ok(())
            }
            // Errore 1, EPERM: la risposta di macOS per i dati che protegge. Errore 13, EACCES: permessi normali.
            Some("vietata") => Err(io::Error::from_raw_os_error(1)),
            Some("di un altro utente") => Err(io::Error::from_raw_os_error(13)),
            altro => panic!("aperta {altro:?}: le cartelle nel cloud non si aprono"),
        }
    }
}

#[test]
fn cartelle_vietate_contate_e_cloud_mai_aperto() {
    let p = Progresso::default();
    let e = analizza(Path::new("/radice"), &Finto, 2, &Controllo::default(), &p).unwrap();
    assert_eq!(e.illeggibili, 2);
    assert_eq!(e.riservate, if cfg!(unix) { 1 } else { 0 }, "su Windows il numero 1 vuol dire altro");
    assert_eq!(e.totale.solo_cloud, 2);
    assert_eq!((e.totale.file, e.totale.cartelle), (2, 3));
}

#[test]
fn se_la_radice_non_si_legge_e_un_errore() {
    let c = Controllo::default();
    assert!(analizza(Path::new("/vietata"), &Finto, 2, &c, &Progresso::default()).is_err());
}

/// Una cartella dove una voce si rifiuta: le altre passano, e alla fine il lettore lo dice.
struct ConUnaVoceNegata;
impl Lettore for ConUnaVoceNegata {
    fn nome(&self) -> &'static str { "con una voce negata" }
    fn leggi(&self, _: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        f(voce("a.txt", Tipo::File, false));
        f(voce("b.txt", Tipo::File, false));
        Err(io::Error::from_raw_os_error(13))
    }
}

#[test]
fn una_voce_negata_nella_radice_non_ferma_la_scansione() {
    let e = analizza(Path::new("/radice"), &ConUnaVoceNegata, 2, &Controllo::default(), &Progresso::default()).unwrap();
    assert_eq!((e.totale.file, e.illeggibili, e.riservate), (2, 1, 0));
}

/// Due copie fatte dal Finder, una modificata dopo (codice diverso) e una copia su un altro disco.
struct ConCloni;
impl Lettore for ConCloni {
    fn nome(&self) -> &'static str { "con cloni" }
    fn leggi(&self, _: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        for (nome, volume, clone) in [("a", 1, 7), ("copia di a", 1, 7), ("modificata", 1, 8), ("altro disco", 2, 7)] {
            let id = Some(IdFile { volume, file: nome.len() as u128 });
            f(Voce { id, clone: Some(clone), ..voce(nome, Tipo::File, false) });
        }
        Ok(())
    }
}

#[test]
fn le_copie_che_dividono_lo_spazio_lo_occupano_una_volta() {
    let t = analizza(Path::new("/radice"), &ConCloni, 2, &Controllo::default(), &Progresso::default()).unwrap().totale;
    assert_eq!((t.file, t.logica, t.occupata, t.condivisa), (4, 400, 300, 100));
}

/// Un disco senza fine: serve a provare pausa e annulla.
struct Infinito;
impl Lettore for Infinito {
    fn nome(&self) -> &'static str { "infinito" }
    fn leggi(&self, _: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        std::thread::sleep(Duration::from_micros(200));
        f(voce("ancora", Tipo::Cartella, false));
        f(voce("x", Tipo::File, false));
        Ok(())
    }
}

#[test]
fn pausa_ferma_e_annulla_termina() {
    let (c, p) = (Controllo::default(), Progresso::default());
    std::thread::scope(|s| {
        let t = s.spawn(|| analizza(Path::new("/"), &Infinito, 3, &c, &p).unwrap());
        while p.file.load(Relaxed) < 20 { std::thread::sleep(Duration::from_millis(1)); }
        c.pausa(true);
        std::thread::sleep(Duration::from_millis(30));
        let fermo = p.file.load(Relaxed);
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(p.file.load(Relaxed), fermo, "in pausa non deve avanzare");
        c.pausa(false);
        while p.file.load(Relaxed) == fermo { std::thread::sleep(Duration::from_millis(1)); }
        c.pausa(true);
        c.annulla();
        assert!(t.join().unwrap().annullata);
    });
}

/// Diagnosi: quanto manca, sul disco vero, tra la somma dei file e quello che dichiara il sistema.
#[test]
#[ignore = "legge tutto il disco"]
fn quanto_manca_sul_disco_vero() {
    orbita_core::prepara().unwrap();
    let prima = orbita_core::disco_di_sistema().unwrap();
    let e = analizza(prima.da_leggere(), orbita_core::lettore_del_sistema(), orbita_core::lavoratori(), &Controllo::default(), &Progresso::default()).unwrap();
    let dopo = orbita_core::disco_di_sistema().unwrap();
    println!("DISCO capienza {} liberi {} usati {}", dopo.capienza, dopo.liberi, dopo.usati());
    for v in dopo.volumi() {
        println!("VOLUME {:?} {:?} {} usati {}", v.ruolo, v.punto, v.nome, v.usati);
    }
    println!("LETTI {:?} illeggibili {} riservate {} in {:?}", e.totale, e.illeggibili, e.riservate, e.durata);
    let dati = dopo.volumi()[0].usati as i64;
    println!("SCARTO sui dati {} su {dati}, cambiato durante l'analisi {}", dati - e.totale.occupata as i64, dopo.usati() as i64 - prima.usati() as i64);
}
