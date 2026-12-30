//! Lanciare un programma del sistema: senza shell, con argomenti che arrivano come sono.
#![cfg(unix)]

use orbita_platform::comando::{Guasto, chiedi, ordina};
use std::{
    path::Path,
    time::{Duration, Instant},
};

const POCO: Duration = Duration::from_millis(200);
const TANTO: Duration = Duration::from_secs(20);

fn sh(cosa: &str, pazienza: Duration) -> Result<orbita_platform::comando::Uscita, Guasto> {
    chiedi(Path::new("/bin/sh"), &["-c", cosa], pazienza)
}

#[test]
fn il_percorso_deve_essere_assoluto() {
    // Senza percorso il sistema cercherebbe il programma in giro, e potrebbe trovarne un altro con lo stesso nome.
    assert!(matches!(chiedi(Path::new("sh"), &["-c", "exit 0"], TANTO), Err(Guasto::NonCe)));
    assert!(matches!(ordina(Path::new("sh"), &["-c", "exit 0"], TANTO), Err(Guasto::NonCe)));
    assert!(matches!(chiedi(Path::new("/non/esiste"), &[], TANTO), Err(Guasto::NonCe)));
}

#[test]
fn risposta_errori_e_codice_arrivano_separati() {
    let u = sh("echo fuori; echo male >&2; exit 7", TANTO).unwrap();
    assert_eq!((u.codice, &u.testo[..], &u.errori[..]), (7, &b"fuori\n"[..], &b"male\n"[..]));
}

#[test]
fn un_argomento_con_spazi_e_virgolette_resta_uno() {
    let strano = "a b\"c' $(touch /tmp/no) ; rm -rf *\n--all";
    // `printf` di sistema, non quello della shell: riceve l'argomento e lo riscrive.
    let printf = ["/usr/bin/printf", "/bin/printf"].map(Path::new).into_iter().find(|p| p.exists()).unwrap();
    let u = chiedi(printf, &["%s", strano], TANTO).unwrap();
    assert_eq!((u.codice, &u.testo[..]), (0, strano.as_bytes()));
}

#[test]
fn una_risposta_piu_grande_del_tubo_non_blocca() {
    // Un tubo tiene 64 KB: chi non lo svuota mentre il programma scrive, aspetta per sempre.
    let u = sh("head -c 3000000 /dev/zero; head -c 300000 /dev/zero >&2", TANTO).unwrap();
    assert_eq!((u.codice, u.testo.len(), u.errori.len()), (0, 3_000_000, 300_000));
}

#[test]
fn una_risposta_senza_fine_non_riempie_la_memoria() {
    let u = sh("head -c 40000000 /dev/zero", TANTO).unwrap();
    assert_eq!((u.codice, u.testo.len()), (0, 16 << 20));
}

#[test]
fn il_programma_non_vede_l_ambiente_di_orbita() {
    // SAFETY: nessun altro test di questo file legge o cambia l'ambiente.
    unsafe { std::env::set_var("ORBITA_SEGRETO", "x") };
    let testo = String::from_utf8(sh("env", TANTO).unwrap().testo).unwrap();
    assert!(!testo.contains("ORBITA_SEGRETO") && !testo.contains("CARGO"), "{testo}");
    assert!(testo.contains("LANG=C"));
}

#[test]
fn una_lettura_lenta_si_ferma() {
    let d = tempfile::tempdir().unwrap();
    let fine = d.path().join("fine");
    let inizio = Instant::now();
    let r = sh(&format!("sleep 1; echo > '{}'", fine.display()), POCO);
    assert!(matches!(r, Err(Guasto::Lento)), "{r:?}");
    assert!(inizio.elapsed() < Duration::from_millis(900));
    std::thread::sleep(Duration::from_millis(1300));
    assert!(!fine.exists());
}

#[test]
fn un_azione_lenta_arriva_in_fondo() {
    let d = tempfile::tempdir().unwrap();
    let fine = d.path().join("fine");
    let cosa = format!("sleep 0.6; echo ancora vivo; echo > '{}'", fine.display());
    let r = ordina(Path::new("/bin/sh"), &["-c", &cosa], POCO);
    assert!(matches!(r, Err(Guasto::Lento)), "{r:?}");
    assert!(!fine.exists());
    // Scrive ancora dopo che si è smesso di aspettarla: se il tubo fosse chiuso, morirebbe lì.
    let inizio = Instant::now();
    while !fine.exists() {
        assert!(inizio.elapsed() < TANTO);
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn un_nipote_che_resta_aperto_non_fa_aspettare_per_sempre() {
    // Il programma finisce, ma ne ha lasciato un altro che tiene aperto il tubo.
    let inizio = Instant::now();
    let u = sh("echo ecco; sleep 5 & exit 0", TANTO).unwrap();
    assert_eq!((u.codice, &u.testo[..]), (0, &b"ecco\n"[..]));
    assert!(inizio.elapsed() < Duration::from_secs(4));
}
