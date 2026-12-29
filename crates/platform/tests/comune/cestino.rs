//! Le prove del Cestino, uguali sui tre sistemi. Usano quello vero, e per questo partono solo con `ORBITA_CESTINO_VERO=1`:
//! cioè sulle macchine di GitHub, mai sul computer di qualcuno.

use super::{CestinoDiSistema, guarda};
use orbita_platform::{Cestino, IdFile, Rifiuto};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{Barrier, Mutex, MutexGuard},
    time::{Duration, Instant, SystemTime},
};

/// Le prove usano tutte lo stesso Cestino: una alla volta.
static UNA_ALLA_VOLTA: Mutex<()> = Mutex::new(());

pub fn si_puo() -> Option<MutexGuard<'static, ()>> {
    if std::env::var_os("ORBITA_CESTINO_VERO").is_none() {
        println!("saltata: serve ORBITA_CESTINO_VERO=1");
        return None;
    }
    Some(UNA_ALLA_VOLTA.lock().unwrap_or_else(|e| e.into_inner()))
}

pub fn casa() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let via = d.path().canonicalize().unwrap();
    let via = via.to_str().unwrap().strip_prefix(r"\\?\").map_or(via.clone(), PathBuf::from);
    (d, via)
}

pub fn id(via: &Path) -> IdFile {
    guarda(via).unwrap().unwrap().voce.id.unwrap()
}

/// Ogni cosa che c'è in quel posto, con date e contenuto. I collegamenti si vedono, ma non si seguono.
pub fn albero(via: &Path) -> BTreeMap<PathBuf, (Option<Vec<u8>>, SystemTime)> {
    let (mut tutto, mut da_vedere) = (BTreeMap::new(), vec![via.to_path_buf()]);
    while let Some(v) = da_vedere.pop() {
        let m = v.symlink_metadata().unwrap();
        tutto.insert(v.strip_prefix(via).unwrap().to_path_buf(), (m.is_file().then(|| fs::read(&v).unwrap()), m.modified().unwrap()));
        if m.is_dir() {
            da_vedere.extend(fs::read_dir(&v).unwrap().map(|f| f.unwrap().path()));
        }
    }
    tutto
}

pub fn cartella(via: &Path) {
    fs::create_dir_all(via.join("sotto/ancora")).unwrap();
    for i in 0..5 {
        fs::write(via.join(format!("sotto/f{i}")), format!("contenuto {i}")).unwrap();
    }
    fs::write(via.join("sotto/ancora/perché 🪐"), "x").unwrap();
}

#[test]
fn va_e_torna_uguale() {
    let Some(_solo) = si_puo() else { return };
    CestinoDiSistema.pronto().unwrap();
    let (_d, casa) = casa();
    let lunga = casa.join("lunga");
    let in_fondo = (0..5).fold(lunga.clone(), |v, i| v.join(format!("{i}{}", "x".repeat(60))));
    fs::create_dir_all(&in_fondo).unwrap();
    fs::write(in_fondo.join("file"), "in fondo").unwrap();
    let cosa = casa.join("cartella");
    cartella(&cosa);
    fs::create_dir(casa.join("vuota")).unwrap();
    let mut prove = vec![in_fondo.join("file"), lunga, cosa, casa.join("vuota")];
    for (nome, testo) in [("perché 🪐 & 'x' %PATH% $(id).txt", "ciao"), ("-rf", "x"), (".nascosto", "x"), ("vuoto", ""), ("collegamento.lnk", "non lo è")] {
        fs::write(casa.join(nome), testo).unwrap();
        prove.push(casa.join(nome));
    }
    for via in prove {
        let (chi, prima) = (id(&via), albero(&via));
        let dove = CestinoDiSistema.sposta(&via).unwrap_or_else(|e| panic!("{via:?}: {e:?}"));
        assert!(via.symlink_metadata().is_err(), "{via:?} è ancora al suo posto");
        assert_eq!((CestinoDiSistema.chi(&dove).unwrap(), &albero(&dove)), (Some(chi), &prima), "{via:?} nel Cestino");
        // Il percorso può cambiare scrittura: su alcuni Mac «é» torna in due pezzi. Conta chi c'è.
        let trovata = CestinoDiSistema.cerca(chi, &via).unwrap_or_else(|| panic!("{via:?} non si ritrova"));
        assert_eq!(CestinoDiSistema.chi(&trovata).unwrap(), Some(chi), "{trovata:?}");
        CestinoDiSistema.rimetti(&dove, &via).unwrap_or_else(|e| panic!("{via:?}: {e:?}"));
        assert_eq!((id(&via), albero(&via)), (chi, prima), "{via:?} dopo il ritorno");
        assert_eq!((CestinoDiSistema.chi(&dove).unwrap(), CestinoDiSistema.cerca(chi, &via)), (None, None));
    }
}

#[test]
fn due_cose_con_lo_stesso_nome_non_si_confondono() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let via = casa.join("stesso nome.txt");
    let messi: Vec<_> = ["primo", "secondo"]
        .map(|testo| {
            fs::write(&via, testo).unwrap();
            let chi = id(&via);
            (testo, chi, CestinoDiSistema.sposta(&via).unwrap())
        })
        .into();
    for (testo, chi, dove) in &messi {
        assert_eq!(CestinoDiSistema.cerca(*chi, &via).as_ref(), Some(dove));
        assert_eq!(fs::read_to_string(dove).unwrap(), *testo);
        CestinoDiSistema.elimina(dove).unwrap();
        assert!(dove.symlink_metadata().is_err() && CestinoDiSistema.cerca(*chi, &via).is_none());
    }
}

#[test]
fn rimettere_non_scrive_mai_sopra() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    for tipo in ["file", "cartella"] {
        for altro in ["un file", "una cartella", "una cartella vuota"] {
            let via = casa.join(format!("{tipo} contro {altro}"));
            if tipo == "file" { fs::write(&via, "vecchio").unwrap() } else { cartella(&via) }
            let (chi, vecchio) = (id(&via), albero(&via));
            let dove = CestinoDiSistema.sposta(&via).unwrap();
            match altro {
                "un file" => fs::write(&via, "nuovo").unwrap(),
                "una cartella" => cartella(&via),
                _ => fs::create_dir(&via).unwrap(),
            }
            let nuovo = albero(&via);
            let esito = CestinoDiSistema.rimetti(&dove, &via);
            assert!(matches!(esito, Err(Rifiuto::Occupato)), "{via:?}: {esito:?}");
            assert_eq!((albero(&via), albero(&dove), CestinoDiSistema.chi(&dove).unwrap()), (nuovo, vecchio, Some(chi)), "{via:?}");
            CestinoDiSistema.elimina(&dove).unwrap();
        }
    }
    // La cartella in cui stava non c'è più: non si ricrea, e la cosa resta nel Cestino.
    // Con la barra del sistema: la shell di Windows non accetta l'altra.
    let via = casa.join("sparita").join("file");
    fs::create_dir(casa.join("sparita")).unwrap();
    fs::write(&via, "x").unwrap();
    let dove = CestinoDiSistema.sposta(&via).unwrap();
    fs::remove_dir(casa.join("sparita")).unwrap();
    assert!(matches!(CestinoDiSistema.rimetti(&dove, &via), Err(Rifiuto::Sparito)));
    assert!(dove.exists() && !casa.join("sparita").exists());
    CestinoDiSistema.elimina(&dove).unwrap();
}

/// Chrome può ricreare la sua cache proprio mentre Orbita la rimette a posto.
#[test]
fn se_il_posto_si_occupa_nello_stesso_momento_vince_uno_solo() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let mut rimessi = 0;
    for giro in 0..60 {
        let via = casa.join(format!("conteso {giro}"));
        fs::write(&via, "vecchio").unwrap();
        let dove = CestinoDiSistema.sposta(&via).unwrap();
        let via_insieme = Barrier::new(2);
        let (creato, rimesso) = std::thread::scope(|s| {
            let altro = s.spawn(|| {
                via_insieme.wait();
                // Un ritardo diverso ogni volta, da un milionesimo di secondo a 16 millesimi: prima o poi si capita nel mezzo.
                let (inizio, ritardo) = (Instant::now(), Duration::from_micros(1 << (giro / 4)));
                while inizio.elapsed() < ritardo {}
                fs::OpenOptions::new().write(true).create_new(true).open(&via).and_then(|mut f| io::Write::write_all(&mut f, b"nuovo"))
            });
            via_insieme.wait();
            let rimesso = CestinoDiSistema.rimetti(&dove, &via);
            (altro.join().unwrap().is_ok(), rimesso)
        });
        match rimesso {
            Ok(()) => {
                assert!(!creato && fs::read_to_string(&via).unwrap() == "vecchio", "giro {giro}: due vincitori");
                rimessi += 1;
            }
            Err(Rifiuto::Occupato) => {
                assert!(creato && fs::read_to_string(&via).unwrap() == "nuovo" && fs::read_to_string(&dove).unwrap() == "vecchio", "giro {giro}");
                CestinoDiSistema.elimina(&dove).unwrap();
            }
            Err(e) => panic!("giro {giro}: {e:?}"),
        }
    }
    println!("rimessi {rimessi} su 60");
}

#[test]
fn fuori_dal_cestino_non_si_tocca_niente() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let fuori = casa.join("fuori");
    cartella(&fuori);
    let via = casa.join("nel cestino");
    cartella(&via);
    let dove = CestinoDiSistema.sposta(&via).unwrap();
    let cestino = dove.parent().unwrap();
    let (prima, nel_cestino) = (albero(&fuori), albero(&dove));
    let giro = cestino.join("..").join(cestino.file_name().unwrap()).join(dove.file_name().unwrap());
    let esce = dove.join("..").join("..");
    for no in [&fuori, &casa, cestino, cestino.parent().unwrap(), &dove.join("sotto"), &dove.join("sotto/f1"), &giro, &esce, Path::new(""), Path::new("/"), Path::new("fuori")] {
        assert!(matches!(CestinoDiSistema.elimina(no), Err(Rifiuto::Altro(_))), "elimina {no:?}");
        assert!(matches!(CestinoDiSistema.rimetti(no, &casa.join("altrove")), Err(Rifiuto::Altro(_))), "rimetti {no:?}");
    }
    assert_eq!((albero(&fuori), albero(&dove), casa.join("altrove").exists()), (prima, nel_cestino, false));
    CestinoDiSistema.elimina(&dove).unwrap();
    assert!(matches!(CestinoDiSistema.elimina(&dove), Err(Rifiuto::Sparito)));
}

#[test]
fn eliminare_non_segue_i_link() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let foto = casa.join("foto");
    cartella(&foto);
    let prima = albero(&foto);
    let via = casa.join("cache");
    cartella(&via);
    collega(&foto, &via.join("sotto/porta"));
    // Un file di sola lettura non deve fermare tutto a metà.
    let mut p = fs::metadata(via.join("sotto/f1")).unwrap().permissions();
    p.set_readonly(true);
    fs::set_permissions(via.join("sotto/f1"), p.clone()).unwrap();
    let solo = casa.join("sola lettura");
    fs::write(&solo, "x").unwrap();
    fs::set_permissions(&solo, p).unwrap();
    for via in [via, solo] {
        let dove = CestinoDiSistema.sposta(&via).unwrap();
        CestinoDiSistema.elimina(&dove).unwrap_or_else(|e| panic!("{via:?}: {e:?}"));
        assert!(dove.symlink_metadata().is_err());
    }
    assert_eq!(albero(&foto), prima);
}

#[cfg(unix)]
fn collega(vera: &Path, porta: &Path) {
    std::os::unix::fs::symlink(vera, porta).unwrap();
}

/// Una junction: su Windows la può creare chiunque.
#[cfg(windows)]
fn collega(vera: &Path, porta: &Path) {
    let fatto = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(porta.to_str().unwrap().replace('/', "\\")).arg(vera).output().unwrap();
    assert!(fatto.status.success(), "{fatto:?}");
}

#[test]
fn quello_che_non_c_e_e_sparito() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    assert!(matches!(CestinoDiSistema.sposta(&casa.join("mai visto")), Err(Rifiuto::Sparito)));
}
