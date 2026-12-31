//! La disinstallazione col Cestino vero di macOS, con un'app finta. Solo con `ORBITA_CESTINO_VERO=1`, cioè sulle macchine di GitHub.
#![cfg(target_os = "macos")]

use orbita_core::{
    Controllo,
    app::{DaTogliere, anteprima},
    cestino_del_sistema,
    pulizia::{Adesso, Esito, Posti, Protetti, Registro, Ritorno, esegui, rimetti},
};
use orbita_platform_macos::installate::{cartelle_app, elenca, info_app};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

/// L'app finta e quello che lascia, tolti alla fine anche se la prova non riesce.
struct Finta(Vec<PathBuf>);

impl Drop for Finta {
    fn drop(&mut self) {
        for via in &self.0 {
            let _ = fs::remove_dir_all(via).or_else(|_| fs::remove_file(via));
        }
    }
}

fn scrivi(via: &Path, testo: &str) {
    fs::create_dir_all(via.parent().unwrap()).unwrap();
    fs::write(via, testo).unwrap();
}

#[test]
fn si_disinstalla_e_si_rimette_a_posto() {
    if std::env::var_os("ORBITA_CESTINO_VERO").is_none() {
        println!("saltata: serve ORBITA_CESTINO_VERO=1");
        return;
    }
    let posti = Posti::del_sistema().unwrap();
    let protetti = Protetti::del_sistema(&posti);
    let casa = PathBuf::from(std::env::var_os("HOME").unwrap()).canonicalize().unwrap();
    let cestino = cestino_del_sistema();
    cestino.pronto().unwrap();

    for cartella in cartelle_app(&casa) {
        let id = format!("com.ditta.orbitaprova{}", std::process::id());
        let app = cartella.join(format!("Orbita prova {}.app", std::process::id()));
        let cache = casa.join("Library/Caches").join(&id);
        let dati = casa.join("Library/Application Support").join(&id);
        let _fine = Finta(vec![app.clone(), cache.clone(), dati.clone()]);
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>{id}</string></dict></plist>"#
        );
        scrivi(&app.join("Contents/Info.plist"), &plist);
        scrivi(&cache.join("dentro"), "cache");
        scrivi(&dati.join("dentro"), "dati");

        let trovata = elenca(&cartelle_app(&casa), &info_app).into_iter().find(|a| a.via == app).expect("l'elenco la trova");
        assert_eq!(trovata.id, id);
        let d = Arc::new(DaTogliere::nuova(&casa, &app, &id, &cartelle_app(&casa), &[], &[]).unwrap());
        assert_eq!(d.residui().len(), 2);

        let piano = anteprima(&d, &[0, 1], &protetti, &Adesso::del_sistema(), &Controllo::default()).unwrap();
        assert!(piano.voci.iter().all(|v| v.salto.is_none()), "{cartella:?}: {:?}", piano.voci);
        let fuori = tempfile::tempdir().unwrap();
        let mut registro = Registro::apri(&fuori.path().canonicalize().unwrap().join("registro.db")).unwrap();
        let r = esegui(piano, cestino, &mut registro, &protetti, &Adesso::del_sistema, &Controllo::default(), &|_| ());
        assert!(r.voci.iter().all(|v| v.esito == Esito::NelCestino), "{cartella:?}: {:?}", r.voci);
        assert!(!app.exists() && !cache.exists() && !dati.exists());

        let tornate = rimetti(r.operazione.unwrap(), cestino, &mut registro, &Controllo::default(), 1, &|_| ()).unwrap();
        assert!(tornate.iter().all(|v| v.esito == Ritorno::Fatto), "{cartella:?}: {tornate:?}");
        assert!(app.join("Contents/Info.plist").exists() && cache.join("dentro").exists() && dati.join("dentro").exists());
    }
}
