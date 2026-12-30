//! Il Cestino di Windows, attraverso la shell.
//!
//! Il modo più usato, `IFileOperation::DeleteItem`, elimina per sempre quello che nel Cestino non ci sta.
//! `ITransferSource::RecycleItem` invece lo lascia dov'è e dice perché: qui si usa solo quello.

use crate::guarda;
use orbita_platform::{Cestino, IdFile, Rifiuto};
use std::{
    ffi::OsStr,
    fs, io,
    os::windows::ffi::OsStrExt,
    path::{Component, Path, PathBuf},
    ptr::{null, null_mut},
    thread,
    time::Duration,
};
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        UI::Shell::{
            BHID_Transfer, COPYENGINE_E_ACCESS_DENIED_DEST, COPYENGINE_E_ACCESS_DENIED_SRC, COPYENGINE_E_ALREADY_EXISTS_FOLDER, COPYENGINE_E_ALREADY_EXISTS_NORMAL, COPYENGINE_E_ALREADY_EXISTS_READONLY,
            COPYENGINE_E_ALREADY_EXISTS_SYSTEM, COPYENGINE_E_FILE_IS_FLD_DEST, COPYENGINE_E_FLD_IS_FILE_DEST, COPYENGINE_E_RECYCLE_BIN_NOT_FOUND, COPYENGINE_E_RECYCLE_FORCE_NUKE, COPYENGINE_E_RECYCLE_PATH_TOO_LONG,
            COPYENGINE_E_RECYCLE_SIZE_TOO_BIG, COPYENGINE_E_REQUIRES_ELEVATION, COPYENGINE_E_SHARING_VIOLATION_DEST, COPYENGINE_E_SHARING_VIOLATION_SRC, FOLDERID_RecycleBinFolder, IShellItem,
            ITransferSource, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderItem, SIGDN_FILESYSPATH,
        },
    },
    core::{Error, HSTRING, PCWSTR},
};
use windows_sys::w;
use windows_sys::Win32::{
    Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION, ERROR_SUCCESS},
    Storage::FileSystem::{GetVolumeNameForVolumeMountPointW, GetVolumePathNameW},
    System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
    UI::{
        Shell::{SHQUERYRBINFO, SHQueryRecycleBinW, ShellExecuteW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

pub struct CestinoDiSistema;

/// Quanto si aspetta prima di riprovare con un file che un altro programma tiene aperto.
const ANTIVIRUS: Duration = Duration::from_millis(400);

/// Lo mostra in Esplora file. Va chiamata dal thread della finestra, dove la shell è già pronta.
pub fn apri_cestino() -> io::Result<()> {
    // SAFETY: due testi fissi che finiscono con zero, e nessun parametro. Il primo è il nome del posto per la shell, non un comando.
    let esito = unsafe { ShellExecuteW(null_mut(), w!("open"), w!("shell:RecycleBinFolder"), null(), null(), SW_SHOWNORMAL) };
    // Per vecchia abitudine risponde con un numero: da 33 in su è andata bene.
    if esito as usize > 32 { Ok(()) } else { Err(io::Error::other("Esplora file non risponde.")) }
}

/// Mostra una cartella in Esplora file. Va chiamata dal thread della finestra, come [`apri_cestino`].
pub fn apri_cartella(via: &Path) -> io::Result<()> {
    // Solo cartelle: «aprire» un file potrebbe avviarlo.
    if !via.is_dir() {
        return Err(io::ErrorKind::NotFound.into());
    }
    let via: Vec<u16> = crate::scritta_da_cartella(via).encode_wide().chain([0]).collect();
    // SAFETY: due testi che finiscono con zero, e nessun parametro. «explore» vale solo per le cartelle.
    let esito = unsafe { ShellExecuteW(null_mut(), w!("explore"), via.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    if esito as usize > 32 { Ok(()) } else { Err(io::Error::other("Esplora file non risponde.")) }
}

impl Cestino for CestinoDiSistema {
    fn pronto(&self) -> Result<(), Rifiuto> {
        // Ognuno può sempre guardare nel suo.
        Ok(())
    }

    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto> {
        let peso = peso(via).map_err(rifiuto_del_disco)?;
        // Quando il Cestino passa il suo limite, Windows elimina le cose più vecchie: anche quelle che ci ha messo l'utente.
        if posto_rimasto(via).is_some_and(|resta| peso > resta) {
            return Err(Rifiuto::NonCiSta);
        }
        let dove = match nel_cestino(via) {
            // Un antivirus apre per un attimo i file appena scritti. Se dopo una pausa è ancora occupato, si lascia stare.
            Err(Rifiuto::InUso | Rifiuto::SenzaPermesso) => {
                thread::sleep(ANTIVIRUS);
                nel_cestino(via)?
            }
            altro => altro?,
        };
        // Se la shell dice di sì ma lì non c'è, non si sa dove sia finito: chi chiama lo cerca.
        dentro(&dove)?;
        fs::symlink_metadata(&dove)?;
        Ok(dove)
    }

    fn rimetti(&self, dove: &Path, via: &Path) -> Result<(), Rifiuto> {
        dentro(dove)?;
        let (Some(cartella), Some(nome)) = (via.parent(), via.file_name()) else { return Err(io::ErrorKind::InvalidInput.into()) };
        fs::symlink_metadata(dove)?;
        fs::symlink_metadata(cartella)?;
        // La shell non scrive sopra, ma quando un file trova una cartella, o il contrario, risponde in tanti modi diversi.
        if fs::symlink_metadata(via).is_ok() {
            return Err(Rifiuto::Occupato);
        }
        // Con la shell, e non con una rinomina: così torna a ereditare i permessi della sua cartella, e non si tiene quelli del Cestino.
        con_la_shell(|| {
            let (cosa, cartella) = (elemento(dove)?, elemento(cartella)?);
            // SAFETY: come in `nel_cestino`. Senza opzioni non scrive mai sopra a qualcosa.
            unsafe {
                let sorgente: ITransferSource = cosa.GetParent()?.BindToHandler(None, &BHID_Transfer)?;
                sorgente.MoveItem(&cosa, &cartella, &HSTRING::from(nome), 0)?;
            }
            Ok(())
        })?;
        // La shell può rispondere di sì anche senza aver fatto niente. La scheda serve finché lui è qui: senza, Esplora file non lo mostra.
        if fs::symlink_metadata(dove).is_ok() {
            return Err(Rifiuto::Altro(io::Error::other("la shell non l'ha spostato")));
        }
        togli_scheda(dove);
        Ok(())
    }

    fn elimina(&self, dove: &Path) -> Result<(), Rifiuto> {
        dentro(dove)?;
        let cartella = fs::symlink_metadata(dove)?.is_dir();
        if cartella { fs::remove_dir_all(dove) } else { fs::remove_file(dove) }.map_err(rifiuto_del_disco)?;
        togli_scheda(dove);
        Ok(())
    }

    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>> {
        match guarda(dove) {
            Ok(g) => Ok(g.and_then(|g| g.voce.id)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn cerca(&self, id: IdFile, via: &Path) -> Option<PathBuf> {
        // Ogni disco ha il suo Cestino, con una cartella per utente. Quelle degli altri non si aprono.
        let radice: PathBuf = via.components().take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir)).collect();
        let utenti = fs::read_dir(radice.join(CARTELLA)).ok()?.flatten();
        utenti.filter_map(|u| fs::read_dir(u.path()).ok()).flatten().flatten().map(|v| v.path()).find(|v| dentro(v).is_ok() && matches!(self.chi(v), Ok(Some(chi)) if chi.e_ancora(id)))
    }
}

/// Dice dove è finito. Non elimina mai: se nel Cestino non ci può stare, resta dov'è.
fn nel_cestino(via: &Path) -> Result<PathBuf, Rifiuto> {
    con_la_shell(|| {
        let cosa = elemento(via)?;
        // SAFETY: sono chiamate COM su oggetti appena avuti dal sistema. La memoria del nome si libera dopo averlo copiato.
        unsafe {
            let cestino: IShellItem = SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
            let sorgente: ITransferSource = cosa.GetParent()?.BindToHandler(None, &BHID_Transfer)?;
            let nome = sorgente.RecycleItem(&cosa, &cestino, 0)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let testo = nome.to_hstring();
            CoTaskMemFree(Some(nome.0.cast()));
            Ok(PathBuf::from(testo.to_os_string()))
        }
    })
}

const CARTELLA: &str = "$Recycle.Bin";

/// Un elemento del Cestino è `C:\$Recycle.Bin\<utente>\$R…`: né più su, né più in fondo.
fn dentro(dove: &Path) -> Result<(), Rifiuto> {
    let pezzi: Vec<_> = dove.components().collect();
    let giusto = match pezzi[..] {
        [Component::Prefix(_), Component::RootDir, Component::Normal(cestino), Component::Normal(_), Component::Normal(nome)] => {
            cestino.eq_ignore_ascii_case(CARTELLA) && nome.to_str().is_some_and(|n| n.starts_with("$R"))
        }
        _ => false,
    };
    if giusto { Ok(()) } else { Err(io::ErrorKind::InvalidInput.into()) }
}

/// Accanto a ogni `$R…` Windows tiene un `$I…` che dice da dove viene. Se resta da solo non fa danni: nel Cestino si vede una riga vuota.
fn togli_scheda(dove: &Path) {
    if let Some(resto) = dove.file_name().and_then(OsStr::to_str).and_then(|n| n.strip_prefix("$R")) {
        let _ = fs::remove_file(dove.with_file_name(format!("$I{resto}")));
    }
}

fn elemento(via: &Path) -> windows::core::Result<IShellItem> {
    let nome = HSTRING::from(via.as_os_str());
    // SAFETY: il nome finisce con zero e vive fino alla fine della chiamata.
    unsafe { SHCreateItemFromParsingName(PCWSTR(nome.as_ptr()), None) }
}

fn con_la_shell<T>(fai: impl FnOnce() -> windows::core::Result<T>) -> Result<T, Rifiuto> {
    // SAFETY: ogni avvio riuscito di COM ha la sua chiusura, sullo stesso filo.
    // Se qui è già acceso in un altro modo l'avvio fallisce, ma la shell funziona lo stesso e non c'è niente da chiudere.
    let acceso = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
    // Anche un errore può tenere un oggetto della shell: si traduce prima di spegnere.
    let esito = fai().map_err(rifiuto);
    if acceso {
        // SAFETY: come sopra. Gli oggetti della shell sono già stati lasciati.
        unsafe { CoUninitialize() };
    }
    esito
}

fn rifiuto(e: Error) -> Rifiuto {
    match e.code() {
        COPYENGINE_E_RECYCLE_SIZE_TOO_BIG | COPYENGINE_E_RECYCLE_FORCE_NUKE | COPYENGINE_E_RECYCLE_BIN_NOT_FOUND | COPYENGINE_E_RECYCLE_PATH_TOO_LONG => Rifiuto::NonCiSta,
        COPYENGINE_E_SHARING_VIOLATION_SRC | COPYENGINE_E_SHARING_VIOLATION_DEST => Rifiuto::InUso,
        COPYENGINE_E_ALREADY_EXISTS_NORMAL | COPYENGINE_E_ALREADY_EXISTS_READONLY | COPYENGINE_E_ALREADY_EXISTS_SYSTEM | COPYENGINE_E_ALREADY_EXISTS_FOLDER | COPYENGINE_E_FILE_IS_FLD_DEST | COPYENGINE_E_FLD_IS_FILE_DEST => {
            Rifiuto::Occupato
        }
        COPYENGINE_E_ACCESS_DENIED_SRC | COPYENGINE_E_ACCESS_DENIED_DEST | COPYENGINE_E_REQUIRES_ELEVATION => Rifiuto::SenzaPermesso,
        // Un errore di Windows dentro un HRESULT: 0x8007 e poi il suo numero.
        h if h.0 as u32 >> 16 == 0x8007 => rifiuto_del_disco(io::Error::from_raw_os_error(h.0 & 0xffff)),
        h => Rifiuto::Altro(io::Error::from_raw_os_error(h.0)),
    }
}

fn rifiuto_del_disco(e: io::Error) -> Rifiuto {
    match e.raw_os_error().map(|n| n as u32) {
        Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION) => Rifiuto::InUso,
        _ => e.into(),
    }
}

/// Quanto pesa per il Cestino, che conta i byte scritti nei file e non quelli occupati.
fn peso(via: &Path) -> io::Result<u64> {
    let m = fs::symlink_metadata(via)?;
    if !m.is_dir() {
        return Ok(m.len());
    }
    let (mut totale, mut da_vedere) = (0, vec![via.to_path_buf()]);
    while let Some(cartella) = da_vedere.pop() {
        for v in fs::read_dir(cartella)? {
            let v = v?;
            // Una junction non è una cartella: non si segue.
            if v.file_type()?.is_dir() { da_vedere.push(v.path()) } else { totale += v.metadata()?.len() }
        }
    }
    Ok(totale)
}

/// Quanti byte entrano ancora nel Cestino di quel disco. `None` se non si sa: finché non si è usato, Windows non lo scrive da nessuna parte.
///
/// Il limite non è documentato: sta dove lo scrivono le proprietà del Cestino, e le prove controllano che valga ancora.
fn posto_rimasto(via: &Path) -> Option<u64> {
    let (nome, mut disco, mut volume) = (zero(via.as_os_str()), [0_u16; 1024], [0_u16; 64]);
    // SAFETY: i nomi finiscono con zero, e il sistema scrive al massimo la grandezza dei due spazi.
    unsafe {
        if GetVolumePathNameW(nome.as_ptr(), disco.as_mut_ptr(), disco.len() as u32) == 0 || GetVolumeNameForVolumeMountPointW(disco.as_ptr(), volume.as_mut_ptr(), volume.len() as u32) == 0 {
            return None;
        }
    }
    let volume = String::from_utf16_lossy(&volume);
    let guid = &volume[volume.find('{')?..=volume.find('}')?];
    let chiave = zero(OsStr::new(&format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{guid}")));
    let (mut mega, mut grande) = (0_u32, 4_u32);
    // SAFETY: come sopra, e `mega` è grande i quattro byte che si dichiarano.
    let letto = unsafe { RegGetValueW(HKEY_CURRENT_USER, chiave.as_ptr(), zero(OsStr::new("MaxCapacity")).as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&raw mut mega).cast(), &mut grande) };
    if letto != ERROR_SUCCESS {
        return None;
    }
    let mut dentro = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    // SAFETY: il nome del disco finisce con zero e la struttura dice da sola quanto è grande.
    let risposta = unsafe { SHQueryRecycleBinW(disco.as_ptr(), &mut dentro) };
    // La struttura può essere impacchettata: si copia, non si guarda sul posto.
    let usati = dentro.i64Size;
    Some(resta(mega, (risposta == 0).then_some(usati)))
}

/// C'è un limite, ma se non si sa quanto è pieno non ci si mette niente: per far posto Windows eliminerebbe quello che c'è già.
fn resta(mega: u32, usati: Option<i64>) -> u64 {
    usati.map_or(0, |u| (u64::from(mega) << 20).saturating_sub(u.max(0) as u64))
}

fn zero(testo: &OsStr) -> Vec<u16> {
    testo.encode_wide().chain([0]).collect()
}

#[cfg(test)]
mod prove {
    use super::resta;

    #[test]
    fn se_non_si_sa_quanto_e_pieno_non_c_e_posto() {
        assert_eq!(resta(100, Some(40 << 20)), 60 << 20);
        assert_eq!(resta(100, Some(200 << 20)), 0);
        assert_eq!(resta(100, Some(-1)), 100 << 20);
        assert_eq!(resta(100, None), 0);
    }
}
