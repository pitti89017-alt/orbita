//! Il ritorno e l'eliminazione: si lavora solo su quello che nel Cestino ce l'ha messo Orbita, e solo se è ancora lui.
mod comune;
#[path = "comune/occupa.rs"]
mod occupa;

use comune::{
    Banco, CestinoDiProva, MB, Scena, adesso,
    computer::link,
    impronta, ora, progetto, regole_mac,
    prova::{Prova, cache},
};
use occupa::occupa;
use orbita_core::{
    Guasto,
    pulizia::{Adesso, Esito, Resta, Ritorno, Sistema, Stato, VoceTornata, chi_c_e, elimina, rimetti},
};
use orbita_platform::{Cestino, IdFile, Rifiuto};
use std::{
    cell::Cell,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
};

/// Sposta tutto quello che si chiede e controlla che sia andato.
fn sposta(p: &mut Prova, scelti: &[&str]) -> u64 {
    let r = p.esegui(p.s.piano(scelti));
    assert!(r.voci.iter().all(|v| v.esito == Esito::NelCestino), "{r:?}");
    r.operazione.unwrap()
}

fn torna(p: &mut Prova, operazione: u64) -> Vec<Ritorno> {
    esiti(&rimetti(operazione, &p.cestino, &mut p.registro, &p.controllo, 9, &|_| ()).unwrap())
}

fn butta(p: &mut Prova, operazione: u64) -> Vec<Ritorno> {
    esiti(&elimina(operazione, &p.cestino, &mut p.registro, &p.controllo, 9, &|| None, &|_| ()).unwrap().voci)
}

fn esiti(v: &[VoceTornata]) -> Vec<Ritorno> {
    v.iter().map(|v| v.esito).collect()
}

/// `nuova` deve esistere prima di togliere qualunque cosa: se no Linux può darle lo stesso numero, e sembrerebbe ancora lei.
/// Mac e Windows non lo fanno: su APFS un numero non si riusa mai, su NTFS ne fa parte un contatore.
fn al_posto_di(nuova: &Path, vecchia: &Path) {
    fs::remove_dir_all(vecchia).unwrap();
    fs::rename(nuova, vecchia).unwrap();
}

#[test]
fn rimettere_riporta_tutto_com_era() {
    let b = cache(&["Homebrew"]);
    progetto(&b, "sito");
    b.file("Documents/tesi.docx", MB);
    let mut p = Prova::nuova(b);
    let scelti = ["{cache}/Homebrew", "sito/node_modules", "Documents/tesi.docx"];
    let vie = scelti.map(|s| p.s.b.via(s));
    let casa = p.s.b.posti.personale.clone();
    let cosa_c_e = || impronta(&casa).into_iter().filter(|(_, (_, dati))| !dati.is_empty()).collect::<Vec<_>>();
    let (prima, ids) = (cosa_c_e(), vie.clone().map(|v| chi_c_e(&v).unwrap()));
    let op = sposta(&mut p, &scelti);
    assert!(vie.iter().all(|v| !v.exists()));

    assert_eq!(torna(&mut p, op), [Ritorno::Fatto; 3]);
    assert!(cosa_c_e() == prima && vie.map(|v| chi_c_e(&v).unwrap()) == ids);
    assert!(p.cestino.dentro().is_empty());
    assert_eq!(p.stati(), [Stato::Rimesso; 3]);
    assert!(p.nel_registro().iter().all(|v| v.dove.is_none()));
    // Una seconda volta non c'è più niente da fare, e nemmeno da eliminare.
    assert!(torna(&mut p, op).is_empty() && butta(&mut p, op).is_empty() && torna(&mut p, 99).is_empty());
    assert!(cosa_c_e() == prima);
}

#[test]
fn se_il_posto_e_occupato_resta_nel_cestino() {
    let b = cache(&["Homebrew", "com.una.app"]);
    b.file("Documents/tesi.docx", MB);
    let mut p = Prova::nuova(b);
    let op = sposta(&mut p, &["{cache}/Homebrew", "Documents/tesi.docx", "{cache}/com.una.app"]);
    // Homebrew si è rifatto la sua cache, e l'utente ha riscritto la tesi.
    p.s.b.file("{cache}/Homebrew/nuova", 9);
    p.s.b.file("Documents/tesi.docx", 77);
    let nel_cestino = impronta(&p.cestino.dove.join("Homebrew"));
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::Occupato), Ritorno::Resta(Resta::Occupato), Ritorno::Fatto]);
    assert_eq!(p.stati(), [Stato::NelCestino, Stato::NelCestino, Stato::Rimesso]);
    assert_eq!(fs::metadata(p.s.b.via("Documents/tesi.docx")).unwrap().len(), 77);
    assert!(impronta(&p.cestino.dove.join("Homebrew")) == nel_cestino && p.s.b.via("{cache}/Homebrew/nuova").exists());
    // Liberato il posto, si riprova e torna.
    fs::remove_file(p.s.b.via("Documents/tesi.docx")).unwrap();
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::Occupato), Ritorno::Fatto]);
    assert_eq!(fs::metadata(p.s.b.via("Documents/tesi.docx")).unwrap().len(), MB);
}

#[test]
fn se_la_cartella_non_c_e_piu_si_dice() {
    let b = cache(&[]);
    for f in ["viaggio/1.mov", "vacanze/2.mov"] {
        b.file(&format!("Documents/{f}"), MB);
    }
    b.file("Altrove/x", 9);
    let mut p = Prova::nuova(b);
    let op = sposta(&mut p, &["Documents/viaggio/1.mov", "Documents/vacanze/2.mov"]);
    fs::remove_dir(p.s.b.via("Documents/viaggio")).unwrap();
    // Questa c'è, ma adesso porta altrove.
    fs::remove_dir(p.s.b.via("Documents/vacanze")).unwrap();
    link(&p.s.b.via("Documents/vacanze"), &p.s.b.via("Altrove"));
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::SenzaCartella); 2]);
    assert_eq!(p.stati(), [Stato::NelCestino; 2]);
    assert!(!p.s.b.via("Documents/viaggio").exists() && !p.s.b.via("Altrove/2.mov").exists());
    assert_eq!(p.cestino.dentro().len(), 2);
}

#[test]
fn svuotato_a_mano_non_e_un_errore() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre", "quattro"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due", "{cache}/tre", "{cache}/quattro"]);
    let nel = |n: &str| p.cestino.dove.join(n);
    p.s.b.file("Documents/due/dell'utente", 9);
    fs::remove_dir_all(nel("una")).unwrap();
    // Tolta, e poi l'utente ci ha buttato un'altra cosa con lo stesso nome.
    al_posto_di(&p.s.b.via("Documents/due"), &nel("due"));
    // Rimessa a posto dal Finder.
    fs::rename(nel("tre"), p.s.b.via("{cache}/tre")).unwrap();
    let svuotato = Ritorno::Resta(Resta::Svuotato);
    assert_eq!(torna(&mut p, op), [svuotato, svuotato, Ritorno::Fatto, Ritorno::Fatto]);
    assert_eq!(p.stati(), [Stato::Svuotato, Stato::Svuotato, Stato::Rimesso, Stato::Rimesso]);
    assert!(p.cestino.dove.join("due/dell'utente").exists() && !p.s.b.via("{cache}/due").exists());
    assert!(p.s.b.via("{cache}/tre/dentro/x").exists() && p.s.b.via("{cache}/quattro/dentro/x").exists());
}

#[test]
fn un_rifiuto_del_sistema_non_ferma_gli_altri() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due", "{cache}/tre"]);
    p.cestino.ferma = Box::new(|d| if d.ends_with("una") { Some(Rifiuto::InUso) } else if d.ends_with("due") { Some(Rifiuto::SenzaPermesso) } else { None });
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::InUso), Ritorno::Resta(Resta::SenzaPermesso), Ritorno::Fatto]);
    // Di una cartella può mancare già una parte: si può solo finire.
    assert_eq!(p.stati(), [Stato::Elimino, Stato::Elimino, Stato::Eliminato]);
}

#[test]
fn elimina_solo_quello_di_orbita() {
    let b = cache(&["Homebrew", "com.una.app", "altra"]);
    b.file("Documents/tesi.docx", MB);
    let mut p = Prova::nuova(b);
    // Quello che l'utente aveva già nel Cestino, anche con gli stessi nomi.
    let suo = |n: &str| p.cestino.dove.join(n);
    for n in ["Homebrew", "foto"] {
        fs::create_dir(suo(n)).unwrap();
        fs::write(suo(n).join("sua"), "dell'utente").unwrap();
    }
    fs::write(suo("tesi.docx"), "vecchia").unwrap();
    let del_utente = ["Homebrew", "foto"].map(suo);
    let guarda = || (del_utente.clone().map(|d| impronta(&d)), del_utente.clone().map(|d| chi_c_e(&d).unwrap()));
    let prima = guarda();

    let altra = sposta(&mut p, &["{cache}/altra"]);
    let op = sposta(&mut p, &["{cache}/Homebrew", "{cache}/com.una.app", "Documents/tesi.docx"]);
    // Una delle sue nel frattempo è un'altra cosa.
    let cambiata = p.cestino.dove.join("com.una.app");
    fs::write(p.s.b.via("Documents/nota"), "dell'utente").unwrap();
    al_posto_di(&p.s.b.via("Documents/nota"), &cambiata);

    assert_eq!(butta(&mut p, op), [Ritorno::Fatto, Ritorno::Resta(Resta::Svuotato), Ritorno::Fatto]);
    assert!(guarda() == prima && fs::read_to_string(p.cestino.dove.join("tesi.docx")).unwrap() == "vecchia");
    assert_eq!(fs::read_to_string(&cambiata).unwrap(), "dell'utente");
    // L'altra operazione è ancora lì.
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["Homebrew", "altra", "com.una.app", "foto", "tesi.docx"]);
    assert_eq!(torna(&mut p, altra), [Ritorno::Fatto]);
    assert!(torna(&mut p, op).is_empty(), "quello eliminato non torna");
}

/// Eliminare la prima può durare minuti: intanto l'utente usa il suo Cestino.
#[test]
fn scambiata_mentre_si_lavora_su_un_altra_non_si_tocca() {
    let mut p = Prova::nuova(cache(&["una", "due"]));
    p.s.b.file("Documents/due/dell'utente", 9);
    for torna_indietro in [true, false] {
        let op = sposta(&mut p, &["{cache}/una", "{cache}/due"]);
        let (sua, due) = (p.s.b.via("Documents/due"), p.cestino.dove.join("due"));
        p.cestino.ferma = Box::new(move |d| {
            if d.ends_with("una") {
                fs::rename(&due, due.with_file_name("due, tolta")).unwrap();
                fs::rename(&sua, &due).unwrap();
            }
            None
        });
        let esito = if torna_indietro { torna(&mut p, op) } else { butta(&mut p, op) };
        assert_eq!(esito, [Ritorno::Fatto, Ritorno::Resta(Resta::Svuotato)]);
        assert!(p.cestino.dove.join("due/dell'utente").exists() && !p.s.b.via("{cache}/due").exists());
        // Tutto come all'inizio, per il secondo giro.
        p.cestino.ferma = Box::new(|_| None);
        fs::rename(p.cestino.dove.join("due"), p.s.b.via("Documents/due")).unwrap();
        fs::rename(p.cestino.dove.join("due, tolta"), p.s.b.via("{cache}/due")).unwrap();
    }
}

/// Anche un registro scritto da altri non basta: conta chi c'è davvero in quel posto.
#[test]
fn quello_che_non_e_piu_nel_cestino_non_si_elimina() {
    let mut p = Prova::nuova(cache(&["una"]));
    let op = sposta(&mut p, &["{cache}/una"]);
    let fuori = p.s.b.via("Documents/rimessa a mano");
    fs::create_dir_all(fuori.parent().unwrap()).unwrap();
    fs::rename(p.cestino.dove.join("una"), &fuori).unwrap();
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::Svuotato)]);
    assert!(fuori.join("dentro/x").exists());
}

#[test]
fn un_eliminazione_interrotta_si_puo_solo_finire() {
    let mut p = Prova::nuova(cache(&["una"]));
    p.s.b.file("{cache}/una/dentro/y", 9);
    let op = {
        let v = p.s.piano(&["{cache}/una"]);
        p.esegui(v).operazione.unwrap()
    };
    // Il sistema si ferma dopo averne tolta metà.
    p.cestino.ferma = Box::new(|d| fs::remove_file(d.join("dentro/x")).ok().map(|()| Rifiuto::InUso));
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::InUso)]);
    assert_eq!(p.stati(), [Stato::Elimino]);
    // Rimetterla a posto a metà sarebbe peggio.
    assert!(torna(&mut p, op).is_empty() && !p.s.b.via("{cache}/una").exists());
    p.cestino.ferma = Box::new(|_| None);
    assert_eq!(butta(&mut p, op), [Ritorno::Fatto]);
    assert!(p.cestino.dentro().is_empty() && p.stati() == [Stato::Eliminato]);
}

/// Un file solo o c'è o non c'è: se il sistema non lo toglie, è ancora intero.
#[test]
fn un_file_che_non_si_elimina_si_puo_ancora_rimettere() {
    let b = cache(&[]);
    b.file("Documents/film.mov", MB);
    let mut p = Prova::nuova(b);
    let op = sposta(&mut p, &["Documents/film.mov"]);
    p.cestino.ferma = Box::new(|_| Some(Rifiuto::InUso));
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::InUso)]);
    assert_eq!(p.stati(), [Stato::NelCestino]);
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::InUso)]);
    p.cestino.ferma = Box::new(|_| None);
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto]);
}

/// Un altro disco collegato lì dentro dopo lo spostamento: non si è toccato niente, quindi si può ancora rimettere a posto.
#[test]
fn con_un_altro_disco_dentro_non_si_elimina() {
    let mut p = Prova::nuova(cache(&["una"]));
    let op = sposta(&mut p, &["{cache}/una"]);
    p.cestino.ferma = Box::new(|_| Some(Rifiuto::AltroDisco));
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::AltroDisco)]);
    assert_eq!(p.stati(), [Stato::NelCestino]);
    p.cestino.ferma = Box::new(|_| None);
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto]);
}

#[test]
fn senza_registro_non_si_elimina_niente() {
    let mut p = Prova::nuova(cache(&["una", "due"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due"]);
    let file = p.fuori().join("registro.db");
    let altro = occupa(&file);
    assert!(matches!(elimina(op, &p.cestino, &mut p.registro, &p.controllo, 9, &|| None, &|_| ()), Err(Guasto::Disco(_))));
    assert!(matches!(rimetti(op, &p.cestino, &mut p.registro, &p.controllo, 9, &|_| ()), Err(Guasto::Disco(_))));
    assert_eq!(p.cestino.dentro().len(), 2);
    drop(altro);
    // Si guasta dopo la prima: la seconda resta.
    let tenuto = Mutex::new(None);
    p.cestino.ferma = Box::new(move |_| {
        tenuto.lock().unwrap().get_or_insert_with(|| occupa(&file));
        None
    });
    assert_eq!(butta(&mut p, op), [Ritorno::Fatto, Ritorno::Resta(Resta::SenzaRegistro)]);
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["due"]);
    p.cestino.ferma = Box::new(|_| None);
    p.registro.riconcilia(&p.cestino, 10).unwrap();
    assert_eq!(p.stati(), [Stato::Eliminato, Stato::NelCestino]);
}

#[test]
fn se_il_registro_si_guasta_mentre_si_rimette_ci_si_ferma() {
    let mut p = Prova::nuova(cache(&["una", "due"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due"]);
    let (file, tenuto) = (p.fuori().join("registro.db"), Mutex::new(None));
    p.cestino.ferma = Box::new(move |_| {
        tenuto.lock().unwrap().get_or_insert_with(|| occupa(&file));
        None
    });
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto, Ritorno::Resta(Resta::SenzaRegistro)]);
    assert!(p.s.b.via("{cache}/una/dentro/x").exists() && p.cestino.dentro().len() == 1);
    // Appena si può scrivere, il registro dice il vero e si finisce.
    p.cestino.ferma = Box::new(|_| None);
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto; 2]);
    assert_eq!(p.stati(), [Stato::Rimesso; 2]);
}

#[test]
fn interrompere_lascia_il_resto_nel_cestino() {
    let mut p = Prova::nuova(cache(&["una", "due"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due"]);
    let c = p.controllo.clone();
    p.cestino.ferma = Box::new(move |_| {
        c.annulla();
        None
    });
    assert_eq!(butta(&mut p, op), [Ritorno::Fatto, Ritorno::Resta(Resta::Interrotto)]);
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::Interrotto)]);
    assert_eq!((p.stati(), p.cestino.dentro().len()), (vec![Stato::Eliminato, Stato::NelCestino], 1));
}

#[test]
fn lo_spazio_liberato_e_misurato() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre"]));
    let chiedi = |p: &mut Prova, scelta: &str, liberi: &dyn Fn() -> Option<u64>| {
        let op = sposta(p, &[scelta]);
        elimina(op, &p.cestino, &mut p.registro, &p.controllo, 9, liberi, &|_| ()).unwrap().liberati
    };
    // Il disco dice 700 in più: conta quello, non il peso della cartella. Ci mette un momento ad accorgersene.
    let volte = Cell::new(0);
    let lento = || {
        volte.set(volte.get() + 1);
        Some(if volte.get() < 4 { 1000 } else { 1700 })
    };
    assert_eq!(chiedi(&mut p, "{cache}/una", &lento), Some(700));
    // Intanto un altro programma ha riempito il disco: non si inventa un numero.
    let scende = Cell::new(5000);
    assert_eq!(chiedi(&mut p, "{cache}/due", &|| Some(scende.replace(scende.get() - 100))), Some(0));
    assert_eq!(chiedi(&mut p, "{cache}/tre", &|| None), None);
}

#[test]
fn si_dice_a_che_punto_si_e() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre"]));
    let op = sposta(&mut p, &["{cache}/una", "{cache}/due", "{cache}/tre"]);
    let fatte = Arc::new(AtomicUsize::new(0));
    rimetti(op, &p.cestino, &mut p.registro, &p.controllo, 9, &|n| assert_eq!(fatte.fetch_add(1, SeqCst) + 1, n)).unwrap();
    assert_eq!(fatte.load(SeqCst), 3);
}

/// Dice sempre di sì, ma non rimette a posto niente.
struct Bugiardo<'a>(&'a CestinoDiProva);

impl Cestino for Bugiardo<'_> {
    fn pronto(&self) -> Result<(), Rifiuto> {
        self.0.pronto()
    }
    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto> {
        self.0.sposta(via)
    }
    fn rimetti(&self, _: &Path, _: &Path) -> Result<(), Rifiuto> {
        Ok(())
    }
    fn elimina(&self, _: &Path) -> Result<(), Rifiuto> {
        Ok(())
    }
    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>> {
        self.0.chi(dove)
    }
    fn cerca(&self, id: IdFile, via: &Path) -> Option<PathBuf> {
        self.0.cerca(id, via)
    }
}

#[test]
fn un_si_del_sistema_si_controlla() {
    let mut p = Prova::nuova(cache(&["una"]));
    let op = sposta(&mut p, &["{cache}/una"]);
    let r = rimetti(op, &Bugiardo(&p.cestino), &mut p.registro, &p.controllo, 9, &|_| ()).unwrap();
    assert_eq!(esiti(&r), [Ritorno::Resta(Resta::NonRiuscito)]);
    assert_eq!(p.stati(), [Stato::NelCestino]);
    let e = elimina(op, &Bugiardo(&p.cestino), &mut p.registro, &p.controllo, 9, &|| None, &|_| ()).unwrap();
    assert_eq!(esiti(&e.voci), [Ritorno::Resta(Resta::NonRiuscito)]);
    assert_eq!(p.stati(), [Stato::Elimino], "nel Cestino c'è ancora");
}

#[test]
fn se_il_cestino_non_si_lascia_guardare_non_si_dice_che_e_vuoto() {
    let mut p = Prova::nuova(cache(&["una"]));
    let op = sposta(&mut p, &["{cache}/una"]);
    let chiuso = p.s.b.radice.join("chiuso");
    fs::rename(&p.cestino.dove, &chiuso).unwrap();
    assert_eq!(torna(&mut p, op), [Ritorno::Resta(Resta::SenzaPermesso)]);
    assert_eq!(butta(&mut p, op), [Ritorno::Resta(Resta::SenzaPermesso)]);
    fs::rename(&chiuso, &p.cestino.dove).unwrap();
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto]);
}

#[test]
fn un_progetto_rimesso_a_posto_non_sembra_usato_oggi() {
    let b = Banco::nuovo(Sistema::Macos);
    progetto(&b, "sito");
    b.file("sito/.next/cache", 2 * MB);
    b.invecchia("sito", 200);
    let mut p = Prova::con_scena(Scena::oggi(b));
    let data = |p: &Prova| p.s.b.via("sito").metadata().unwrap().modified().unwrap();
    let prima = data(&p);
    let oggi = || Adesso { quando: adesso(), ..ora(&[]) };
    let piano = p.s.con(&["sito/node_modules"], &oggi());
    let op = p.con(piano, &oggi).operazione.unwrap();
    // Anche quello che resta del progetto si deve poter togliere: la data l'ha cambiata Orbita.
    let proposti = |p: &Prova| p.s.b.nomi(&p.s.b.analizza(), &p.s.b.trova(&p.s.b.analizza(), regole_mac(), 0)).into_iter().collect::<Vec<_>>();
    assert_eq!(proposti(&p), ["Users/io/sito/.next"]);
    assert_eq!(torna(&mut p, op), [Ritorno::Fatto]);
    assert_eq!(proposti(&p), ["Users/io/sito/.next", "Users/io/sito/node_modules"]);
    assert_eq!(data(&p), prima);
}
