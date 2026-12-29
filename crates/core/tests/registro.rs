//! Il registro: cosa ha spostato Orbita, e dove si trova. Dev'essere vero anche se l'app si interrompe a metà.
mod comune;

use comune::{Banco, CestinoDiProva, MB};
use orbita_core::{
    Controllo, Guasto,
    pulizia::{Nuova, Registro, Sistema, Stato, VoceRegistro, chi_c_e, elimina},
};
use orbita_platform::{Cestino, IdFile};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn nuova<'a>(via: &'a Path, regola: Option<&'a str>) -> Nuova<'a> {
    Nuova { via, regola, id: chi_c_e(via).unwrap().unwrap(), cartella: via.is_dir(), peso: 5, libera: 3 }
}

fn unica(r: &Registro) -> VoceRegistro {
    let mut o = r.operazioni().unwrap();
    assert_eq!((o.len(), o[0].voci.len()), (1, 1));
    o.remove(0).voci.remove(0)
}

#[test]
fn quello_che_si_scrive_si_ritrova() {
    let b = Banco::nuovo(Sistema::Macos);
    let dove = b.radice.join("registro.db");
    let (uno, due) = (b.file("{cache}/perché 🪐/x", 9), b.file("Documents/film.mov", 9));
    let cartella = uno.parent().unwrap();
    {
        let mut r = Registro::apri(&dove).unwrap();
        assert!(!r.ricominciato() && r.operazioni().unwrap().is_empty());
        let prima = r.comincia(100).unwrap();
        let v = r.annota(prima, &nuova(cartella, Some("chrome-cache")), 101).unwrap();
        r.segna(v, Stato::NelCestino, Some(Path::new("/cestino/x")), 102).unwrap();
        let seconda = r.comincia(200).unwrap();
        let v = r.annota(seconda, &nuova(&due, None), 201).unwrap();
        r.salta(v, "app-aperta", Some("Google Chrome"), 202).unwrap();
        assert!(prima != seconda);
    }
    let o = Registro::apri(&dove).unwrap().operazioni().unwrap();
    // Dalla più recente.
    assert_eq!(o.iter().map(|o| o.quando).collect::<Vec<_>>(), [200, 100]);
    let (saltata, spostata) = (&o[0].voci[0], &o[1].voci[0]);
    assert_eq!((spostata.via.as_path(), spostata.regola.as_deref(), spostata.id, spostata.cartella), (cartella, Some("chrome-cache"), chi_c_e(cartella).unwrap().unwrap(), true));
    assert_eq!((spostata.stato, spostata.dove.as_deref(), spostata.peso, spostata.libera, spostata.quando), (Stato::NelCestino, Some(Path::new("/cestino/x")), 5, 3, 102));
    assert_eq!((saltata.stato, saltata.regola.as_deref(), saltata.cartella, saltata.dove.as_deref()), (Stato::Saltato, None, false, None));
    assert_eq!(saltata.perche, Some(("app-aperta".to_string(), Some("Google Chrome".to_string()))));
}

#[test]
fn registro_rovinato_si_mette_da_parte() {
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("registro.db");
    fs::write(&dove, "non sono un registro").unwrap();
    let mut r = Registro::apri(&dove).unwrap();
    assert!(r.ricominciato());
    r.comincia(1).unwrap();
    let tenuto = fs::read_dir(d.path()).unwrap().map(|f| f.unwrap().path()).find(|f| f.to_str().unwrap().contains("rovinato")).unwrap();
    assert_eq!(fs::read(tenuto).unwrap(), b"non sono un registro");
}

/// Un registro che non si può scrivere si deve vedere prima di spostare qualcosa: qui si prova che non fa finta di niente.
#[test]
fn registro_pieno_o_bloccato_lo_dice() {
    let b = Banco::nuovo(Sistema::Macos);
    let via = b.file("{cache}/x", 9);
    let dove = b.radice.join("registro.db");
    let mut r = Registro::apri(&dove).unwrap();
    let op = r.comincia(1).unwrap();
    let altro = rusqlite::Connection::open(&dove).unwrap();
    altro.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let inizio = std::time::Instant::now();
    assert!(matches!(r.annota(op, &nuova(&via, None), 2), Err(Guasto::Disco(_))), "un altro programma lo tiene occupato");
    assert!(inizio.elapsed().as_secs() < 10);
    altro.execute_batch("ROLLBACK").unwrap();
    r.annota(op, &nuova(&via, None), 2).unwrap();
}

#[cfg(unix)]
#[test]
fn solo_l_utente_puo_leggere_il_registro() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let dove = d.path().join("registro.db");
    let mut r = Registro::apri(&dove).unwrap();
    r.comincia(1).unwrap();
    assert_eq!(fs::metadata(&dove).unwrap().permissions().mode() & 0o777, 0o600);
}

const RADICE: &str = "ORBITA_PROVA_REGISTRO";
const PUNTO: &str = "ORBITA_PROVA_PUNTO";

/// Non è una prova: è il programma che `interrotto_in_ogni_punto_si_sa_dov_e_ogni_file` avvia, e che muore nel punto chiesto.
#[test]
#[ignore = "lo avvia un'altra prova"]
fn figlio_che_muore_a_meta() {
    let (Some(radice), Ok(punto)) = (std::env::var_os(RADICE).map(PathBuf::from), std::env::var(PUNTO)) else { return };
    let muori = |qui: &str| {
        if qui == punto {
            std::process::abort();
        }
    };
    let cestino = CestinoDiProva::nuovo(radice.join("Cestino"));
    let mut r = Registro::apri(&radice.join("registro.db")).unwrap();
    let via = radice.join("casa/cosa");
    let op = r.comincia(1).unwrap();
    muori("prima di annotare");
    let v = r.annota(op, &nuova(&via, None), 2).unwrap();
    muori("prima di spostare");
    let dove = cestino.sposta(&via).unwrap();
    muori("dopo aver spostato");
    r.segna(v, Stato::NelCestino, Some(&dove), 3).unwrap();
    muori("nel Cestino");
    if punto == "dopo aver rimesso" {
        cestino.rimetti(&dove, &via).unwrap();
        muori("dopo aver rimesso");
    }
    r.segna(v, Stato::Elimino, Some(&dove), 4).unwrap();
    muori("prima di eliminare");
    fs::remove_file(dove.join("uno")).unwrap();
    muori("a metà eliminazione");
    cestino.elimina(&dove).unwrap();
    muori("dopo aver eliminato");
    unreachable!("{punto} non esiste");
}

#[test]
fn interrotto_in_ogni_punto_si_sa_dov_e_ogni_file() {
    let casi = [
        ("prima di annotare", None),
        ("prima di spostare", Some((Stato::Saltato, true, false))),
        ("dopo aver spostato", Some((Stato::NelCestino, false, true))),
        ("nel Cestino", Some((Stato::NelCestino, false, true))),
        ("dopo aver rimesso", Some((Stato::Rimesso, true, false))),
        ("prima di eliminare", Some((Stato::Elimino, false, true))),
        ("a metà eliminazione", Some((Stato::Elimino, false, true))),
        ("dopo aver eliminato", Some((Stato::Eliminato, false, false))),
    ];
    for (punto, atteso) in casi {
        let d = tempfile::tempdir().unwrap();
        let radice = orbita_core::pulizia::percorso_vero(d.path()).unwrap();
        let via = radice.join("casa/cosa");
        fs::create_dir_all(&via).unwrap();
        fs::write(via.join("uno"), "1").unwrap();
        fs::write(via.join("due"), "2").unwrap();
        // Nel Cestino c'è già una cosa con lo stesso nome.
        fs::create_dir_all(radice.join("Cestino/cosa")).unwrap();
        let morto = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "figlio_che_muore_a_meta", "--ignored"])
            .envs([(RADICE, radice.as_os_str()), (PUNTO, punto.as_ref())])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(!morto.success(), "{punto}");

        let cestino = CestinoDiProva::nuovo(radice.join("Cestino"));
        let mut r = Registro::apri(&radice.join("registro.db")).unwrap();
        r.riconcilia(&cestino, 9).unwrap();
        let Some((stato, a_posto, nel_cestino)) = atteso else {
            assert!(r.operazioni().unwrap().iter().all(|o| o.voci.is_empty()) && via.exists());
            continue;
        };
        let v = unica(&r);
        assert_eq!((v.stato, via.exists(), v.dove.as_ref().is_some_and(|d| d.exists())), (stato, a_posto, nel_cestino), "{punto}");
        if nel_cestino {
            assert_eq!(v.dove, Some(radice.join("Cestino/cosa 2")), "{punto}");
        }
        // Rifarlo non cambia niente.
        r.riconcilia(&cestino, 10).unwrap();
        assert_eq!(unica(&r), v, "{punto}");
    }
}

#[test]
fn quello_che_succede_fuori_da_orbita_si_scopre() {
    let b = Banco::nuovo(Sistema::Macos);
    let cestino = CestinoDiProva::nuovo(b.radice.join("Cestino"));
    let mut r = Registro::apri(&b.radice.join("registro.db")).unwrap();
    let op = r.comincia(1).unwrap();
    let metti = |r: &mut Registro, nome: &str| {
        let via = b.file(&format!("{{cache}}/{nome}/x"), MB).parent().unwrap().to_path_buf();
        let v = r.annota(op, &nuova(&via, None), 2).unwrap();
        let dove = cestino.sposta(&via).unwrap();
        r.segna(v, Stato::NelCestino, Some(&dove), 3).unwrap();
        (via, dove)
    };
    let (_, svuotato) = metti(&mut r, "svuotato");
    let (torna, da) = metti(&mut r, "rimesso a mano");
    let (_, cambia) = metti(&mut r, "ha cambiato nome");
    let (_, rifatto) = metti(&mut r, "svuotato e rifatto");
    metti(&mut r, "ancora lì");
    fs::rename(da, torna).unwrap();
    fs::rename(&cambia, b.radice.join("Cestino/altro nome")).unwrap();
    // Un'altra cosa con lo stesso nome non è quella di Orbita.
    fs::rename(&rifatto, b.radice.join("via")).unwrap();
    fs::create_dir(&rifatto).unwrap();
    fs::remove_dir_all(svuotato).unwrap();

    r.riconcilia(&cestino, 9).unwrap();
    let voci = r.operazioni().unwrap().remove(0).voci;
    let stati: Vec<_> = voci.iter().map(|v| (v.via.file_name().unwrap().to_str().unwrap(), v.stato)).collect();
    assert_eq!(stati, [("svuotato", Stato::Svuotato), ("rimesso a mano", Stato::Rimesso), ("ha cambiato nome", Stato::NelCestino), ("svuotato e rifatto", Stato::Svuotato), ("ancora lì", Stato::NelCestino)]);
    assert_eq!(voci[2].dove, Some(b.radice.join("Cestino/altro nome")));
}

/// Su Mac basta togliere a Orbita il permesso: da lì in poi il Cestino sembra vuoto.
#[test]
fn se_il_cestino_non_si_lascia_guardare_resta_scritto_quello_che_si_sapeva() {
    let b = Banco::nuovo(Sistema::Macos);
    let cestino = CestinoDiProva::nuovo(b.radice.join("Cestino"));
    let mut r = Registro::apri(&b.radice.join("registro.db")).unwrap();
    let op = r.comincia(1).unwrap();
    for (nome, stato) in [("una", Stato::NelCestino), ("due", Stato::Elimino), ("tre", Stato::Previsto)] {
        let via = b.file(&format!("{{cache}}/{nome}/x"), MB).parent().unwrap().to_path_buf();
        let v = r.annota(op, &nuova(&via, None), 2).unwrap();
        let dove = cestino.sposta(&via).unwrap();
        r.segna(v, stato, (stato != Stato::Previsto).then_some(dove.as_path()), 3).unwrap();
    }
    let prima = r.operazioni().unwrap();
    fs::rename(&cestino.dove, b.radice.join("chiuso")).unwrap();
    r.riconcilia(&cestino, 9).unwrap();
    assert_eq!(r.operazioni().unwrap(), prima);
    // Quando si può guardare di nuovo, si capisce tutto.
    fs::rename(b.radice.join("chiuso"), &cestino.dove).unwrap();
    r.riconcilia(&cestino, 9).unwrap();
    assert_eq!(r.operazioni().unwrap()[0].voci.iter().map(|v| v.stato).collect::<Vec<_>>(), [Stato::NelCestino, Stato::Elimino, Stato::NelCestino]);
}

#[test]
fn quello_che_restava_di_un_eliminazione_si_puo_rimettere_a_mano() {
    let b = Banco::nuovo(Sistema::Macos);
    let cestino = CestinoDiProva::nuovo(b.radice.join("Cestino"));
    let mut r = Registro::apri(&b.radice.join("registro.db")).unwrap();
    let op = r.comincia(1).unwrap();
    let via = b.file("{cache}/una/x", MB).parent().unwrap().to_path_buf();
    let v = r.annota(op, &nuova(&via, None), 2).unwrap();
    let dove = cestino.sposta(&via).unwrap();
    r.segna(v, Stato::Elimino, Some(&dove), 3).unwrap();
    fs::rename(&dove, &via).unwrap();
    r.riconcilia(&cestino, 9).unwrap();
    assert_eq!(unica(&r).stato, Stato::Rimesso, "è lì: non è stata eliminata per sempre");
}

/// Su Mac il numero del disco cambia a ogni riavvio, e quello scritto nel registro è di prima. Su Windows non cambia mai.
#[test]
#[cfg(not(windows))]
fn dopo_un_riavvio_ogni_cosa_e_ancora_quella() {
    use orbita_core::pulizia::{Ritorno, rimetti};
    let b = Banco::nuovo(Sistema::Macos);
    let cestino = CestinoDiProva::nuovo(b.radice.join("Cestino"));
    let mut r = Registro::apri(&b.radice.join("registro.db")).unwrap();
    let op = r.comincia(1).unwrap();
    let metti = |r: &mut Registro, nome: &str, stato: Stato| {
        let via = b.file(&format!("{{cache}}/{nome}/x"), MB).parent().unwrap().to_path_buf();
        let mut n = nuova(&via, None);
        n.id.volume += 1;
        let v = r.annota(op, &n, 2).unwrap();
        let dove = cestino.sposta(&via).unwrap();
        r.segna(v, stato, (stato != Stato::Previsto).then_some(dove.as_path()), 3).unwrap();
        (via, dove)
    };
    metti(&mut r, "una", Stato::NelCestino);
    metti(&mut r, "a metà", Stato::Elimino);
    metti(&mut r, "interrotta", Stato::Previsto);
    let (_, da) = metti(&mut r, "altro nome", Stato::NelCestino);
    fs::rename(&da, b.radice.join("Cestino/cambiato")).unwrap();
    let (torna, da) = metti(&mut r, "rimessa a mano", Stato::NelCestino);
    fs::rename(da, torna).unwrap();
    r.riconcilia(&cestino, 9).unwrap();
    let stati = |r: &Registro| r.operazioni().unwrap().remove(0).voci.iter().map(|v| v.stato).collect::<Vec<_>>();
    assert_eq!(stati(&r), [Stato::NelCestino, Stato::Elimino, Stato::NelCestino, Stato::NelCestino, Stato::Rimesso]);

    let fatti = rimetti(op, &cestino, &mut r, &Controllo::default(), 10, &|_| ()).unwrap();
    assert!(fatti.iter().all(|v| v.esito == Ritorno::Fatto), "{fatti:?}");
    let fatti = elimina(op, &cestino, &mut r, &Controllo::default(), 11, &|| None, &|_| ()).unwrap().voci;
    assert!(fatti.iter().all(|v| v.esito == Ritorno::Fatto), "{fatti:?}");
    assert_eq!(stati(&r), [Stato::Rimesso, Stato::Eliminato, Stato::Rimesso, Stato::Rimesso, Stato::Rimesso]);
}

/// Quello che si deduce non vedendo una cosa può essere sbagliato: si riguarda, e non si dimentica dov'era.
#[test]
fn quello_che_sembrava_sparito_si_ritrova() {
    let b = Banco::nuovo(Sistema::Macos);
    let cestino = CestinoDiProva::nuovo(b.radice.join("Cestino"));
    let mut r = Registro::apri(&b.radice.join("registro.db")).unwrap();
    let op = r.comincia(1).unwrap();
    let altrove = b.radice.join("altrove");
    fs::create_dir(&altrove).unwrap();
    let casi = [("una", Stato::NelCestino, Stato::Svuotato), ("due", Stato::Elimino, Stato::Eliminato), ("tre", Stato::Previsto, Stato::NonSo), ("quattro", Stato::NelCestino, Stato::Svuotato)];
    let vie = casi.map(|(nome, stato, _)| {
        let via = b.file(&format!("{{cache}}/{nome}/x"), MB).parent().unwrap().to_path_buf();
        let v = r.annota(op, &nuova(&via, None), 2).unwrap();
        let dove = cestino.sposta(&via).unwrap();
        r.segna(v, stato, (stato != Stato::Previsto).then_some(dove.as_path()), 3).unwrap();
        fs::rename(&dove, altrove.join(nome)).unwrap();
        (via, dove)
    });
    let voci = |r: &Registro| r.operazioni().unwrap().remove(0).voci;
    for quando in [9, 10] {
        r.riconcilia(&cestino, quando).unwrap();
        assert_eq!(voci(&r).iter().map(|v| (v.stato, v.quando)).collect::<Vec<_>>(), casi.map(|(_, _, poi)| (poi, 9)));
    }
    assert_eq!(voci(&r)[0].dove.as_ref(), Some(&vie[0].1));
    for (nome, _, _) in &casi[..3] {
        fs::rename(altrove.join(nome), cestino.dove.join(nome)).unwrap();
    }
    fs::rename(altrove.join("quattro"), &vie[3].0).unwrap();
    r.riconcilia(&cestino, 11).unwrap();
    assert_eq!(voci(&r).iter().map(|v| v.stato).collect::<Vec<_>>(), [Stato::NelCestino, Stato::Elimino, Stato::NelCestino, Stato::Rimesso]);

    // Quello che Orbita ha eliminato davvero non si cerca più, nemmeno se in quel posto c'è altro.
    elimina(op, &cestino, &mut r, &Controllo::default(), 12, &|| None, &|_| ()).unwrap();
    let prima = voci(&r);
    assert!(prima[..3].iter().all(|v| (v.stato, &v.dove) == (Stato::Eliminato, &None)), "{prima:?}");
}

/// L'intestazione è buona, ma dentro è rovinato: SQLite se ne accorge solo quando ci arriva.
#[test]
fn registro_rovinato_dentro_si_mette_da_parte() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("registro.db");
    let mut r = Registro::apri(&file).unwrap();
    let op = r.comincia(1).unwrap();
    for i in 0..200 {
        let via = PathBuf::from(format!("/una/cartella con un nome lungo {i}"));
        r.annota(op, &Nuova { via: &via, regola: None, id: IdFile { volume: 1, file: i }, cartella: true, peso: 1, libera: 1 }, 1).unwrap();
    }
    drop(r);
    let mut byte = fs::read(&file).unwrap();
    assert!(byte.len() > 5 * 4096);
    byte[3 * 4096..].iter_mut().for_each(|b| *b = 0xAA);
    fs::write(&file, byte).unwrap();

    let mut r = Registro::apri(&file).unwrap();
    assert!(r.ricominciato());
    assert!(r.operazioni().unwrap().is_empty());
    r.comincia(2).unwrap();
    // Quello rovinato non si butta.
    assert!(fs::read_dir(d.path()).unwrap().any(|v| v.unwrap().file_name().to_string_lossy().contains(".rovinato-")));
}
