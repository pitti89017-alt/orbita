//! La cartella Download: si guarda, e basta.

mod comune;

use comune::{Banco, GIORNO, MB, adesso};
use orbita_core::{
    Controllo,
    download::{Categoria, Scaricato, categoria, elenco, installer_di},
    pulizia::{Divieto, Sistema},
};
use orbita_platform::{Installata, LettoreNormale};
use std::fs;

fn banco() -> Banco {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Downloads/film.mp4", 3 * MB);
    b.file("Downloads/Slack-4.dmg", 2 * MB);
    b.file("Downloads/progetto/a/uno.bin", MB);
    b.file("Downloads/progetto/due.bin", MB);
    b.file("Downloads/.DS_Store", 10);
    b.file("Downloads/desktop.ini", 10);
    b.file("Documents/tesi.docx", 5 * MB);
    b
}

fn leggi(b: &Banco) -> Vec<Scaricato> {
    elenco(&b.via("Downloads"), &b.posti, &LettoreNormale, &Controllo::default()).unwrap().unwrap().voci
}

fn trova<'a>(v: &'a [Scaricato], nome: &str) -> &'a Scaricato {
    v.iter().find(|s| s.via.file_name().unwrap() == nome).unwrap_or_else(|| panic!("{nome} non c'è"))
}

#[test]
fn elenca_file_e_cartelle_del_primo_livello() {
    let b = banco();
    let v = leggi(&b);
    let nomi: Vec<_> = v.iter().map(|s| s.via.file_name().unwrap().to_string_lossy().into_owned()).collect();
    // Dal più pesante, senza quello che i sistemi lasciano per conto loro, e niente di quello che sta più in fondo.
    assert_eq!(nomi, ["film.mp4", "Slack-4.dmg", "progetto"]);
    let cartella = trova(&v, "progetto");
    assert_eq!((cartella.categoria, cartella.parziale, cartella.fermo), (Categoria::Cartella, false, None));
    assert!(cartella.peso >= 2 * MB, "tutto quello che ha dentro: {}", cartella.peso);
    assert!(trova(&v, "film.mp4").peso >= 3 * MB);
}

#[test]
fn il_tipo_si_capisce_dall_estensione() {
    use Categoria::*;
    let casi = [
        ("App.DMG", Installer),
        ("setup.exe", Installer),
        ("driver.msi", Installer),
        ("x.pkg", Installer),
        ("sito.tar.gz", Archivio),
        ("foto.zip", Archivio),
        ("Contratto.PDF", Documento),
        ("conti.xlsx", Documento),
        ("IMG_1.HEIC", Immagine),
        ("video.mov", Video),
        ("canzone.flac", Audio),
        ("senza_estensione", Altro),
        (".nascosto", Altro),
        ("strano.qwerty", Altro),
    ];
    for (nome, atteso) in casi {
        assert_eq!(categoria(nome), atteso, "{nome}");
    }
}

#[test]
fn i_collegamenti_non_si_seguono() {
    let b = banco();
    let fuori = b.via("Documents");
    let dentro = b.via("Downloads/scorciatoia");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&fuori, &dentro).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_dir(&fuori, &dentro).is_err() {
        return;
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(b.via("Documents/tesi.docx"), b.via("Downloads/progetto/tesi")).unwrap();
    let v = leggi(&b);
    assert!(v.iter().all(|s| s.via != dentro), "un collegamento non è roba scaricata");
    assert!(trova(&v, "progetto").peso < 4 * MB, "quello che sta dietro un collegamento non pesa");
}

#[test]
fn la_data_e_la_piu_recente_che_si_conosce() {
    let b = banco();
    // Il server ha dato al file una data vecchia: è arrivato adesso.
    b.invecchia("Downloads/film.mp4", 400);
    b.toccato_tra("Downloads/Slack-4.dmg", 5);
    // In una cartella conta anche il file toccato per ultimo, dovunque sia.
    b.toccato_tra("Downloads/progetto/a/uno.bin", 9);
    let v = leggi(&b);
    let giorni = |nome: &str| (trova(&v, nome).arrivato - adesso()) / GIORNO;
    assert!((-1..=0).contains(&giorni("film.mp4")), "{}", giorni("film.mp4"));
    assert!((4..=5).contains(&giorni("Slack-4.dmg")));
    assert!((8..=9).contains(&giorni("progetto")));
}

#[test]
fn quello_che_non_si_puo_togliere_lo_dice_subito() {
    let b = banco();
    b.file("Downloads/Strumento.app/Contents/x", MB);
    b.file("Downloads/Foto.photoslibrary/x", MB);
    b.file("Downloads/.cartella/x", MB);
    let v = leggi(&b);
    assert_eq!(trova(&v, "Strumento.app").fermo, Some(Divieto::Protetto));
    assert_eq!(trova(&v, "Foto.photoslibrary").fermo, Some(Divieto::Protetto));
    assert!(v.iter().all(|s| s.via.file_name().unwrap() != ".cartella"), "le cose nascoste restano fuori dall'elenco");
    // Una Download spostata fuori dalla cartella personale si guarda, ma da qui non si toglie.
    let fuori = b.via("Documents").parent().unwrap().parent().unwrap().join("altrove");
    fs::create_dir_all(&fuori).unwrap();
    fs::write(fuori.join("x.zip"), b"x").unwrap();
    let v = elenco(&fuori, &b.posti, &LettoreNormale, &Controllo::default()).unwrap().unwrap().voci;
    assert_eq!(v[0].fermo, Some(Divieto::NonPermesso));
}

#[test]
fn si_puo_annullare() {
    let b = banco();
    let c = Controllo::default();
    c.annulla();
    assert!(elenco(&b.via("Downloads"), &b.posti, &LettoreNormale, &c).unwrap().is_none());
}

fn app(nomi: &[&str]) -> Vec<Installata> {
    nomi.iter().map(|n| Installata { nome: n.to_string(), ..Default::default() }).collect()
}

#[test]
fn riconosce_l_installer_dal_nome() {
    let ho = app(&["Slack", "Google Chrome", "Visual Studio Code", "Microsoft Teams", "7-Zip 23.01 (x64)", "Mozilla Firefox (x64 it)", "1Password"]);
    for (file, atteso) in [
        ("Slack-4.39.95-macOS.dmg", "Slack"),
        ("GoogleChrome.dmg", "Google Chrome"),
        ("VisualStudioCodeSetup-x64-1.90.0.exe", "Visual Studio Code"),
        ("Microsoft_Teams_osx.pkg", "Microsoft Teams"),
        ("7z2301-x64.msi", ""),
        ("7-Zip-x64.msi", "7-Zip 23.01 (x64)"),
        ("Mozilla Firefox Setup 128.0.exe", "Mozilla Firefox (x64 it)"),
        ("1Password Installer.exe", "1Password"),
    ] {
        assert_eq!(installer_di(file, &ho), (!atteso.is_empty()).then_some(atteso), "{file}");
    }
}

#[test]
fn un_nome_generico_non_indovina() {
    // Le app di prova hanno nomi che, tolte le parole di contorno, restano vuoti o quasi.
    let ho = app(&["Setup", "Installer", "Go", "Slack"]);
    for file in ["setup.exe", "installer.dmg", "Install-x64.msi", "go1.22.pkg", "Slack.zip", "slack-note.pdf", "Slackware.exe", "4.2.exe"] {
        assert_eq!(installer_di(file, &ho), None, "{file}");
    }
}
