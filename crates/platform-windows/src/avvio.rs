//! Quello che su Windows parte da solo: le chiavi `Run` e le cartelle «Avvio». Qui si guarda soltanto:
//! Windows non dice come spegnere una voce da fuori, e per quello si aprono le Impostazioni.

use crate::installate::dividi;
use orbita_platform::{Origine, VoceAvvio};
use std::path::Path;

/// Una voce di una chiave `Run`: il nome del valore e il suo comando. `None` se non è una voce.
pub fn voce_di_run(nome: &str, comando: &str, da: Origine) -> Option<VoceAvvio> {
    if nome.is_empty() || comando.trim().is_empty() {
        return None;
    }
    // Il programma si dice solo se il comando si capisce senza indovinare.
    let via = dividi(comando).map(|(programma, _)| programma).unwrap_or_default();
    Some(VoceAvvio { etichetta: nome.into(), da, via, ..Default::default() })
}

/// I file di una cartella «Avvio». `desktop.ini` è di Windows.
pub fn in_cartella(cartella: &Path, da: Origine) -> Vec<VoceAvvio> {
    std::fs::read_dir(cartella)
        .into_iter()
        .flatten()
        .flatten()
        .map(|v| v.path())
        .filter(|v| v.is_file() && v.file_name().is_some_and(|n| !n.eq_ignore_ascii_case("desktop.ini")))
        .filter_map(|via| Some(VoceAvvio { etichetta: via.file_stem()?.to_string_lossy().into_owned(), da, via, ..Default::default() }))
        .collect()
}

#[cfg(windows)]
pub use di_windows::{apri_impostazioni, in_ramo_utente, voci};

#[cfg(windows)]
mod di_windows {
    use super::{in_cartella, voce_di_run};
    use crate::{disco::nota, installate::di_windows::Chiave, installate::di_windows::largo};
    use orbita_platform::{Origine, VoceAvvio};
    use std::{io, ptr::{null, null_mut}};
    use windows_sys::{
        Win32::{
            System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
            UI::{Shell::{FOLDERID_CommonStartup, FOLDERID_Startup, ShellExecuteW}, WindowsAndMessaging::SW_SHOWNORMAL},
        },
        w,
    };

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    fn run(radice: HKEY, ramo: &str, vista: u32, da: Origine) -> Vec<VoceAvvio> {
        let Some(chiave) = Chiave::apri(radice, &largo(ramo), vista) else { return Vec::new() };
        chiave.valori().into_iter().filter_map(|nome| voce_di_run(&nome, &chiave.testo(&nome), da)).collect()
    }

    /// Le voci di un ramo delle chiavi dell'utente. Serve alle prove, che ne scrivono uno finto.
    pub fn in_ramo_utente(ramo: &str) -> Vec<VoceAvvio> {
        run(HKEY_CURRENT_USER, ramo, 0, Origine::Tua)
    }

    /// Quelle dell'utente e quelle di tutti, dalle chiavi e dalle cartelle.
    pub fn voci() -> Vec<VoceAvvio> {
        let mut tutte = run(HKEY_CURRENT_USER, RUN, 0, Origine::Tua);
        tutte.extend(run(HKEY_LOCAL_MACHINE, RUN, KEY_WOW64_64KEY, Origine::DiTutti));
        tutte.extend(run(HKEY_LOCAL_MACHINE, RUN, KEY_WOW64_32KEY, Origine::DiTutti));
        for (quale, da) in [(&FOLDERID_Startup, Origine::Tua), (&FOLDERID_CommonStartup, Origine::DiTutti)] {
            tutte.extend(nota(quale).map(|c| in_cartella(&c, da)).unwrap_or_default());
        }
        tutte.sort_by_cached_key(|v| (v.etichetta.to_lowercase(), v.via.clone()));
        // Le due viste possono mostrare la stessa voce.
        tutte.dedup();
        tutte
    }

    /// La pagina «App di avvio» delle Impostazioni. Va chiamata dal thread della finestra, come `apri_cestino`.
    pub fn apri_impostazioni() -> io::Result<()> {
        // SAFETY: due testi fissi che finiscono con zero, e nessun parametro.
        let esito = unsafe { ShellExecuteW(null_mut(), w!("open"), w!("ms-settings:startupapps"), null(), null(), SW_SHOWNORMAL) };
        if esito as usize > 32 { Ok(()) } else { Err(io::Error::other("Le Impostazioni non si aprono.")) }
    }

    #[cfg(test)]
    mod prove {
        use super::*;
        use std::process::Command;

        /// Un ramo di prova nelle chiavi dell'utente, tolto alla fine.
        struct Ramo(String);

        impl Drop for Ramo {
            fn drop(&mut self) {
                let _ = Command::new("reg").args(["delete", &format!(r"HKCU\{}", self.0), "/f"]).output();
            }
        }

        #[test]
        fn legge_le_voci_di_un_ramo_scritto_apposta() {
            let ramo = Ramo(format!(r"Software\OrbitaProvaAvvio{}", std::process::id()));
            let scrivi = |nome: &str, tipo: &str, valore: &str| {
                assert!(Command::new("reg").args(["add", &format!(r"HKCU\{}", ramo.0), "/v", nome, "/t", tipo, "/d", valore, "/f"]).output().unwrap().status.success());
            };
            scrivi("La mia", "REG_SZ", r#""C:\Cartella è qui\mia.exe" /avvio"#);
            scrivi("Espansa", "REG_EXPAND_SZ", r"%SystemRoot%\prova.exe");
            scrivi("Numero", "REG_DWORD", "1");

            let mut trovate = in_ramo_utente(&ramo.0);
            trovate.sort_by(|a, b| a.etichetta.cmp(&b.etichetta));
            let nomi: Vec<_> = trovate.iter().map(|v| v.etichetta.as_str()).collect();
            assert_eq!(nomi, ["Espansa", "La mia"]);
            assert!(!trovate[0].via.to_string_lossy().contains('%'), "{:?}", trovate[0].via);
            assert_eq!(trovate[1].via, std::path::PathBuf::from(r"C:\Cartella è qui\mia.exe"));
        }

        #[test]
        fn l_avvio_del_computer_non_ha_voci_senza_nome() {
            assert!(voci().iter().all(|v| !v.etichetta.is_empty() && !v.spegnibile && v.accesa.is_none()));
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn una_voce_di_run_ha_il_nome_e_il_programma_se_si_capisce() {
        let v = voce_di_run("OneDrive", r#""C:\Program Files\Microsoft OneDrive\OneDrive.exe" /background"#, Origine::Tua).unwrap();
        assert_eq!((v.etichetta.as_str(), v.da, v.accesa, v.spegnibile, v.app), ("OneDrive", Origine::Tua, None, false, None));
        assert_eq!(v.via, PathBuf::from(r"C:\Program Files\Microsoft OneDrive\OneDrive.exe"));
        // Un comando che non si capisce si vede lo stesso, senza programma.
        let strana = voce_di_run("Strana", "rundll32 qualcosa,Avvia", Origine::DiTutti).unwrap();
        assert_eq!((strana.etichetta.as_str(), strana.via), ("Strana", PathBuf::new()));
        // Il valore senza nome di una chiave, e quelli vuoti, non sono voci.
        assert_eq!(voce_di_run("", r"C:\a.exe", Origine::Tua), None);
        assert_eq!(voce_di_run("Vuota", "  ", Origine::Tua), None);
    }

    #[test]
    fn nella_cartella_avvio_ci_sono_i_collegamenti_e_non_desktop_ini() {
        let d = tempfile::tempdir().unwrap();
        for nome in ["Uno.lnk", "due.url", "Desktop.INI"] {
            std::fs::write(d.path().join(nome), "x").unwrap();
        }
        std::fs::create_dir(d.path().join("una cartella")).unwrap();
        let mut voci = in_cartella(d.path(), Origine::DiTutti);
        voci.sort_by(|a, b| a.etichetta.cmp(&b.etichetta));
        let visto: Vec<_> = voci.iter().map(|v| (v.etichetta.as_str(), v.da, v.spegnibile)).collect();
        assert_eq!(visto, [("Uno", Origine::DiTutti, false), ("due", Origine::DiTutti, false)]);
        assert_eq!(voci[0].via, d.path().join("Uno.lnk"));
        assert_eq!(in_cartella(&d.path().join("non c'è"), Origine::Tua), []);
    }
}
