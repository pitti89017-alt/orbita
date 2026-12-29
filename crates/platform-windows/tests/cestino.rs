//! Il Cestino vero di Windows. Vedi `ORBITA_CESTINO_VERO` nelle prove comuni.
#![cfg(windows)]

use orbita_platform::{Cestino, Rifiuto};
use orbita_platform_windows::{CestinoDiSistema, guarda};
use prove::{albero, cartella, casa, id, si_puo};
use std::{fs, os::windows::fs::OpenOptionsExt, path::Path, process::Command};

#[path = "../../platform/tests/comune/cestino.rs"]
mod prove;

fn fai(programma: &str, argomenti: &[&str]) -> String {
    let fatto = Command::new(programma).args(argomenti).output().unwrap();
    assert!(fatto.status.success(), "{programma} {argomenti:?}: {fatto:?}");
    String::from_utf8_lossy(&fatto.stdout).into_owned()
}

/// Cambia il limite del Cestino del disco C e lo rimette com'era, anche se la prova fallisce.
struct Limite {
    chiave: String,
    prima: Vec<(&'static str, String)>,
}

impl Limite {
    fn nuovo(mega: u32, spento: bool) -> Limite {
        fai("powershell", &["-NoProfile", "-Command", "Clear-RecycleBin -Force -ErrorAction SilentlyContinue; exit 0"]);
        let volume = fai("mountvol", &["C:\\", "/L"]);
        let guid = &volume[volume.find('{').unwrap()..=volume.find('}').unwrap()];
        let chiave = format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{guid}");
        let prima = ["MaxCapacity", "NukeOnDelete"].map(|nome| (nome, fai("reg", &["query", &chiave, "/v", nome]).split_whitespace().last().unwrap().to_string()));
        let l = Limite { chiave, prima: prima.into() };
        l.scrivi("MaxCapacity", &mega.to_string());
        l.scrivi("NukeOnDelete", if spento { "1" } else { "0" });
        l
    }

    fn scrivi(&self, nome: &str, valore: &str) {
        fai("reg", &["add", &self.chiave, "/v", nome, "/t", "REG_DWORD", "/d", valore, "/f"]);
    }
}

impl Drop for Limite {
    fn drop(&mut self) {
        for (nome, valore) in &self.prima {
            self.scrivi(nome, valore);
        }
    }
}

fn resta(via: &Path) {
    let (chi, prima) = (id(via), albero(via));
    let esito = CestinoDiSistema.sposta(via);
    assert!(matches!(esito, Err(Rifiuto::NonCiSta)), "{via:?}: {esito:?}");
    assert_eq!((id(via), albero(via)), (chi, prima), "{via:?}");
}

#[test]
fn se_il_cestino_non_lo_prende_il_file_resta() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let (grande, piccolo, piena) = (casa.join("grande.bin"), casa.join("piccolo.txt"), casa.join("cartella piena"));
    fs::write(&grande, vec![1; 8 << 20]).unwrap();
    fs::write(&piccolo, "x").unwrap();
    cartella(&piena);
    fs::write(piena.join("sotto/tanto"), vec![1; 8 << 20]).unwrap();
    {
        let _limite = Limite::nuovo(1, false);
        resta(&grande);
        resta(&piena);
        let dove = CestinoDiSistema.sposta(&piccolo).unwrap();
        CestinoDiSistema.rimetti(&dove, &piccolo).unwrap();
    }
    {
        let _limite = Limite::nuovo(50_000, true);
        for via in [&grande, &piena, &piccolo] {
            resta(via);
        }
    }
    // Una cartella di rete non ha un Cestino.
    let in_rete = format!(r"\\localhost\C${}", &piccolo.to_str().unwrap()[2..]);
    let esito = CestinoDiSistema.sposta(Path::new(&in_rete));
    assert!(matches!(esito, Err(Rifiuto::NonCiSta)), "{esito:?}");
    assert_eq!(fs::read_to_string(&in_rete).unwrap(), "x");
}

/// Per far posto Windows eliminerebbe le cose più vecchie, che possono essere dell'utente.
#[test]
fn per_far_posto_non_si_perde_quello_che_c_era() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let _limite = Limite::nuovo(10, false);
    let messi: Vec<_> = (0..2)
        .map(|i| {
            let via = casa.join(format!("{i}.bin"));
            fs::write(&via, vec![i; 4 << 20]).unwrap();
            CestinoDiSistema.sposta(&via).unwrap()
        })
        .collect();
    let di_troppo = casa.join("2.bin");
    fs::write(&di_troppo, vec![2; 4 << 20]).unwrap();
    resta(&di_troppo);
    assert!(messi.iter().all(|d| d.exists()));
    CestinoDiSistema.elimina(&messi[0]).unwrap();
    CestinoDiSistema.sposta(&di_troppo).unwrap();
}

#[test]
fn una_cartella_in_uso_resta_intera() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    let via = casa.join("in uso");
    cartella(&via);
    let (chi, prima) = (id(&via), albero(&via));
    // Con e senza il permesso di eliminarlo mentre è aperto.
    for condiviso in [0, 1 | 2 | 4] {
        let aperto = fs::OpenOptions::new().read(true).share_mode(condiviso).open(via.join("sotto/f2")).unwrap();
        let esito = CestinoDiSistema.sposta(&via);
        assert!(matches!(esito, Err(Rifiuto::InUso | Rifiuto::SenzaPermesso)), "{esito:?}");
        drop(aperto);
        assert_eq!((id(&via), albero(&via)), (chi, prima.clone()));
    }
    CestinoDiSistema.sposta(&via).unwrap();
}

/// Nel Cestino un file prende i permessi del Cestino, cioè solo per chi ce l'ha messo.
#[test]
fn al_ritorno_i_permessi_sono_quelli_di_prima() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    // Gli utenti del computer possono leggere quello che sta qui.
    fai("icacls", &[casa.to_str().unwrap(), "/grant", "*S-1-5-32-545:(OI)(CI)RX"]);
    let via = casa.join("condivisa");
    cartella(&via);
    let permessi = |v: &Path| {
        let mut righe: Vec<_> = fai("icacls", &[v.to_str().unwrap()]).replace(v.to_str().unwrap(), "").lines().map(|r| r.trim().to_string()).collect();
        righe.sort();
        righe
    };
    let f = via.join("sotto").join("f1");
    let prima = (permessi(&via), permessi(&f));
    let dove = CestinoDiSistema.sposta(&via).unwrap();
    CestinoDiSistema.rimetti(&dove, &via).unwrap();
    assert_eq!((permessi(&via), permessi(&f)), prima);
}

#[test]
fn nel_cestino_non_restano_schede_vuote() {
    let Some(_solo) = si_puo() else { return };
    let (_d, casa) = casa();
    for torna in [true, false] {
        let via = casa.join("x.txt");
        fs::write(&via, "x").unwrap();
        let dove = CestinoDiSistema.sposta(&via).unwrap();
        let scheda = dove.with_file_name(dove.file_name().unwrap().to_str().unwrap().replacen("$R", "$I", 1));
        assert!(scheda.exists());
        if torna { CestinoDiSistema.rimetti(&dove, &via) } else { CestinoDiSistema.elimina(&dove) }.unwrap();
        assert!(!scheda.exists());
    }
}
