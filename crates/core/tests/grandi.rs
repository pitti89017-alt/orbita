//! I file grandi: solo quelli che l'utente può davvero scegliere.
mod comune;

use comune::{Banco, MB, Scena};
use orbita_core::{
    Vista,
    pulizia::{Grandi, Sistema, grandi},
};

fn nomi(b: &Banco, v: &Vista, g: &Grandi) -> Vec<String> {
    g.file.iter().map(|f| b.nome(&v.analisi().albero.via(f.nodo).unwrap())).collect()
}

#[test]
fn i_file_grandi_sono_solo_dell_utente() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Movies/viaggio.mov", 4 * MB);
    b.file("Documents/sotto/archivio.zip", 3 * MB);
    b.file("Documents/piccolo.zip", MB);
    // Delle app, dei pacchetti, nascosti, o in posti che non si toccano.
    for altro in [
        "Library/Application Support/Una/dati.db",
        "AppData/Roaming/Una/dati.db",
        "Pictures/Foto.photoslibrary/originals/1.mov",
        "Giochi/Gioco.app/Contents/dati.bin",
        ".vm/disco.img",
        "Progetti/.nascosta/disco.img",
        "Progetti/sito/.git/objects/pacco",
        ".ssh/chiave",
    ] {
        b.file(altro, 5 * MB);
    }
    // Quello che una regola riconosce sta già in Pulizia.
    b.file("Progetti/sito/package.json", 5);
    b.file("Progetti/sito/node_modules/a/grande.bin", 5 * MB);
    b.file("{temporanei}/grande.tmp", 5 * MB);
    let s = Scena::nuova(b);
    let g = grandi(&s.v, &s.b.posti, 2 * MB);
    // Dal più pesante.
    assert_eq!(nomi(&s.b, &s.v, &g), ["Users/io/Movies/viaggio.mov", "Users/io/Documents/sotto/archivio.zip"]);
    assert_eq!((g.sincronizzati, g.peso_sincronizzati), (0, 0));
    assert!(g.file[0].peso >= 4 * MB && g.file[0].modificata > 0);
}

#[test]
fn quelli_sincronizzati_si_contano_ma_non_si_propongono() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Movies/viaggio.mov", 2 * MB);
    b.file("OneDrive - Ditta/Lavoro/video.mov", 3 * MB);
    b.file("Library/Mobile Documents/com~apple~CloudDocs/altro.mov", 2 * MB);
    b.file("Lavoro/Condivisa/.stfolder/x", 1);
    b.file("Lavoro/Condivisa/video/film.mov", 2 * MB);
    let s = Scena::nuova(b);
    let g = grandi(&s.v, &s.b.posti, 2 * MB);
    assert_eq!(nomi(&s.b, &s.v, &g), ["Users/io/Movies/viaggio.mov"]);
    assert_eq!(g.sincronizzati, 3);
    assert!(g.peso_sincronizzati >= 7 * MB);
}

/// L'elenco e il controllo fatto un attimo prima di spostare devono essere d'accordo.
#[test]
fn quello_che_si_vede_si_puo_anche_spostare() {
    let b = Banco::nuovo(Sistema::Macos);
    for f in ["Movies/viaggio.mov", "Downloads/disco.iso", "Desktop/Senza titolo", "file sciolto.bin"] {
        b.file(f, 2 * MB);
    }
    let s = Scena::nuova(b);
    let g = grandi(&s.v, &s.b.posti, 2 * MB);
    let viste = nomi(&s.b, &s.v, &g);
    assert_eq!(viste.len(), 4);
    for f in viste {
        assert_eq!(s.salto(f.strip_prefix("Users/io/").unwrap()), None, "{f}");
    }
}
