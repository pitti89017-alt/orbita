#![cfg(target_os = "macos")]

use orbita_platform_macos::{fili, uso};
use std::{
    hint::black_box,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const MB: u64 = 1 << 20;

#[test]
fn la_memoria_liberata_non_si_conta_piu() {
    let adesso = || uso(std::process::id()).unwrap().memoria;
    let prima = adesso();
    let tanta = black_box(vec![7_u8; 128 * MB as usize]);
    let piena = adesso();
    drop(tanta);
    let dopo = adesso();
    println!("prima {} MB, piena {} MB, dopo {} MB", prima / MB, piena / MB, dopo / MB);
    assert!(piena >= prima + 120 * MB, "{prima} {piena}");
    assert!(dopo <= piena - 120 * MB, "{piena} {dopo}");
}

/// La finestra la disegnano altri processi: si devono poter misurare anche quelli.
#[test]
fn si_misura_anche_un_altro_programma_dello_stesso_utente() {
    let mut altro = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    thread::sleep(Duration::from_millis(300));
    let u = uso(altro.id());
    altro.kill().unwrap();
    altro.wait().unwrap();
    assert!(u.is_some_and(|u| u.memoria > 0 && u.memoria < 50 * MB), "{u:?}");
    assert_eq!(uso(altro.id()), None, "un programma finito non ha più memoria");
}

#[test]
fn il_thread_che_lavora_si_riconosce_dal_nome() {
    let gira = thread::Builder::new().name("gira".into()).spawn(|| {
        let fino = Instant::now() + Duration::from_millis(600);
        while Instant::now() < fino {
            black_box(0);
        }
    });
    let cerca = || fili().into_iter().find(|f| f.nome == "gira").unwrap().usato;
    thread::sleep(Duration::from_millis(100));
    let prima = cerca();
    thread::sleep(Duration::from_millis(300));
    let usato = cerca() - prima;
    gira.unwrap().join().unwrap();
    // Il computer può essere occupato: basta che sia un tempo vero, nell'unità giusta.
    assert!(usato > Duration::from_millis(30) && usato < Duration::from_millis(600), "{usato:?}");
    assert_eq!(fili()[0].nome, "principale");
}
