//! I doppioni: dove si cercano, quando due file sono uguali, e che non sparisca mai l'ultima copia.

mod comune;

use comune::{Banco, MB, vista};
use orbita_core::{
    Controllo,
    doppioni::{Avanzamento, Candidato, DelSistema, Fonte, Gruppo, candidati, confronta, confronta_con},
    pulizia::Sistema,
};
use orbita_platform::Guardata;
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
