//! La cartella Download: si guarda, e basta.

mod comune;

use comune::{Banco, GIORNO, MB, Scena, adesso, ora, prova::Prova};
use orbita_core::{
    Controllo,
    download::{Categoria, Scaricato, anteprima, categoria, elenco, installer_di},
    pulizia::{Divieto, Esito, NientePiano, Protetti, Salto, Sistema, rimetti},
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
        ("zip.exe", ""),
        ("zip-3.0-setup.exe", ""),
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

#[test]
fn da_download_si_toglie_solo_quello_che_era_in_elenco() {
    let mut p = Prova::con_scena(Scena::oggi(banco()));
    let voci = leggi(&p.s.b);
    let prova = |scelti: &[usize]| anteprima(&voci, scelti, &p.s.protetti, &ora(&[]), &Controllo::default());
    assert_eq!(prova(&[voci.len()]).unwrap_err(), NientePiano::NumeroInventato);
    let piano = prova(&[2, 0, 2]).unwrap();
    assert_eq!(piano.voci.iter().map(|v| (v.nodo.0, &v.via, v.salto.clone())).collect::<Vec<_>>(), [(0, &voci[0].via, None), (2, &voci[2].via, None)]);
    assert!(piano.voci.iter().all(|v| v.regola.is_none() && v.peso > 0 && v.libera > 0));

    let r = p.esegui(piano);
    assert_eq!(r.voci.iter().map(|v| v.esito.clone()).collect::<Vec<_>>(), [Esito::NelCestino, Esito::NelCestino]);
    assert!(!voci[0].via.exists() && voci[1].via.exists() && !voci[2].via.exists());
    // Dal Registro si rimette a posto.
    rimetti(r.operazione.unwrap(), &p.cestino, &mut p.registro, &Controllo::default(), adesso(), &|_| ()).unwrap();
    assert!(voci.iter().all(|v| v.via.exists()));
}

#[test]
fn quello_che_e_cambiato_dall_elenco_si_salta() {
    let b = banco();
    b.file("Downloads/vecchia/x", MB);
    let protetti = Protetti::con(&b.posti, &[]);
    let voci = leggi(&b);
    let di = |nome: &str| voci.iter().position(|v| v.via.file_name().unwrap() == nome).unwrap();
    // Riscritto, sparito, e una cartella al posto di un'altra con lo stesso nome.
    b.file("Downloads/film.mp4", 2 * MB);
    fs::remove_file(b.via("Downloads/Slack-4.dmg")).unwrap();
    fs::rename(b.via("Downloads/vecchia"), b.via("Documents/vecchia")).unwrap();
    b.file("Downloads/vecchia/x", MB);
    // Una cartella con qualcosa in più dentro è sempre lei: il peso nuovo si vede nell'anteprima.
    b.file("Downloads/progetto/nuovo", 2 * MB);

    let scelti = [di("film.mp4"), di("Slack-4.dmg"), di("vecchia"), di("progetto")];
    let piano = anteprima(&voci, &scelti, &protetti, &ora(&[]), &Controllo::default()).unwrap();
    let voce = |nome: &str| piano.voci.iter().find(|v| v.nodo.0 as usize == di(nome)).unwrap();
    assert_eq!(voce("film.mp4").salto, Some(Salto::Cambiato));
    assert_eq!(voce("Slack-4.dmg").salto, Some(Salto::Sparito));
    assert_eq!(voce("vecchia").salto, Some(Salto::Cambiato));
    assert_eq!(voce("progetto").salto, None);
    assert!(voce("progetto").peso >= 4 * MB);
    assert_eq!((voce("film.mp4").libera, voce("film.mp4").identita), (0, None));
}

#[test]
fn quello_fermo_resta_fermo_anche_se_il_numero_arriva_lo_stesso() {
    let b = banco();
    b.file("Downloads/Strumento.app/Contents/x", MB);
    // Dentro una cartella che si potrebbe togliere c'è una chiave: la cartella resta.
    b.file("Downloads/chiavi/.ssh/id", 100);
    let protetti = Protetti::con(&b.posti, &[]);
    let voci = leggi(&b);
    let di = |nome: &str| voci.iter().position(|v| v.via.file_name().unwrap() == nome).unwrap();
    let piano = anteprima(&voci, &[di("Strumento.app"), di("chiavi")], &protetti, &ora(&[]), &Controllo::default()).unwrap();
    assert!(piano.voci.iter().all(|v| matches!(v.salto, Some(Salto::Vietato(_)))), "{:?}", piano.voci.iter().map(|v| &v.salto).collect::<Vec<_>>());

    let c = Controllo::default();
    c.annulla();
    assert_eq!(anteprima(&voci, &[di("film.mp4")], &protetti, &ora(&[]), &c).unwrap_err(), NientePiano::Annullato);
}
