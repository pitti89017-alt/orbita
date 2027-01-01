//! I doppioni: dove si cercano, quando due file sono uguali, e che non sparisca mai l'ultima copia.

mod comune;

use comune::{Banco, MB, adesso, ora, prova::Prova, vista, vista_con};
use orbita_core::{
    Controllo,
    doppioni::{Avanzamento, Candidato, Copia, DelSistema, Fonte, Gruppo, Niente, anteprima, candidati, candidati_e_chiuse, confronta, confronta_con, non_viste, proteggi},
    pulizia::{Esito, Identita, Piano, Salto, Sistema, rimetti},
};
use orbita_platform::{Guardata, Lettore, LettoreNormale, Voce};
use std::{
    fs,
    io,
    path::{Path, PathBuf},
    sync::{Mutex, atomic::Ordering::Relaxed},
    time::UNIX_EPOCH,
};

/// Le sei cartelle, dentro il computer di prova.
fn cartelle(b: &Banco) -> Vec<PathBuf> {
    ["Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures"].map(|n| b.via(n)).into()
}

fn trovati(b: &Banco) -> Vec<Candidato> {
    candidati(&vista(b, 0), &b.posti, &cartelle(b))
}

/// Nome dentro la cartella personale, e se può solo restare.
fn nomi(b: &Banco, c: &[Candidato]) -> Vec<(String, bool)> {
    let casa = b.nome(&b.posti.personale);
    let mut nomi: Vec<_> = c.iter().map(|c| (b.nome(&c.via).strip_prefix(&format!("{casa}/")).unwrap().to_string(), c.sincronizzato)).collect();
    nomi.sort();
    nomi
}

fn si_toglie(attesi: &[&str]) -> Vec<(String, bool)> {
    attesi.iter().map(|n| (n.to_string(), false)).collect()
}

#[test]
fn si_cerca_solo_nelle_sei_cartelle() {
    let b = Banco::nuovo(Sistema::Macos);
    for p in ["Desktop/a.bin", "Documents/b.bin", "Downloads/c.bin", "Movies/d.bin", "Music/e.bin", "Pictures/f.bin", "Documents/dentro/fondo/g.bin", "Altro/h.bin", "i.bin"] {
        b.file(p, MB);
    }
    assert_eq!(nomi(&b, &trovati(&b)), si_toglie(&["Desktop/a.bin", "Documents/b.bin", "Documents/dentro/fondo/g.bin", "Downloads/c.bin", "Movies/d.bin", "Music/e.bin", "Pictures/f.bin"]));
}

#[test]
#[cfg(not(windows))]
fn le_sei_cartelle_sono_quelle_che_ci_sono() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a", 1);
    b.file("Documents/b", 1);
    b.file("Altro/c", 1);
    assert_eq!(orbita_core::doppioni::cartelle(&b.posti), [b.via("Documents"), b.via("Downloads")]);
}

/// Dove Windows le tiene lo dice lui: tra queste c'è la Download che usa la sua pagina.
#[test]
#[cfg(windows)]
fn le_sei_cartelle_sono_quelle_di_windows() {
    let posti = orbita_core::pulizia::Posti::del_sistema().unwrap();
    assert!(orbita_core::doppioni::cartelle(&posti).contains(&orbita_core::download::cartella(&posti).unwrap()));
}

#[test]
fn dentro_un_progetto_non_si_cerca() {
    let b = Banco::nuovo(Sistema::Macos);
    for (segno, dentro) in [
        ("sito/package.json", "sito/media/a.bin"),
        ("rust/Cargo.toml", "rust/b.bin"),
        ("vs/App.SLN", "vs/c.bin"),
        ("repo/.git/HEAD", "repo/d.bin"),
        ("unity/ProjectSettings/x", "unity/Assets/e.bin"),
        ("montaggio/film.prproj", "montaggio/clip.bin"),
    ] {
        b.file(&format!("Documents/{segno}"), 5);
        b.file(&format!("Documents/{dentro}"), MB);
    }
    b.file("Documents/node_modules/x/f.bin", MB);
    b.file("Documents/.nascosta/g.bin", MB);
    b.file("Documents/.segreto.bin", MB);
    b.file("Documents/tesi.bin", MB);
    // Uno scaricato si può chiamare così senza che la cartella Download diventi un progetto.
    b.file("Downloads/package.json", 5);
    b.file("Downloads/h.bin", MB);
    assert_eq!(nomi(&b, &trovati(&b)), si_toglie(&["Documents/tesi.bin", "Downloads/h.bin"]));
    // La storia di un progetto invece si fa solo apposta: se sta in cima, è un progetto anche quella cartella.
    b.file("Documents/.git/HEAD", 5);
    assert_eq!(nomi(&b, &trovati(&b)), si_toglie(&["Downloads/h.bin"]));
}

#[test]
fn raccolte_e_programmi_non_si_aprono() {
    let b = Banco::nuovo(Sistema::Macos);
    for p in [
        "Pictures/Foto.photoslibrary/originals/a.bin",
        "Music/Music/Media.localized/b.bin",
        "Movies/TV/Media.localized/c.bin",
        "Music/iTunes/iTunes Media/d.bin",
        "Pictures/Catalogo/2024/e.bin",
        "Documents/Programma/dati/f.bin",
        "Desktop/Gioco.app/Contents/g.bin",
        "Desktop/Libro.scriv/h.bin",
        "Movies/Vacanze.fcpbundle/i.bin",
    ] {
        b.file(p, MB);
    }
    for segno in ["Music/Music/Music Library.musiclibrary/x", "Movies/TV/TV Library.tvlibrary/x", "Music/iTunes/iTunes Library.itl", "Pictures/Catalogo/Catalogo.lrcat", "Documents/Programma/motore.dll"] {
        b.file(segno, 5);
    }
    // Un documento che è un file solo è un file come gli altri.
    b.file("Documents/relazione.pages", MB);
    b.file("Pictures/mare.jpg", MB);
    b.file("Downloads/libreria.dll", MB);
    assert_eq!(nomi(&b, &trovati(&b)), si_toglie(&["Documents/relazione.pages", "Downloads/libreria.dll", "Pictures/mare.jpg"]));
}

#[test]
fn sotto_un_megabyte_non_si_guarda() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/piccolo.bin", MB - 1);
    b.file("Downloads/giusto.bin", MB);
    let c = trovati(&b);
    assert_eq!(nomi(&b, &c), si_toglie(&["Downloads/giusto.bin"]));
    assert_eq!(c[0].peso, MB);
}

#[test]
fn una_copia_sincronizzata_puo_solo_restare() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Documents/OneDrive/a.bin", MB);
    b.file("Documents/Condivisa/.stfolder/x", 5);
    b.file("Documents/Condivisa/b.bin", MB);
    b.file("Documents/c.bin", MB);
    let atteso = [("Documents/Condivisa/b.bin", true), ("Documents/OneDrive/a.bin", true), ("Documents/c.bin", false)];
    assert_eq!(nomi(&b, &trovati(&b)), atteso.map(|(n, s)| (n.to_string(), s)));
}

fn uguali(b: &Banco) -> Vec<Gruppo> {
    confronta(trovati(b), &Controllo::default(), &Avanzamento::default())
}

/// I gruppi, con i nomi dentro la cartella personale.
fn gruppi(b: &Banco, g: &[Gruppo]) -> Vec<Vec<String>> {
    let casa = b.nome(&b.posti.personale);
    g.iter()
        .map(|g| {
            let mut nomi: Vec<_> = g.copie.iter().map(|c| b.nome(&c.via).strip_prefix(&format!("{casa}/")).unwrap().to_string()).collect();
            nomi.sort();
            nomi
        })
        .collect()
}

fn cambia_un_byte(via: &Path, dove: usize) {
    let mut dati = fs::read(via).unwrap();
    dati[dove] ^= 1;
    fs::write(via, dati).unwrap();
}

#[test]
fn i_file_identici_fanno_un_gruppo_e_si_comincia_da_dove_si_libera_di_piu() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", MB);
    b.file("Documents/a copia.bin", MB);
    b.file("Documents/film.mov", 3 * MB);
    b.file("Desktop/film.mov", 3 * MB);
    b.file("Pictures/solo.jpg", 2 * MB);
    let g = uguali(&b);
    assert_eq!(gruppi(&b, &g), [vec!["Desktop/film.mov", "Documents/film.mov"], vec!["Documents/a copia.bin", "Downloads/a.bin"]]);
    assert_eq!(g.iter().map(|g| g.peso).collect::<Vec<_>>(), [3 * MB, MB]);
}

#[test]
fn stesso_peso_ma_ultimo_byte_diverso_non_sono_uguali() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", 3 * MB);
    cambia_un_byte(&b.file("Documents/b.bin", 3 * MB), 3 * MB as usize - 1);
    assert_eq!(uguali(&b).len(), 0);
}

#[test]
fn stesso_inizio_e_stessa_fine_ma_diversi_in_mezzo_non_sono_uguali() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", 3 * MB);
    b.file("Desktop/a.bin", 3 * MB);
    cambia_un_byte(&b.file("Documents/b.bin", 3 * MB), 3 * MB as usize / 2);
    assert_eq!(gruppi(&b, &uguali(&b)), [["Desktop/a.bin", "Downloads/a.bin"]]);
}

#[test]
fn due_nomi_dello_stesso_file_non_sono_doppioni() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", MB);
    fs::create_dir_all(b.via("Documents")).unwrap();
    fs::hard_link(b.via("Downloads/a.bin"), b.via("Documents/secondo nome.bin")).unwrap();
    // L'analisi ne dà uno solo; anche se li desse tutti e due, restano un file solo.
    let due: Vec<_> = ["Downloads/a.bin", "Documents/secondo nome.bin"].map(|p| Candidato { via: b.via(p), peso: MB, sincronizzato: false }).into();
    assert_eq!(confronta(due.clone(), &Controllo::default(), &Avanzamento::default()).len(), 0);
    b.file("Desktop/copia vera.bin", MB);
    let mut tre = due;
    tre.push(Candidato { via: b.via("Desktop/copia vera.bin"), peso: MB, sincronizzato: false });
    let g = confronta(tre, &Controllo::default(), &Avanzamento::default());
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].copie.len(), 2);
}

type Gancio<'a> = Box<dyn Fn(&Path) + Sync + 'a>;

/// Il disco vero, ma con un file che finge di stare nel cloud e con quello che si apre segnato.
struct Finta<'a> {
    nel_cloud: &'static str,
    aperti: Mutex<Vec<String>>,
    quando_apre: Gancio<'a>,
}

impl<'a> Finta<'a> {
    fn nuova(nel_cloud: &'static str, quando_apre: impl Fn(&Path) + Sync + 'a) -> Finta<'a> {
        Finta { nel_cloud, aperti: Mutex::default(), quando_apre: Box::new(quando_apre) }
    }
}

impl Fonte for Finta<'_> {
    fn guarda(&self, via: &Path) -> io::Result<Option<Guardata>> {
        let mut g = DelSistema.guarda(via)?;
        if let Some(g) = &mut g {
            g.voce.solo_cloud = via.file_name().is_some_and(|n| n == self.nel_cloud);
        }
        Ok(g)
    }

    fn apri(&self, via: &Path) -> io::Result<fs::File> {
        self.aperti.lock().unwrap().push(via.file_name().unwrap().to_string_lossy().into_owned());
        (self.quando_apre)(via);
        DelSistema.apri(via)
    }
}

#[test]
fn un_file_solo_nel_cloud_non_si_legge() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", MB);
    b.file("Documents/b.bin", MB);
    b.file("Documents/lontano.bin", MB);
    let finta = Finta::nuova("lontano.bin", |_| ());
    let g = confronta_con(trovati(&b), &finta, &Controllo::default(), &Avanzamento::default());
    assert_eq!(gruppi(&b, &g), [["Documents/b.bin", "Downloads/a.bin"]]);
    assert!(!finta.aperti.lock().unwrap().contains(&"lontano.bin".to_string()));
}

#[test]
fn annullato_a_meta_non_da_gruppi_non_controllati() {
    let b = Banco::nuovo(Sistema::Macos);
    for (p, byte) in [("Downloads/grande.bin", 3 * MB), ("Documents/grande.bin", 3 * MB), ("Downloads/piccolo.bin", MB), ("Documents/piccolo.bin", MB)] {
        b.file(p, byte);
    }
    for (al, attesi) in [("piccolo.bin", 1), ("grande.bin", 0)] {
        let controllo = Controllo::default();
        let finta = Finta::nuova("", |via| {
            if via.ends_with(al) {
                controllo.annulla();
            }
        });
        let g = confronta_con(trovati(&b), &finta, &controllo, &Avanzamento::default());
        assert_eq!(g.len(), attesi, "annullato a {al}");
    }
}

#[test]
fn un_file_cambiato_mentre_si_leggeva_non_entra() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", MB);
    b.file("Documents/b.bin", MB);
    b.file("Documents/intanto.bin", MB);
    let finta = Finta::nuova("", |via| {
        if via.ends_with("intanto.bin") {
            // Gli stessi byte, ma qualcuno ci sta mettendo le mani: la data cambia.
            fs::File::options().write(true).open(via).unwrap().set_modified(UNIX_EPOCH).unwrap();
        }
    });
    let g = confronta_con(trovati(&b), &finta, &Controllo::default(), &Avanzamento::default());
    assert_eq!(gruppi(&b, &g), [["Documents/b.bin", "Downloads/a.bin"]]);
}

#[test]
fn si_vede_quanto_resta_da_leggere() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/a.bin", 3 * MB);
    b.file("Documents/b.bin", 3 * MB);
    b.file("Documents/solo.bin", 2 * MB);
    let avanza = Avanzamento::default();
    confronta(trovati(&b), &Controllo::default(), &avanza);
    // Chi non ha un altro file lungo uguale non si legge.
    assert_eq!((avanza.da_leggere.load(Relaxed), avanza.letti.load(Relaxed)), (6 * MB, 6 * MB));
}

#[test]
#[cfg(target_os = "macos")]
fn due_cloni_apfs_si_riconoscono() {
    let b = Banco::nuovo(Sistema::Macos);
    let primo = b.file("Downloads/a.bin", MB);
    let clone = b.via("Documents/clone.bin");
    fs::create_dir_all(clone.parent().unwrap()).unwrap();
    assert!(std::process::Command::new("/bin/cp").arg("-c").args([&primo, &clone]).status().unwrap().success());
    b.file("Desktop/copia.bin", MB);
    let g = uguali(&b);
    let condivide = |nome: &str| g[0].copie.iter().find(|c| c.via.ends_with(nome)).unwrap().clone;
    assert!(condivide("a.bin").is_some());
    assert_eq!(condivide("a.bin"), condivide("clone.bin"));
    assert_ne!(condivide("a.bin"), condivide("copia.bin"));
}

/// Un computer di prova con le copie già trovate, il suo Cestino e il suo registro.
fn trovate(file: &[(&str, u64)]) -> (Prova, Vec<Gruppo>) {
    let b = Banco::nuovo(Sistema::Macos);
    for (p, byte) in file {
        b.file(p, *byte);
    }
    let gruppi = uguali(&b);
    (Prova::nuova(b), gruppi)
}

/// I numeri delle copie con questi percorsi, come li manderebbe la finestra: in fila, un gruppo dopo l'altro.
fn numeri(g: &[Gruppo], quali: &[&str]) -> Vec<usize> {
    let tutte: Vec<&Copia> = g.iter().flat_map(|g| &g.copie).collect();
    quali.iter().map(|q| tutte.iter().position(|c| c.via.ends_with(q)).unwrap_or_else(|| panic!("{q} non è tra le copie"))).collect()
}

fn piano(p: &Prova, g: &[Gruppo], quali: &[&str]) -> Piano {
    anteprima(g, &numeri(g, quali), &p.s.protetti, &ora(&[]), &Controllo::default()).unwrap()
}

fn esiti(r: &orbita_core::pulizia::Riepilogo) -> Vec<Esito> {
    r.voci.iter().map(|v| v.esito.clone()).collect()
}

const SALTATA: Esito = Esito::Saltato(Salto::CopiaCambiata);

const TRE: [(&str, u64); 3] = [("Downloads/a.bin", MB), ("Documents/b.bin", MB), ("Desktop/c.bin", MB)];

#[test]
fn se_si_scelgono_tutte_le_copie_non_si_prepara_niente() {
    let (p, g) = trovate(&[("Downloads/a.bin", MB), ("Documents/b.bin", MB), ("Downloads/film.mov", 2 * MB), ("Documents/film.mov", 2 * MB)]);
    for quali in [vec!["Downloads/a.bin", "Documents/b.bin"], vec!["Downloads/film.mov", "Downloads/a.bin", "Documents/b.bin"]] {
        let esito = anteprima(&g, &numeri(&g, &quali), &p.s.protetti, &ora(&[]), &Controllo::default());
        assert_eq!(esito.unwrap_err(), Niente::TutteLeCopie, "{quali:?}");
    }
    assert_eq!(anteprima(&g, &[99], &p.s.protetti, &ora(&[]), &Controllo::default()).unwrap_err(), Niente::NumeroInventato);
}

#[test]
fn spostata_una_copia_si_puo_rimettere_a_posto() {
    let (mut p, g) = trovate(&TRE);
    let (tolta, prima) = (p.s.b.via("Downloads/a.bin"), fs::read(p.s.b.via("Downloads/a.bin")).unwrap());
    let scelta = piano(&p, &g, &["Downloads/a.bin"]);
    let r = p.esegui(scelta);
    assert_eq!(esiti(&r), [Esito::NelCestino]);
    assert!(!tolta.exists() && p.s.b.via("Documents/b.bin").exists() && p.s.b.via("Desktop/c.bin").exists());
    rimetti(r.operazione.unwrap(), &p.cestino, &mut p.registro, &Controllo::default(), adesso(), &|_| ()).unwrap();
    assert_eq!(fs::read(&tolta).unwrap(), prima);
}

#[test]
fn se_la_copia_che_resta_sparisce_non_si_sposta_niente() {
    let (mut p, g) = trovate(&TRE);
    let scelta = piano(&p, &g, &["Downloads/a.bin", "Documents/b.bin"]);
    fs::remove_file(p.s.b.via("Desktop/c.bin")).unwrap();
    let r = p.esegui(scelta);
    assert_eq!(esiti(&r), [SALTATA, SALTATA]);
    assert!(p.s.b.via("Downloads/a.bin").exists() && p.s.b.via("Documents/b.bin").exists() && p.cestino.dentro().is_empty());
}

#[test]
fn se_la_copia_che_resta_e_gia_sparita_l_anteprima_lo_dice() {
    let (p, g) = trovate(&TRE);
    fs::remove_file(p.s.b.via("Desktop/c.bin")).unwrap();
    let scelta = piano(&p, &g, &["Downloads/a.bin", "Documents/b.bin"]);
    assert_eq!(scelta.voci.iter().map(|v| v.salto.clone()).collect::<Vec<_>>(), [Some(Salto::CopiaCambiata), Some(Salto::CopiaCambiata)]);
}

/// Cambia un byte e rimette la data di prima: dalla grandezza e dalla data non si capisce.
fn cambia_di_nascosto(via: &Path) {
    let prima = fs::metadata(via).unwrap().modified().unwrap();
    cambia_un_byte(via, 100);
    fs::File::options().write(true).open(via).unwrap().set_modified(prima).unwrap();
}

#[test]
fn se_la_copia_che_resta_cambia_con_lo_stesso_peso_non_si_sposta_niente() {
    let (mut p, g) = trovate(&[("Downloads/a.bin", MB), ("Documents/b.bin", MB)]);
    let scelta = piano(&p, &g, &["Downloads/a.bin"]);
    cambia_di_nascosto(&p.s.b.via("Documents/b.bin"));
    let r = p.esegui(scelta);
    assert_eq!(esiti(&r), [SALTATA]);
    assert!(p.s.b.via("Downloads/a.bin").exists() && p.cestino.dentro().is_empty());
}

#[test]
fn se_il_file_da_togliere_e_cambiato_si_salta() {
    let (mut p, g) = trovate(&TRE);
    let scelta = piano(&p, &g, &["Downloads/a.bin", "Documents/b.bin"]);
    // Uno cresce, l'altro cambia senza che si veda da fuori.
    p.s.b.file("Downloads/a.bin", MB + 1);
    cambia_di_nascosto(&p.s.b.via("Documents/b.bin"));
    let r = p.esegui(scelta);
    let di = |nome: &str| r.voci.iter().find(|v| v.via.ends_with(nome)).unwrap().esito.clone();
    assert_eq!((di("Downloads/a.bin"), di("Documents/b.bin")), (Esito::Saltato(Salto::Cambiato), SALTATA));
    assert!(p.cestino.dentro().is_empty());
}

/// Le due copie scritte a mano, come se il confronto si fosse sbagliato: il motore deve reggere lo stesso.
fn a_mano(vie: [PathBuf; 2]) -> Vec<Gruppo> {
    let copie = vie.map(|via| {
        let v = DelSistema.guarda(&via).unwrap().or_else(|| DelSistema.guarda(&fs::canonicalize(&via).unwrap()).unwrap()).unwrap().voce;
        Copia { identita: Identita { id: v.id.unwrap(), tipo: v.tipo, logica: v.logica, modificata: v.modificata }, via, sincronizzato: false, clone: None }
    });
    vec![Gruppo { peso: MB, copie: copie.into() }]
}

#[test]
fn la_stessa_cartella_vista_da_due_strade_non_fa_due_copie() {
    let b = Banco::nuovo(Sistema::Macos);
    let vero = b.file("Downloads/a.bin", MB);
    fs::create_dir_all(b.via("Documents")).unwrap();
    fs::hard_link(&vero, b.via("Documents/altro nome.bin")).unwrap();
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut strade = vec![b.via("Documents/altro nome.bin")];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(b.via("Downloads"), b.via("Documents/scorciatoia")).unwrap();
        strade.push(b.via("Documents/scorciatoia/a.bin"));
    }
    let mut p = Prova::nuova(b);
    for strada in strade {
        let g = a_mano([vero.clone(), strada]);
        for scelta in [0, 1] {
            let piano = anteprima(&g, &[scelta], &p.s.protetti, &ora(&[]), &Controllo::default()).unwrap();
            assert!(piano.voci[0].salto.is_some(), "{scelta}: {:?}", g[0].copie[1].via);
            p.esegui(piano);
            assert!(vero.exists() && p.cestino.dentro().is_empty());
        }
    }
}

#[test]
fn se_resta_solo_una_copia_nel_cloud_l_anteprima_lo_dice() {
    let (p, g) = trovate(&[("Downloads/a.bin", MB), ("Documents/OneDrive/b.bin", MB), ("Desktop/c.bin", MB)]);
    let resta = |quali: &[&str]| {
        let v = piano(&p, &g, quali).voci.remove(0);
        let r = v.resta.unwrap();
        (r.via.file_name().unwrap().to_string_lossy().into_owned(), r.sincronizzata)
    };
    assert_eq!(resta(&["Downloads/a.bin", "Desktop/c.bin"]), ("b.bin".into(), true));
    // Con una copia anche su questo computer è quella che fa da garante.
    assert_eq!(resta(&["Downloads/a.bin"]), ("c.bin".into(), false));
    // E quella nel cloud non si toglie da qui.
    assert!(piano(&p, &g, &["Documents/OneDrive/b.bin"]).voci[0].salto.is_some());
}

#[test]
fn se_la_copia_che_resta_sparisce_proprio_mentre_si_sposta_l_altra_torna_a_posto() {
    let (mut p, g) = trovate(&[("Downloads/a.bin", MB), ("Documents/b.bin", MB)]);
    let scelta = piano(&p, &g, &["Downloads/a.bin"]);
    let garante = p.s.b.via("Documents/b.bin");
    p.cestino.prima = Box::new(move |_| fs::remove_file(&garante).unwrap());
    let r = p.esegui(scelta);
    assert_eq!(esiti(&r), [SALTATA]);
    assert!(p.s.b.via("Downloads/a.bin").exists() && p.cestino.dentro().is_empty());
}

/// Quello che sceglierebbe la pagina Download, che dei gruppi non sa niente.
fn da_download(p: &Prova, quali: &[&str]) -> Piano {
    let b = &p.s.b;
    let voci = orbita_core::download::elenco(&b.via("Downloads"), &b.posti, &LettoreNormale, &Controllo::default()).unwrap().unwrap().voci;
    let scelti: Vec<usize> = quali.iter().map(|q| voci.iter().position(|v| v.via.ends_with(q)).unwrap()).collect();
    orbita_core::download::anteprima(&voci, &scelti, &p.s.protetti, &ora(&[]), &Controllo::default()).unwrap()
}

fn salti(b: &Banco, piano: &Piano) -> Vec<(String, Option<Salto>)> {
    let mut salti: Vec<_> = piano.voci.iter().map(|v| (v.via.file_name().unwrap().to_string_lossy().into_owned(), v.salto.clone())).collect();
    salti.sort_by(|a, z| a.0.cmp(&z.0));
    assert!(piano.voci.iter().all(|v| v.via.starts_with(&b.posti.personale)));
    salti
}

#[test]
fn da_un_altra_pagina_non_si_tolgono_tutte_le_copie() {
    let (mut p, g) = trovate(&[("Downloads/a.zip", MB), ("Downloads/a (1).zip", MB)]);
    let mut scelta = da_download(&p, &["a.zip", "a (1).zip"]);
    proteggi(&mut scelta, &g);
    // Resta quella dal nome senza i segni della copia.
    assert_eq!(salti(&p.s.b, &scelta), [("a (1).zip".to_string(), None), ("a.zip".to_string(), Some(Salto::UltimaCopia))]);
    assert_eq!(scelta.voci.iter().filter(|v| v.salto.is_some()).map(|v| (v.identita.is_some(), v.libera)).collect::<Vec<_>>(), [(false, 0)]);
    let r = p.esegui(scelta);
    assert_eq!(r.voci.iter().filter(|v| v.esito == Esito::NelCestino).count(), 1);
    assert!(p.s.b.via("Downloads/a.zip").exists() && !p.s.b.via("Downloads/a (1).zip").exists());
}

#[test]
fn da_un_altra_pagina_la_copia_che_resta_si_ricontrolla() {
    let (mut p, g) = trovate(&[("Downloads/a.zip", MB), ("Documents/a.zip", MB)]);
    let mut scelta = da_download(&p, &["a.zip"]);
    proteggi(&mut scelta, &g);
    cambia_di_nascosto(&p.s.b.via("Documents/a.zip"));
    assert_eq!(esiti(&p.esegui(scelta)), [SALTATA]);
    assert!(p.s.b.via("Downloads/a.zip").exists());
}

#[test]
fn una_copia_dentro_una_cartella_che_si_toglie_non_fa_da_copia_che_resta() {
    let (mut p, g) = trovate(&[("Downloads/a.zip", MB), ("Downloads/vecchi/a.zip", MB)]);
    let mut scelta = da_download(&p, &["a.zip", "vecchi"]);
    proteggi(&mut scelta, &g);
    assert_eq!(salti(&p.s.b, &scelta), [("a.zip".to_string(), Some(Salto::UltimaCopia)), ("vecchi".to_string(), None)]);
    p.esegui(scelta);
    assert!(p.s.b.via("Downloads/a.zip").exists());
}

#[test]
fn chi_non_ha_doppioni_da_un_altra_pagina_si_toglie_come_prima() {
    let (p, g) = trovate(&[("Downloads/solo.zip", MB), ("Downloads/b.zip", 2 * MB), ("Documents/b.zip", 2 * MB)]);
    let mut scelta = da_download(&p, &["solo.zip"]);
    proteggi(&mut scelta, &g);
    assert!(scelta.voci.iter().all(|v| v.salto.is_none() && v.resta.is_none()));
}

#[test]
fn neanche_dentro_gli_altri_progetti_e_i_loro_ambienti_si_cerca() {
    let b = Banco::nuovo(Sistema::Macos);
    let segni = ["pyvenv.cfg", "requirements.txt", "setup.py", "setup.cfg", "Pipfile", "pubspec.yaml", "build.sbt", "settings.gradle", "project.godot", "deno.json", "mix.exs", "index.html", "brano.als", "base.flp", "libro.indd", "film.drp", "scena.blend", "modulo.so", "libtorch.dylib"];
    for (n, segno) in segni.iter().enumerate() {
        b.file(&format!("Documents/p{n}/{segno}"), 5);
        b.file(&format!("Documents/p{n}/dati.bin"), MB);
    }
    b.file("Documents/lavoro/venv/lib/a.bin", MB);
    b.file("Documents/roba/site-packages/b.bin", MB);
    b.file("Documents/tesi.bin", MB);
    // In cima bastano solo le storie dei progetti: uno scaricato non spegne Download.
    b.file("Downloads/requirements.txt", 5);
    b.file("Downloads/c.bin", MB);
    assert_eq!(nomi(&b, &trovati(&b)), si_toglie(&["Documents/tesi.bin", "Downloads/c.bin"]));
}

#[test]
fn a_pari_data_resta_il_nome_senza_i_segni_della_copia() {
    let b = Banco::nuovo(Sistema::Macos);
    // La copia nasce per prima, apposta: a decidere dev'essere il nome.
    let coppie = [
        ("film copia.mov", "film.mov"),
        ("tesi (1).pdf", "tesi.pdf"),
        ("conto - Copia.xlsx", "conto.xlsx"),
        ("nota - Copy (2).txt", "nota.txt"),
        ("Copia di relazione.doc", "relazione.doc"),
        ("foto copy 2.png", "foto.png"),
    ];
    for (n, (copia, originale)) in coppie.iter().enumerate() {
        for nome in [copia, originale] {
            let via = b.file(&format!("Documents/{nome}"), (n as u64 + 1) * MB);
            fs::File::options().write(true).open(via).unwrap().set_modified(UNIX_EPOCH).unwrap();
        }
    }
    for g in uguali(&b) {
        let primo = g.copie[0].via.file_name().unwrap().to_string_lossy().into_owned();
        assert!(coppie.iter().any(|(_, originale)| *originale == primo), "resta {primo}");
    }
    assert_eq!(uguali(&b).len(), coppie.len());
}

#[test]
fn a_pari_data_e_nome_resta_il_file_nato_prima() {
    let b = Banco::nuovo(Sistema::Macos);
    let prima = b.file("Documents/z/foto.jpg", MB);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let dopo = b.file("Documents/a/foto.jpg", MB);
    for via in [&prima, &dopo] {
        fs::File::options().write(true).open(via).unwrap().set_modified(UNIX_EPOCH).unwrap();
    }
    let nato = |v: &Path| fs::metadata(v).and_then(|m| m.created()).ok();
    // Non tutti i dischi dicono quando è nato un file.
    if nato(&prima).is_some() && nato(&prima) < nato(&dopo) {
        assert!(uguali(&b)[0].copie[0].via.ends_with("z/foto.jpg"));
    }
}

/// Una cartella che non si lascia leggere.
struct Chiude(&'static str);

impl Lettore for Chiude {
    fn nome(&self) -> &'static str {
        "chiude"
    }
    fn leggi(&self, via: &Path, su: &mut dyn FnMut(Voce)) -> io::Result<()> {
        if via.ends_with(self.0) { Err(io::ErrorKind::PermissionDenied.into()) } else { LettoreNormale.leggi(via, su) }
    }
}

#[test]
fn si_dice_cosa_non_si_e_potuto_guardare() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Documents/chiusa/a.bin", MB);
    b.file("Documents/b.bin", MB);
    b.file("Downloads/b.bin", MB);
    b.file("Downloads/rotto.bin", MB);
    let v = vista_con(&b, 0, &Chiude("chiusa"));
    let (file, chiuse) = candidati_e_chiuse(&v, &b.posti, &cartelle(&b));
    assert_eq!((file.len(), chiuse), (3, 1));

    // Un file che non si apre si conta, e non fa da copia a nessuno.
    let finta = Finta::nuova("", |_| ());
    let avanza = Avanzamento::default();
    struct NonApre<'a>(Finta<'a>);
    impl Fonte for NonApre<'_> {
        fn guarda(&self, via: &Path) -> io::Result<Option<Guardata>> {
            self.0.guarda(via)
        }
        fn apri(&self, via: &Path) -> io::Result<fs::File> {
            if via.ends_with("rotto.bin") { Err(io::ErrorKind::PermissionDenied.into()) } else { self.0.apri(via) }
        }
    }
    let g = confronta_con(file, &NonApre(finta), &Controllo::default(), &avanza);
    assert_eq!((gruppi(&b, &g), avanza.non_letti.load(Relaxed)), (vec![vec!["Documents/b.bin".to_string(), "Downloads/b.bin".to_string()]], 1));

    // Fuori dalla cartella personale, o fuori dall'analisi, non si guarda: si dice quale.
    let fuori = b.radice.join("Altro");
    fs::create_dir_all(&fuori).unwrap();
    let non_analizzata = b.radice.join("..").join("non-c-e-nell-analisi");
    let dove = [b.via("Documents"), fuori.clone(), non_analizzata.clone()];
    assert_eq!(non_viste(&vista(&b, 0), &b.posti, &dove), [fuori, non_analizzata]);
}
