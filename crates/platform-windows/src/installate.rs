//! Le app installate, dalle chiavi `Uninstall` di Windows, e il loro programma di rimozione.

use orbita_platform::{Installata, Rimozione};
use std::path::{Path, PathBuf};

/// Quello che si legge di una voce di `Uninstall`.
#[derive(Debug, Clone, Default)]
pub struct Voce {
    pub nome: String,
    pub versione: String,
    pub editore: String,
    pub cartella: String,
    pub peso_kb: u32,
    pub comando: String,
    /// `SystemComponent` a 1: Windows non la mostra, e nemmeno Orbita.
    pub sistema: bool,
    /// Un pacchetto di Windows Installer: il nome della chiave è il suo codice.
    pub msi: bool,
    /// Appartiene a un'altra voce: di solito un suo aggiornamento.
    pub di_qualcuno: bool,
    /// `ReleaseType`, di solito vuoto.
    pub tipo: String,
}

/// Parti di Windows che altri programmi si aspettano di trovare, Orbita compresa.
const DA_NON_TOCCARE: &[&str] = &["microsoft edge webview2", "microsoft visual c++", "microsoft .net", "microsoft windows desktop runtime", "microsoft asp.net core"];

/// La voce come la vede chi usa il computer. `None` se è di quelle che non si mostrano.
pub fn da_voce(chiave: &str, v: Voce) -> Option<Installata> {
    let nome = v.nome.trim().to_string();
    let tipo = v.tipo.to_lowercase();
    let basso = nome.to_lowercase();
    let nascosta = nome.is_empty() || v.sistema || v.di_qualcuno || tipo.contains("update") || tipo.contains("hotfix");
    if nascosta || DA_NON_TOCCARE.iter().any(|d| basso.starts_with(d)) || chiave.eq_ignore_ascii_case("Orbita") {
        return None;
    }
    let comando = v.comando.trim();
    let rimozione = if v.msi && codice_msi(chiave) {
        Some(Rimozione::Msi(chiave.into()))
    } else {
        (!comando.is_empty()).then(|| Rimozione::Comando(comando.into()))
    };
    Some(Installata { nome, id: chiave.into(), versione: v.versione, editore: v.editore, via: v.cartella.trim().trim_matches('"').into(), peso: u64::from(v.peso_kb) * 1024, rimozione })
}

/// `{8-4-4-4-12}` cifre esadecimali: nient'altro finisce sulla riga di comando di `msiexec`.
fn codice_msi(chiave: &str) -> bool {
    let Some(dentro) = chiave.strip_prefix('{').and_then(|c| c.strip_suffix('}')) else { return false };
    dentro.split('-').map(str::len).eq([8, 4, 4, 4, 12]) && dentro.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
}

/// Il programma da avviare per disinstallare, e quello che gli si scrive dopo. `sistema` è la cartella `System32`.
///
/// `None` se il comando non si capisce senza indovinare: il programma dev'essere un `.exe` scritto per intero.
pub fn comando(rimozione: &Rimozione, sistema: &Path) -> Option<(PathBuf, String)> {
    match rimozione {
        Rimozione::Msi(codice) => codice_msi(codice).then(|| (sistema.join("msiexec.exe"), format!("/x {codice}"))),
        Rimozione::Comando(testo) => dividi(testo),
    }
}

pub(crate) fn dividi(testo: &str) -> Option<(PathBuf, String)> {
    let testo = testo.trim();
    let (programma, resto) = match testo.strip_prefix('"') {
        Some(dopo) => dopo.split_once('"')?,
        None => {
            // Senza virgolette il percorso può avere spazi: finisce al primo «.exe» seguito da uno spazio, o in fondo.
            let basso = testo.to_ascii_lowercase();
            let fine = basso.match_indices(".exe").map(|(i, _)| i + 4).find(|f| basso[*f..].chars().next().is_none_or(char::is_whitespace))?;
            testo.split_at(fine)
        }
    };
    let b = programma.as_bytes();
    let col_disco = b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == br":\";
    (col_disco && programma.to_ascii_lowercase().ends_with(".exe")).then(|| (programma.into(), resto.trim().to_string()))
}

#[cfg(windows)]
pub use di_windows::{avvia, in_ramo_utente, installate, system32};

#[cfg(windows)]
pub(crate) mod di_windows {
    use super::{Voce, da_voce};
    use orbita_platform::Installata;
    use std::{
        ffi::OsString,
        io,
        os::windows::ffi::{OsStrExt, OsStringExt},
        path::{Path, PathBuf},
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Foundation::ERROR_SUCCESS,
        System::{
            Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW},
            SystemInformation::GetSystemDirectoryW,
        },
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    };

    const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

    pub(crate) fn largo(testo: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
        testo.as_ref().encode_wide().chain([0]).collect()
    }

    pub(crate) struct Chiave(HKEY);

    impl Drop for Chiave {
        fn drop(&mut self) {
            // SAFETY: la chiave è aperta, e si chiude una volta sola.
            unsafe { RegCloseKey(self.0) };
        }
    }

    impl Chiave {
        pub(crate) fn apri(sopra: HKEY, ramo: &[u16], vista: u32) -> Option<Chiave> {
            let mut aperta = null_mut();
            // SAFETY: il nome finisce con zero e `aperta` è nostra.
            let esito = unsafe { RegOpenKeyExW(sopra, ramo.as_ptr(), 0, KEY_READ | vista, &mut aperta) };
            (esito == ERROR_SUCCESS).then_some(Chiave(aperta))
        }

        /// I nomi delle chiavi che contiene.
        fn sotto(&self) -> Vec<Vec<u16>> {
            (0..)
                .map_while(|i| {
                    // Il nome di una chiave non passa i 255 caratteri.
                    let (mut nome, mut lungo) = ([0_u16; 256], 256_u32);
                    // SAFETY: il sistema scrive al massimo `lungo` caratteri dentro `nome`.
                    let esito = unsafe { RegEnumKeyExW(self.0, i, nome.as_mut_ptr(), &mut lungo, null(), null_mut(), null_mut(), null_mut()) };
                    (esito == ERROR_SUCCESS).then(|| nome[..lungo as usize].iter().copied().chain([0]).collect())
                })
                .collect()
        }

        /// I nomi dei valori che contiene.
        pub(crate) fn valori(&self) -> Vec<String> {
            // Il nome di un valore non passa i 16383 caratteri.
            let mut nome = vec![0_u16; 16384];
            (0..)
                .map_while(|i| {
                    let mut lungo = nome.len() as u32;
                    // SAFETY: il sistema scrive al massimo `lungo` caratteri dentro `nome`.
                    let esito = unsafe { RegEnumValueW(self.0, i, nome.as_mut_ptr(), &mut lungo, null(), null_mut(), null_mut(), null_mut()) };
                    (esito == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&nome[..lungo as usize]))
                })
                .collect()
        }

        /// Il testo di un valore, con le variabili come `%ProgramFiles%` già scritte per intero. Vuoto se non c'è.
        pub(crate) fn testo(&self, nome: &str) -> String {
            let nome = largo(nome);
            let mut spazio = [0_u16; 4096];
            let mut byte = size_of_val(&spazio) as u32;
            // SAFETY: il sistema scrive al massimo `byte` byte dentro `spazio`, zero finale compreso.
            let esito = unsafe { RegGetValueW(self.0, null(), nome.as_ptr(), RRF_RT_REG_SZ, null_mut(), spazio.as_mut_ptr().cast(), &mut byte) };
            if esito != ERROR_SUCCESS {
                return String::new();
            }
            let scritto = &spazio[..byte as usize / 2];
            String::from_utf16_lossy(scritto.split(|c| *c == 0).next().unwrap_or_default())
        }

        fn numero(&self, nome: &str) -> u32 {
            let nome = largo(nome);
            let (mut valore, mut byte) = (0_u32, 4_u32);
            // SAFETY: il sistema scrive al massimo quattro byte in `valore`.
            let esito = unsafe { RegGetValueW(self.0, null(), nome.as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&raw mut valore).cast(), &mut byte) };
            if esito == ERROR_SUCCESS { valore } else { 0 }
        }
    }

    fn leggi(radice: HKEY, ramo: &str, vista: u32) -> Vec<Installata> {
        let Some(elenco) = Chiave::apri(radice, &largo(ramo), vista) else { return Vec::new() };
        elenco
            .sotto()
            .into_iter()
            .filter_map(|nome| {
                let k = Chiave::apri(elenco.0, &nome, vista)?;
                let voce = Voce {
                    nome: k.testo("DisplayName"),
                    versione: k.testo("DisplayVersion"),
                    editore: k.testo("Publisher"),
                    cartella: k.testo("InstallLocation"),
                    peso_kb: k.numero("EstimatedSize"),
                    comando: k.testo("UninstallString"),
                    sistema: k.numero("SystemComponent") == 1,
                    msi: k.numero("WindowsInstaller") == 1,
                    di_qualcuno: !k.testo("ParentKeyName").is_empty(),
                    tipo: k.testo("ReleaseType"),
                };
                da_voce(&String::from_utf16_lossy(&nome[..nome.len() - 1]), voce)
            })
            .collect()
    }

    /// Le app di un ramo delle chiavi dell'utente. Serve alle prove, che ne scrivono uno finto.
    pub fn in_ramo_utente(ramo: &str) -> Vec<Installata> {
        leggi(HKEY_CURRENT_USER, ramo, 0)
    }

    /// Tutte quelle del computer e dell'utente, a 64 e a 32 bit.
    pub fn installate() -> Vec<Installata> {
        let mut tutte = leggi(HKEY_LOCAL_MACHINE, UNINSTALL, KEY_WOW64_64KEY);
        tutte.extend(leggi(HKEY_LOCAL_MACHINE, UNINSTALL, KEY_WOW64_32KEY));
        tutte.extend(leggi(HKEY_CURRENT_USER, UNINSTALL, 0));
        tutte.sort_by_cached_key(|a| (a.nome.to_lowercase(), a.versione.clone(), a.id.clone()));
        // Le due viste possono mostrare la stessa voce.
        tutte.dedup();
        tutte
    }

    /// La cartella `System32`, detta da Windows e non da una variabile.
    pub fn system32() -> Option<PathBuf> {
        let mut spazio = [0_u16; 260];
        // SAFETY: il sistema scrive al massimo la grandezza di `spazio`.
        let lungo = unsafe { GetSystemDirectoryW(spazio.as_mut_ptr(), spazio.len() as u32) } as usize;
        (1..spazio.len()).contains(&lungo).then(|| OsString::from_wide(&spazio[..lungo]).into())
    }

    /// Avvia un programma come fa un doppio clic: se gli servono i permessi, li chiede Windows. Non passa da nessuna shell.
    pub fn avvia(programma: &Path, argomenti: &str) -> io::Result<()> {
        if !programma.is_file() {
            return Err(io::ErrorKind::NotFound.into());
        }
        let (file, argomenti) = (largo(programma), largo(argomenti));
        let mut come = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpFile: file.as_ptr(),
            lpParameters: argomenti.as_ptr(),
            nShow: SW_SHOWNORMAL,
            ..Default::default()
        };
        // SAFETY: la struttura è inizializzata, e i due testi finiscono con zero e vivono fino alla fine.
        if unsafe { ShellExecuteExW(&mut come) } == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

    #[cfg(test)]
    mod prove {
        use super::*;
        use std::{process::Command, thread, time::Duration};

        /// Un ramo di prova nelle chiavi dell'utente, tolto alla fine.
        struct Ramo(String);

        impl Drop for Ramo {
            fn drop(&mut self) {
                let _ = Command::new("reg").args(["delete", &format!(r"HKCU\{}", self.0), "/f"]).output();
            }
        }

        #[test]
        fn legge_le_voci_scritte_apposta() {
            let ramo = Ramo(format!(r"Software\OrbitaProva{}", std::process::id()));
            let scrivi = |chiave: &str, nome: &str, tipo: &str, valore: &str| {
                let dove = format!(r"HKCU\{}\{chiave}", ramo.0);
                assert!(Command::new("reg").args(["add", &dove, "/v", nome, "/t", tipo, "/d", valore, "/f"]).output().unwrap().status.success());
            };
            scrivi("Ditta", "DisplayName", "REG_SZ", "La mia app");
            scrivi("Ditta", "Publisher", "REG_SZ", "Ditta è qui");
            scrivi("Ditta", "EstimatedSize", "REG_DWORD", "2048");
            scrivi("Ditta", "InstallLocation", "REG_EXPAND_SZ", r"%SystemRoot%\prova");
            scrivi("Ditta", "UninstallString", "REG_SZ", r#""C:\via.exe" /S"#);
            scrivi("Nascosta", "DisplayName", "REG_SZ", "Un pezzo di sistema");
            scrivi("Nascosta", "SystemComponent", "REG_DWORD", "1");

            let trovate = in_ramo_utente(&ramo.0);
            assert_eq!(trovate.len(), 1, "{trovate:?}");
            let a = &trovate[0];
            assert_eq!((a.nome.as_str(), a.editore.as_str(), a.peso), ("La mia app", "Ditta è qui", 2 << 20));
            assert!(a.via.ends_with("prova") && !a.via.to_string_lossy().contains('%'), "{:?}", a.via);
            assert!(a.rimozione.is_some());
        }

        #[test]
        fn avvia_il_programma_con_le_parole_che_gli_si_danno() {
            let d = tempfile::tempdir().unwrap();
            let segno = d.path().join("partito");
            let cmd = system32().unwrap().join("cmd.exe");
            avvia(&cmd, &format!(r#"/c type nul > "{}""#, segno.display())).unwrap();
            // Parte per conto suo: non si aspetta la fine.
            for _ in 0..100 {
                if segno.exists() {
                    return;
                }
                thread::sleep(Duration::from_millis(100));
            }
            panic!("il programma non è partito");
        }

        #[test]
        fn un_programma_che_non_c_e_non_si_avvia() {
            assert!(avvia(Path::new(r"C:\non\c'è.exe"), "").is_err());
        }

        #[test]
        fn l_elenco_del_computer_non_ha_voci_senza_nome() {
            assert!(installate().iter().all(|a| !a.nome.is_empty()));
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    fn voce(nome: &str) -> Voce {
        Voce { nome: nome.into(), versione: "1.2".into(), editore: "Ditta".into(), cartella: r"C:\Programmi\Ditta".into(), peso_kb: 3, comando: r#""C:\Programmi\Ditta\via.exe""#.into(), ..Default::default() }
    }

    #[test]
    fn le_voci_nascoste_non_si_mostrano() {
        assert_eq!(
            da_voce("Ditta", voce("La mia app")),
            Some(Installata {
                nome: "La mia app".into(),
                id: "Ditta".into(),
                versione: "1.2".into(),
                editore: "Ditta".into(),
                via: r"C:\Programmi\Ditta".into(),
                peso: 3 * 1024,
                rimozione: Some(Rimozione::Comando(r#""C:\Programmi\Ditta\via.exe""#.into())),
            })
        );
        let nascoste = [
            Voce { nome: String::new(), ..voce("x") },
            Voce { sistema: true, ..voce("Un pezzo di sistema") },
            Voce { di_qualcuno: true, ..voce("Aggiornamento di un altro") },
            Voce { tipo: "Security Update".into(), ..voce("Toppa") },
            Voce { tipo: "Hotfix".into(), ..voce("Toppa") },
            voce("Microsoft Edge WebView2 Runtime"),
            voce("Microsoft Visual C++ 2015-2022 Redistributable (x64)"),
            voce("Microsoft Windows Desktop Runtime - 8.0.1 (x64)"),
        ];
        for v in nascoste {
            assert_eq!(da_voce("k", v.clone()), None, "{v:?}");
        }
        // Orbita non si disinstalla da sé.
        assert_eq!(da_voce("Orbita", voce("Orbita")), None);
    }

    #[test]
    fn i_pacchetti_msi_si_riconoscono_dal_codice() {
        let chiave = "{0A1B2C3D-0000-1111-2222-333344445555}";
        let v = Voce { msi: true, comando: "MsiExec.exe /I{altro}".into(), ..voce("Pacchetto") };
        assert_eq!(da_voce(chiave, v).unwrap().rimozione, Some(Rimozione::Msi(chiave.into())));
        // Senza un comando e senza un codice non si disinstalla da qui.
        let v = Voce { comando: String::new(), ..voce("Muta") };
        assert_eq!(da_voce("Muta", v).unwrap().rimozione, None);
    }

    #[test]
    fn il_comando_si_divide_come_fa_windows() {
        let divisi = |c: &str| comando(&Rimozione::Comando(c.into()), Path::new(r"C:\Windows\System32"));
        let attesi = |p: &str, r: &str| Some((PathBuf::from(p), r.to_string()));
        assert_eq!(divisi(r#""C:\Program Files\A B\unins000.exe" /SILENT "/x y""#), attesi(r"C:\Program Files\A B\unins000.exe", r#"/SILENT "/x y""#));
        assert_eq!(divisi(r"C:\Program Files\A B\Uninstall.EXE"), attesi(r"C:\Program Files\A B\Uninstall.EXE", ""));
        // Senza virgolette, il programma finisce al primo «.exe» seguito da uno spazio.
        assert_eq!(divisi(r"C:\Users\io\x.exe.d\via.exe --uninstall -s"), attesi(r"C:\Users\io\x.exe.d\via.exe", "--uninstall -s"));
        assert_eq!(divisi("  \"c:\\via.exe\"  /S  "), attesi(r"c:\via.exe", "/S"));
        for no in [
            "",
            "MsiExec.exe /I{0A1B2C3D-0000-1111-2222-333344445555}",
            r"rundll32.exe dfshim.dll,ShArpMaintain x",
            r#""via.exe" /S"#,
            r"\\server\cartella\via.exe",
            r#""C:\via.cmd""#,
            r#""C:\via.exe"#,
            r"C:\via.exeX /S",
            r"%ProgramFiles%\via.exe",
        ] {
            assert_eq!(divisi(no), None, "{no}");
        }
    }

    #[test]
    fn un_codice_msi_strano_non_si_lancia() {
        let sistema = Path::new(r"C:\Windows\System32");
        let buono = "{0A1B2C3D-abcd-1111-2222-333344445555}";
        assert_eq!(comando(&Rimozione::Msi(buono.into()), sistema), Some((sistema.join("msiexec.exe"), format!("/x {buono}"))));
        for no in ["", "{}", "0A1B2C3D-abcd-1111-2222-333344445555", "{0A1B2C3D-abcd-1111-2222-33334444555}", "{0A1B2C3D-abcd-1111-2222-333344445555} /quiet", "{0A1B2C3G-abcd-1111-2222-333344445555}", "{0A1B2C3Dxabcd-1111-2222-333344445555}"] {
            assert_eq!(comando(&Rimozione::Msi(no.into()), sistema), None, "{no}");
        }
    }
}
