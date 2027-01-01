//! I doppioni: dove si cercano, quando due file sono uguali, e che non sparisca mai l'ultima copia.

mod comune;

use comune::{Banco, MB, vista};
use orbita_core::{
    doppioni::{Candidato, candidati},
    pulizia::Sistema,
};
use std::path::PathBuf;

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
