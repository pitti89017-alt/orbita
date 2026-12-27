use orbita_bench::{Atteso, Ricetta, genera};
use std::{fs, path::Path};

fn conta(d: &Path, a: &mut (u64, u64)) {
    for v in fs::read_dir(d).unwrap() {
        let v = v.unwrap();
        let t = v.file_type().unwrap();
        if t.is_dir() {
            a.1 += 1;
            conta(&v.path(), a);
        } else if t.is_file() {
            a.0 += 1;
        }
    }
}

#[test]
fn crea_quanti_file_dice() {
    let d = tempfile::tempdir().unwrap();
    let atteso = genera(d.path(), Ricetta { file: 500, seme: 1 }).unwrap();
    let mut trovati = (0, 0);
    conta(d.path(), &mut trovati);
    // Gli hard link sono nomi in più dello stesso file.
    assert_eq!(trovati, (atteso.file + atteso.nomi_in_piu, atteso.cartelle));
    assert_eq!(atteso.file, 500);
    assert!(atteso.nomi_in_piu > 0);
}

#[test]
fn lo_stesso_seme_da_lo_stesso_risultato() {
    let (a, b, c) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let r = |d: &Path, seme| -> Atteso { genera(d, Ricetta { file: 300, seme }).unwrap() };
    let primo = r(a.path(), 7);
    assert_eq!(primo, r(b.path(), 7));
    assert_ne!(primo.logica, r(c.path(), 8).logica);
}

#[test]
fn non_scrive_in_una_cartella_che_contiene_gia_qualcosa() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("mio.txt"), "importante").unwrap();
    assert!(genera(d.path(), Ricetta { file: 10, seme: 1 }).is_err());
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}
