//! L'esecuzione: si sposta solo quello che è stato scelto, solo se è ancora lui, e solo se il registro lo sa.
mod comune;

use comune::{
    Banco, CestinoDiProva, MB, Scena, TRA,
    computer::{FILE, computer, link, pericolosi},
    impronta, ora, progetto, vista,
};
use orbita_core::{
    Controllo, IdNodo, lettore_del_sistema,
    pulizia::{Adesso, Divieto, Esito, Identita, Motivo, Piano, Regola, Registro, Riepilogo, Salto, Sistema, Stato, VocePiano, VoceRegistro, chi_c_e, esegui},
};
use orbita_platform::{Lettore, Rifiuto, Tipo, Voce};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::SeqCst},
    },
};

/// Un computer di prova con il suo Cestino e il suo registro.
struct Prova {
    s: Scena,
    cestino: CestinoDiProva,
    registro: Registro,
    controllo: Arc<Controllo>,
}

impl Prova {
    fn nuova(b: Banco) -> Prova {
        // Fuori dall'analisi, come nella realtà il Cestino è fuori da quello che si può scegliere.
        let accanto = b.radice.join("..").canonicalize().unwrap().join(format!("{}-fuori", b.radice.file_name().unwrap().to_str().unwrap()));
        fs::create_dir_all(&accanto).unwrap();
        let accanto = orbita_core::pulizia::percorso_vero(&accanto).unwrap();
        Prova { s: Scena::nuova(b), cestino: CestinoDiProva::nuovo(accanto.join("Cestino")), registro: Registro::apri(&accanto.join("registro.db")).unwrap(), controllo: Arc::default() }
    }

    fn fuori(&self) -> &Path {
        self.cestino.dove.parent().unwrap()
    }

    fn esegui(&mut self, piano: Piano) -> Riepilogo {
        self.con(piano, &|| ora(&[]))
    }

    fn con(&mut self, piano: Piano, adesso: &dyn Fn() -> Adesso<'static>) -> Riepilogo {
        esegui(piano, &self.cestino, &mut self.registro, &self.s.protetti, adesso, &self.controllo, &|_| ())
    }

    fn nel_registro(&self) -> Vec<VoceRegistro> {
        self.registro.operazioni().unwrap().into_iter().flat_map(|o| o.voci).collect()
    }

    fn stati(&self) -> Vec<Stato> {
        self.nel_registro().iter().map(|v| v.stato).collect()
    }
}

impl Drop for Prova {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.fuori());
    }
}

fn esiti(r: &Riepilogo) -> Vec<Esito> {
    r.voci.iter().map(|v| v.esito.clone()).collect()
}

fn cache(nomi: &[&str]) -> Banco {
    let b = Banco::nuovo(Sistema::Macos);
    for n in nomi {
        b.file(&format!("{{cache}}/{n}/dentro/x"), MB);
    }
    b
}

const SALTATO: fn(Salto) -> Esito = Esito::Saltato;

#[test]
fn quello_che_si_sceglie_va_nel_cestino_intero_e_il_registro_lo_sa() {
    let b = cache(&["Homebrew"]);
    progetto(&b, "Progetti/sito");
    b.file("Documents/tesi.docx", MB);
    b.file("Documents/altra.docx", MB);
    let mut p = Prova::nuova(b);
    let scelti = ["{cache}/Homebrew", "Progetti/sito/node_modules", "Documents/tesi.docx"];
    let vie = scelti.map(|s| p.s.b.via(s));
    let prima = vie.clone().map(|v| if v.is_dir() { impronta(&v).into_values().collect::<Vec<_>>() } else { vec![] });
    let ids = vie.clone().map(|v| chi_c_e(&v).unwrap().unwrap());
    let piano = p.s.piano(&scelti);
    let atteso: Vec<_> = piano.voci.iter().map(|v| (v.peso, v.libera)).collect();

    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [const { Esito::NelCestino }; 3]);
    assert_eq!(r.voci.iter().map(|v| (v.peso, v.libera)).collect::<Vec<_>>(), atteso);
    assert!(vie.iter().all(|v| !v.exists()));
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["Homebrew", "node_modules", "tesi.docx"]);
    assert!(p.s.b.via("Documents/altra.docx").exists() && p.s.b.via("Progetti/sito/src/pagina.js").exists());

    let voci = p.nel_registro();
    assert_eq!(r.operazione, Some(p.registro.operazioni().unwrap()[0].numero));
    for (i, v) in voci.iter().enumerate() {
        assert_eq!((v.stato, &v.via, v.id, (v.peso, v.libera)), (Stato::NelCestino, &vie[i], ids[i], atteso[i]));
        let dove = v.dove.as_deref().unwrap();
        assert_eq!(chi_c_e(dove).unwrap(), Some(ids[i]));
        if dove.is_dir() {
            assert_eq!(impronta(dove).into_values().collect::<Vec<_>>(), prima[i]);
        }
    }
    assert_eq!(voci.iter().map(|v| v.regola.as_deref()).collect::<Vec<_>>(), [Some("homebrew"), Some("node-modules"), None]);
}

#[test]
fn quello_gia_saltato_nell_anteprima_non_si_tocca_e_non_si_scrive() {
    let mut p = Prova::nuova(cache(&["Google/Chrome/Default/Cache"]));
    let chrome = ora(&[("Google Chrome", "com.google.Chrome")]);
    let piano = p.s.con(&["{cache}/Google/Chrome/Default/Cache"], &chrome);
    // Chrome nel frattempo è stato chiuso, ma l'utente ha confermato un'anteprima che diceva di no.
    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [SALTATO(Salto::AppAperta("Google Chrome".into()))]);
    assert!(r.operazione.is_none() && p.registro.operazioni().unwrap().is_empty() && p.cestino.dentro().is_empty());
}

#[test]
fn un_app_aperta_dopo_l_anteprima_si_salta() {
    let mut p = Prova::nuova(cache(&["Google/Chrome/Default/Cache", "Homebrew"]));
    let piano = p.s.piano(&["{cache}/Google/Chrome/Default/Cache", "{cache}/Homebrew"]);
    let r = p.con(piano, &|| ora(&[("Google Chrome", "com.google.Chrome")]));
    assert_eq!(esiti(&r), [SALTATO(Salto::AppAperta("Google Chrome".into())), Esito::NelCestino]);
    let v = &p.nel_registro()[0];
    assert_eq!((v.stato, v.perche.clone()), (Stato::Saltato, Some(("app-aperta".into(), Some("Google Chrome".into())))));
}

/// Le app aperte si chiedono per ogni voce: spostarne una può durare, e intanto l'utente lavora.
#[test]
fn un_app_aperta_mentre_si_sposta_un_altra_voce_si_salta() {
    let mut p = Prova::nuova(cache(&["Homebrew", "Google/Chrome/Default/Cache"]));
    let piano = p.s.piano(&["{cache}/Homebrew", "{cache}/Google/Chrome/Default/Cache"]);
    let aperto = Arc::new(AtomicBool::new(false));
    let apri = aperto.clone();
    p.cestino.dopo = Box::new(move |_| apri.store(true, SeqCst));
    let r = p.con(piano, &|| if aperto.load(SeqCst) { ora(&[("Google Chrome", "com.google.Chrome")]) } else { ora(&[]) });
    assert_eq!(esiti(&r), [Esito::NelCestino, SALTATO(Salto::AppAperta("Google Chrome".into()))]);
}

/// Scambia una cartella con un collegamento appena finisce di leggerla.
struct Scambia {
    cosa: PathBuf,
    con: PathBuf,
}

impl Lettore for Scambia {
    fn nome(&self) -> &'static str {
        "scambia"
    }

    fn leggi(&self, cartella: &Path, per_ogni: &mut dyn FnMut(Voce)) -> io::Result<()> {
        lettore_del_sistema().leggi(cartella, per_ogni)?;
        if cartella.ends_with("dentro") && cartella.starts_with(&self.cosa) {
            fs::rename(&self.cosa, self.cosa.with_file_name("spostata")).unwrap();
            link(&self.cosa, &self.con);
        }
        Ok(())
    }
}

/// Guardare una cartella grande può durare secondi: quello che si è visto all'inizio non basta.
#[test]
fn scambiato_mentre_lo_si_guarda_non_si_sposta() {
    let b = cache(&["Homebrew", "com.una.app"]);
    b.file("Documents/dentro/x", MB);
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["{cache}/Homebrew", "{cache}/com.una.app"]);
    let (homebrew, documenti) = (p.s.b.via("{cache}/Homebrew"), p.s.b.via("Documents"));
    let lettore: &'static Scambia = Box::leak(Box::new(Scambia { cosa: homebrew.clone(), con: documenti.clone() }));
    let r = p.con(piano, &|| Adesso { lettore, ..ora(&[]) });
    // Non si è nemmeno provato a spostarlo, e gli altri vanno avanti.
    assert_eq!(esiti(&r), [SALTATO(Salto::Vietato(Divieto::Link)), Esito::NelCestino]);
    assert!(homebrew.symlink_metadata().unwrap().is_symlink() || cfg!(windows));
    assert!(documenti.join("dentro/x").exists());
}

#[test]
fn scambiato_con_un_link_dopo_l_anteprima_non_si_tocca() {
    let b = cache(&["Homebrew", "una/sotto", "com.una.app"]);
    b.file("Documents/dentro/x", MB);
    b.file("Documents/sotto/dentro/x", MB);
    b.file("Documents/tesi.docx", MB);
    let mut p = Prova::nuova(b);
    let scelti = ["{cache}/Homebrew", "{cache}/una", "{cache}/com.una.app"];
    let piano = p.s.piano(&scelti);
    let documenti = p.s.b.via("Documents");
    let prima = impronta(&documenti);
    for s in ["{cache}/Homebrew", "{cache}/una"] {
        fs::remove_dir_all(p.s.b.via(s)).unwrap();
        link(&p.s.b.via(s), &documenti);
    }
    let r = p.esegui(piano);
    let vietato = || SALTATO(Salto::Vietato(Divieto::Link));
    assert_eq!(esiti(&r), [vietato(), vietato(), Esito::NelCestino]);
    assert!(impronta(&documenti) == prima && p.s.b.via("{cache}/Homebrew").symlink_metadata().is_ok());
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["com.una.app"]);
}

/// Anche se il collegamento è più su: il percorso è lo stesso, il posto no.
#[test]
fn un_link_nel_mezzo_del_percorso_si_scopre() {
    let b = cache(&["Google/Chrome/Default/Cache"]);
    b.file("Documents/Chrome/Default/Cache/dentro/x", MB);
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["{cache}/Google/Chrome/Default/Cache"]);
    let documenti = p.s.b.via("Documents");
    let prima = impronta(&documenti);
    fs::remove_dir_all(p.s.b.via("{cache}/Google")).unwrap();
    link(&p.s.b.via("{cache}/Google"), &documenti);
    assert_eq!(esiti(&p.esegui(piano)), [SALTATO(Salto::Vietato(Divieto::Link))]);
    assert!(impronta(&documenti) == prima && p.cestino.dentro().is_empty());
}

/// Tra l'ultimo controllo e lo spostamento passa un attimo: se proprio lì la cartella diventa un'altra, si torna indietro e ci si ferma.
#[test]
fn scambiato_durante_lo_spostamento_torna_a_posto() {
    let b = cache(&["Homebrew", "com.una.app"]);
    b.file("Documents/foto/1.jpg", MB);
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["{cache}/Homebrew", "{cache}/com.una.app"]);
    let (foto, prima) = (p.s.b.via("Documents/foto"), impronta(&p.s.b.via("Documents/foto")));
    let da = foto.clone();
    p.cestino.prima = Box::new(move |via| {
        fs::rename(via, via.with_file_name("spostata")).unwrap();
        fs::rename(&da, via).unwrap();
    });
    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [SALTATO(Salto::Cambiato), SALTATO(Salto::Interrotto)]);
    // Le foto sono rimaste dove le ha messe l'altro programma, intere.
    let homebrew = p.s.b.via("{cache}/Homebrew");
    assert_eq!(impronta(&homebrew).into_values().collect::<Vec<_>>(), prima.into_values().collect::<Vec<_>>());
    assert!(p.cestino.dentro().is_empty() && p.s.b.via("{cache}/com.una.app/dentro/x").exists());
    assert_eq!(p.stati(), [Stato::Saltato]);
}

/// Come sopra, ma il posto si è già riempito: non si può tornare indietro, e allora si dice dov'è.
#[test]
fn se_lo_scambio_non_si_puo_annullare_si_dice_dov_e() {
    let b = cache(&["Homebrew"]);
    b.file("Documents/foto/1.jpg", MB);
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["{cache}/Homebrew"]);
    let (homebrew, foto) = (p.s.b.via("{cache}/Homebrew"), p.s.b.via("Documents/foto"));
    p.cestino.prima = Box::new(move |via| {
        fs::rename(via, via.with_file_name("spostata")).unwrap();
        fs::rename(&foto, via).unwrap();
    });
    p.cestino.dopo = Box::new(move |_| fs::create_dir(&homebrew).unwrap());
    assert_eq!(esiti(&p.esegui(piano)), [Esito::NonSo]);
    let v = p.nel_registro().remove(0);
    assert_eq!((v.stato, v.dove.clone()), (Stato::NonSo, Some(p.cestino.dove.join("Homebrew"))));
    assert!(p.cestino.dove.join("Homebrew/1.jpg").exists());
}

#[test]
fn un_file_cambiato_dopo_l_anteprima_si_salta() {
    let b = cache(&["Homebrew", "com.una.app"]);
    b.file("Documents/tesi.docx", MB);
    b.file("Documents/film.mov", MB);
    b.file("{temporanei}/grande.tmp", MB);
    progetto(&b, "ripreso");
    progetto(&b, "fermo");
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["Documents/tesi.docx", "Documents/film.mov", "{temporanei}/grande.tmp", "ripreso/node_modules", "fermo/node_modules", "{cache}/com.una.app", "{cache}/Homebrew"]);
    assert!(piano.voci.iter().all(|v| v.salto.is_none()), "{piano:?}");
    let b = &p.s.b;
    b.file("Documents/tesi.docx", MB + 1);
    fs::remove_file(b.via("Documents/film.mov")).unwrap();
    b.toccato_tra("{temporanei}/grande.tmp", 1);
    b.toccato_tra("ripreso/src/pagina.js", TRA - 1);
    // Una cache gialla con qualcosa di nuovo: non è più quella dell'anteprima. Una verde cambia di continuo, e va bene lo stesso.
    for c in ["{cache}/com.una.app", "{cache}/Homebrew"] {
        std::thread::sleep(std::time::Duration::from_millis(1100));
        b.file(&format!("{c}/nuovo"), 9);
    }
    let r = p.esegui(piano);
    let cambiato = || SALTATO(Salto::Cambiato);
    assert_eq!(esiti(&r), [cambiato(), SALTATO(Salto::Sparito), cambiato(), cambiato(), Esito::NelCestino, cambiato(), Esito::NelCestino]);
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["Homebrew", "node_modules"]);
}

#[test]
fn uno_saltato_non_ferma_gli_altri() {
    let nomi = ["in uso", "chiuso", "troppo grande", "strano", "buono"];
    let mut p = Prova::nuova(cache(&nomi));
    let scelti: Vec<_> = nomi.iter().map(|n| format!("{{cache}}/{n}")).collect();
    let piano = p.s.piano(&scelti.iter().map(String::as_str).collect::<Vec<_>>());
    p.cestino.rifiuta = |via| match via.file_name()?.to_str()? {
        "in uso" => Some(Rifiuto::InUso),
        "chiuso" => Some(Rifiuto::SenzaPermesso),
        "troppo grande" => Some(Rifiuto::NonCiSta),
        "strano" => Some(Rifiuto::Altro(io::ErrorKind::Other.into())),
        _ => None,
    };
    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [SALTATO(Salto::Occupato), SALTATO(Salto::SenzaPermesso), SALTATO(Salto::NonCiSta), SALTATO(Salto::NonRiuscito), Esito::NelCestino]);
    assert!(nomi[..4].iter().all(|n| p.s.b.via(&format!("{{cache}}/{n}/dentro/x")).exists()));
    assert_eq!(p.nel_registro().iter().map(|v| v.perche.as_ref().map(|p| p.0.as_str())).collect::<Vec<_>>(), [Some("occupato"), Some("senza-permesso"), Some("non-ci-sta"), Some("non-riuscito"), None]);
}

/// Il sistema dice di no, ma intanto l'ha spostato: conta dov'è davvero.
#[test]
fn se_il_sistema_si_sbaglia_conta_dov_e_il_file() {
    let mut p = Prova::nuova(cache(&["Homebrew", "com.una.app"]));
    let piano = p.s.piano(&["{cache}/Homebrew", "{cache}/com.una.app"]);
    let (dove, homebrew) = (p.cestino.dove.clone(), p.s.b.via("{cache}/Homebrew"));
    p.cestino.prima = Box::new(move |via| if via == homebrew { fs::rename(via, dove.join("con un altro nome")).unwrap() } else { fs::remove_dir_all(via).unwrap() });
    // Il primo è nel Cestino; il secondo l'ha tolto qualcun altro in quel momento.
    assert_eq!(esiti(&p.esegui(piano)), [Esito::NelCestino, SALTATO(Salto::Sparito)]);
    assert_eq!(p.nel_registro()[0].dove, Some(p.cestino.dove.join("con un altro nome")));
}

#[test]
fn interrompere_lascia_tutto_scritto() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre"]));
    let piano = p.s.piano(&["{cache}/una", "{cache}/due", "{cache}/tre"]);
    let c = p.controllo.clone();
    p.cestino.dopo = Box::new(move |_| c.annulla());
    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [Esito::NelCestino, SALTATO(Salto::Interrotto), SALTATO(Salto::Interrotto)]);
    assert_eq!(p.stati(), [Stato::NelCestino]);
    assert!(p.s.b.via("{cache}/due/dentro/x").exists() && p.s.b.via("{cache}/tre/dentro/x").exists());
    // Annullata prima di cominciare.
    let piano = p.s.piano(&["{cache}/due"]);
    assert_eq!(esiti(&p.esegui(piano)), [SALTATO(Salto::Interrotto)]);
    assert_eq!(p.registro.operazioni().unwrap().len(), 1);
}

/// Qualcuno tiene occupato il registro: SQLite risponde come con un disco pieno, cioè che non può scrivere.
fn occupa(registro: &Path) -> rusqlite::Connection {
    let c = rusqlite::Connection::open(registro).unwrap();
    c.execute_batch("BEGIN EXCLUSIVE").unwrap();
    c
}

#[test]
fn registro_pieno_o_bloccato_non_si_sposta_nulla() {
    let mut p = Prova::nuova(cache(&["una", "due"]));
    let piano = p.s.piano(&["{cache}/una", "{cache}/due"]);
    let altro = occupa(&p.fuori().join("registro.db"));
    let r = p.esegui(piano);
    assert_eq!(esiti(&r), [const { Esito::Saltato(Salto::SenzaRegistro) }; 2]);
    assert!(p.cestino.dentro().is_empty() && p.s.b.via("{cache}/una/dentro/x").exists());
    drop(altro);
    assert!(p.registro.operazioni().unwrap().is_empty());
}

#[test]
fn se_il_registro_si_guasta_a_meta_l_ultimo_torna_a_posto() {
    let mut p = Prova::nuova(cache(&["una", "due", "tre"]));
    let piano = p.s.piano(&["{cache}/una", "{cache}/due", "{cache}/tre"]);
    let (dove, tenuto) = (p.fuori().join("registro.db"), std::sync::Mutex::new(None));
    p.cestino.dopo = Box::new(move |nel_cestino| {
        if nel_cestino.ends_with("due") {
            *tenuto.lock().unwrap() = Some(occupa(&dove));
        }
    });
    let r = p.esegui(piano);
    let senza = || SALTATO(Salto::SenzaRegistro);
    assert_eq!(esiti(&r), [Esito::NelCestino, senza(), senza()]);
    assert!(p.s.b.via("{cache}/due/dentro/x").exists() && p.s.b.via("{cache}/tre/dentro/x").exists());
    assert_eq!(p.cestino.dentro().into_iter().collect::<Vec<_>>(), ["una"]);
    // Appena si può scrivere, il registro dice il vero.
    p.cestino.dopo = Box::new(|_| ());
    p.registro.riconcilia(&p.cestino, 9).unwrap();
    assert_eq!(p.stati(), [Stato::NelCestino, Stato::Saltato]);
}

#[test]
fn se_non_si_puo_guardare_nel_cestino_non_si_sposta_nulla() {
    let mut p = Prova::nuova(cache(&["una"]));
    let piano = p.s.piano(&["{cache}/una"]);
    fs::remove_dir(&p.cestino.dove).unwrap();
    assert_eq!(esiti(&p.esegui(piano)), [SALTATO(Salto::SenzaCestino)]);
    assert!(p.s.b.via("{cache}/una/dentro/x").exists() && p.registro.operazioni().unwrap().is_empty());
}

#[test]
fn lo_spazio_di_un_file_con_due_nomi_si_conta_solo_se_vanno_via_tutti() {
    let b = cache(&["una", "due"]);
    b.file("{cache}/una/doppio", 4 * MB);
    fs::hard_link(b.via("{cache}/una/doppio"), b.via("{cache}/due/altro nome")).unwrap();
    let mut p = Prova::nuova(b);
    let piano = p.s.piano(&["{cache}/una", "{cache}/due"]);
    assert!(piano.voci.iter().map(|v| v.libera).sum::<u64>() >= 6 * MB);
    p.cestino.rifiuta = |via| via.ends_with("una").then_some(Rifiuto::InUso);
    let r = p.esegui(piano);
    // La prima è rimasta: il file che dividono resta occupato, e non si promette più.
    let due = &r.voci[1];
    assert!(due.esito == Esito::NelCestino && due.peso >= 5 * MB && due.libera < 2 * MB, "{due:?}");
    assert_eq!(p.nel_registro()[1].libera, due.libera);
}

/// Una regola sbagliata apposta: verde, senza eccezioni e senza condizioni.
fn regola_sbagliata() -> &'static Regola {
    let testo = "id = \"sbagliata\"\nversione = 1\nsistema = \"tutti\"\nlivello = \"verde\"\nnome = \"Tutto\"\nchi = \"nessuno\"\ndove = [\"{personale}/*\"]\nse_tolgo = \"un disastro\"\nfonte = \"nessuna\"";
    Box::leak(Box::new(toml::from_str(testo).unwrap()))
}

/// Da capo a fondo: un piano che dice di togliere **ogni cosa** che c'è, una volta con una regola sbagliata e una volta a mano.
/// I controlli dell'anteprima qui non ci sono: deve bastare l'esecuzione.
#[test]
fn quello_che_e_protetto_resta_identico_anche_con_regole_sbagliate() {
    for regola in [Some(regola_sbagliata()), None] {
        let c = computer();
        let fuori = tempfile::tempdir().unwrap();
        let fuori = orbita_core::pulizia::percorso_vero(fuori.path()).unwrap();
        // Quello che sta dentro alle trappole. Le cartelle qualsiasi dell'utente si lasciano fuori dal piano: il motore non può sapere cosa contengono.
        let qualsiasi = ["Users/io/Progetti", "Users/io/Progetti/sito", "Users/io/Giochi", "Users/io/Documents/Tesi"].map(|p| c.radice.join(p));
        let mut tutto = vec![c.radice.clone()];
        let mut i = 0;
        while let Some(via) = tutto.get(i).cloned() {
            if via.is_dir() {
                tutto.extend(fs::read_dir(&via).unwrap().map(|f| f.unwrap().path()));
            }
            i += 1;
        }
        tutto.extend(c.radice.ancestors().map(Path::to_path_buf));
        tutto.retain(|v| !qualsiasi.contains(v));
        let voci = tutto.iter().map(|via| {
            let m = fs::symlink_metadata(via).unwrap();
            let modificata = m.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
            // Un piano che sembra buono in tutto: l'identità è quella vera.
            let identita = Identita { id: chi_c_e(via).unwrap().unwrap(), tipo: if m.is_dir() { Tipo::Cartella } else { Tipo::File }, logica: if m.is_dir() { 0 } else { m.len() }, modificata };
            VocePiano { nodo: IdNodo(0), via: via.clone(), regola, identita: Some(identita), peso: 1, libera: 1, trattenuti: 0, salto: None }
        });
        let piano = Piano { numero: 1, quando: 0, voci: voci.collect() };
        let intoccabili = pericolosi();
        let foto = |p: &String| {
            let via = c.radice.join(p);
            (p.clone(), chi_c_e(&via).unwrap(), via.is_file().then(|| (fs::read(&via).unwrap(), fs::metadata(&via).unwrap().modified().unwrap())))
        };
        let prima: Vec<_> = intoccabili.iter().map(foto).collect();
        assert!(prima.iter().all(|f| f.1.is_some()) && prima.len() > 90 && FILE.len() > 15);

        let cestino = CestinoDiProva::nuovo(fuori.join("Cestino"));
        let mut registro = Registro::apri(&fuori.join("registro.db")).unwrap();
        let r = esegui(piano, &cestino, &mut registro, &c.protetti, &|| ora(&[]), &Controllo::default(), &|_| ());

        let dopo: Vec<_> = intoccabili.iter().map(foto).collect();
        for (a, b) in prima.iter().zip(&dopo) {
            assert!(a == b, "toccato: {}", a.0);
        }
        // Qualcosa è andato davvero: se no questa prova non dice niente.
        let andati = r.voci.iter().filter(|v| v.esito == Esito::NelCestino).count();
        assert!(andati >= if regola.is_some() { 12 } else { 3 }, "{andati}");
        let motivo = if regola.is_some() { Motivo::Regola } else { Motivo::Scelta };
        assert!(c.protetti.permette(&c.radice.join("Users/io/.ssh"), motivo).is_err());
    }
}

/// Il disco di prova di sempre, tutto scelto a mano: niente che non sia un file dell'utente si sposta.
#[test]
fn scegliere_tutto_a_mano_non_tocca_le_cartelle() {
    let b = cache(&["Homebrew", "com.una.app"]);
    b.file("Library/Application Support/Una/dati", MB);
    b.file(".ssh/id", 9);
    b.file("Documents/tesi.docx", MB);
    let v = vista(&b, TRA);
    let nodi: Vec<_> = (1..v.analisi().albero.nodi() as u32).map(IdNodo).filter(|n| v.candidati().iter().all(|c| c.nodo != *n)).collect();
    let mut p = Prova::nuova(b);
    let mut mossi = 0;
    for n in nodi {
        let Ok(piano) = orbita_core::pulizia::prepara(&p.s.v, &[n], &p.s.protetti, &ora(&[]), &Controllo::default()) else { continue };
        mossi += p.esegui(piano).voci.iter().filter(|v| v.esito == Esito::NelCestino).count();
    }
    assert_eq!((mossi, p.cestino.dentro().into_iter().collect::<Vec<_>>()), (1, vec!["tesi.docx".to_string()]));
}
