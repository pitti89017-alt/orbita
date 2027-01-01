//! Guardare un file senza farsi portare altrove da junction e collegamenti.

use crate::{
    blocco::{A_CARTELLA, A_REPARSE, RIMANDA_ALTROVE, della_nuvola},
    disco::nota,
};
use orbita_platform::{Guardata, IdFile, Tipo, Voce, cloud_windows};
use std::{
    ffi::{OsStr, OsString},
    fs::{File, OpenOptions},
    io,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use windows_sys::Win32::{
    Foundation::{ERROR_CLOUD_FILE_NOT_UNDER_SYNC_ROOT, ERROR_INVALID_FUNCTION},
    Storage::CloudFilters::{CF_SYNC_ROOT_BASIC_INFO, CF_SYNC_ROOT_INFO_BASIC, CfGetSyncRootInfoByPath},
    Storage::FileSystem::{
        FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_INFO_BY_HANDLE_CLASS, FILE_NAME_NORMALIZED, FILE_READ_ATTRIBUTES, FILE_STANDARD_INFO,
        FileAttributeTagInfo, FileIdInfo, FileStandardInfo, GetFileInformationByHandleEx, GetFinalPathNameByHandleW, VOLUME_NAME_DOS,
    },
    UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_LocalAppData, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_Videos},
};

/// `None` se per arrivarci si passa da un collegamento, o se il percorso è scritto con i nomi corti di Windows.
/// Si leggono solo gli attributi: il contenuto non si apre, e un file nel cloud non si scarica.
pub fn guarda(via: &Path) -> io::Result<Option<Guardata>> {
    // OPEN_REPARSE_POINT riguarda solo l'ultimo pezzo: per quelli in mezzo si confronta il percorso vero.
    let aperto = OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(via)?;
    let tag: FILE_ATTRIBUTE_TAG_INFO = chiedi(&aperto, FileAttributeTagInfo)?;
    let vera = percorso(&aperto)?;
    let rimando = tag.FileAttributes & A_REPARSE != 0 && tag.ReparseTag & RIMANDA_ALTROVE != 0;
    if rimando || !stesso(&vera, via) {
        return Ok(None);
    }
    let id: FILE_ID_INFO = chiedi(&aperto, FileIdInfo)?;
    let spazio: FILE_STANDARD_INFO = chiedi(&aperto, FileStandardInfo)?;
    let m = aperto.metadata()?;
    let voce = Voce {
        nome: vera.file_name().unwrap_or_default().into(),
        tipo: if tag.FileAttributes & A_CARTELLA != 0 { Tipo::Cartella } else { Tipo::File },
        logica: m.file_size(),
        occupata: spazio.AllocationSize.max(0) as u64,
        modificata: m.modified()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64),
        id: Some(IdFile { volume: id.VolumeSerialNumber, file: u128::from_le_bytes(id.FileId.Identifier) }),
        nomi: spazio.NumberOfLinks,
        solo_cloud: cloud_windows(tag.FileAttributes),
        sincronizzata: false,
        clone: None,
        privata: None,
    };
    Ok(Some(Guardata { voce, via: vera }))
}

fn chiedi<T: Default>(aperto: &File, quale: FILE_INFO_BY_HANDLE_CLASS) -> io::Result<T> {
    let mut risposta = T::default();
    // SAFETY: il file è aperto e il sistema scrive al massimo la grandezza di `T`, che è la struttura di quella domanda.
    match unsafe { GetFileInformationByHandleEx(aperto.as_raw_handle(), quale, (&raw mut risposta).cast(), size_of::<T>() as u32) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(risposta),
    }
}

/// Quanti nomi ha un file. Si leggono solo gli attributi.
pub fn nomi(file: &Path) -> io::Result<u32> {
    let aperto = OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(file)?;
    chiedi(&aperto, FileStandardInfo).map(|s: FILE_STANDARD_INFO| s.NumberOfLinks)
}

/// Sta in una cartella che OneDrive, iCloud o un altro programma tiene uguale su più computer?
pub fn sincronizzato(via: &Path) -> io::Result<bool> {
    let testo: Vec<u16> = via.as_os_str().encode_wide().chain([0]).collect();
    let (mut info, mut scritti) = (CF_SYNC_ROOT_BASIC_INFO::default(), 0);
    // SAFETY: il percorso finisce con zero e il sistema scrive al massimo la grandezza di `info`, che è la struttura di quella domanda.
    let esito = unsafe { CfGetSyncRootInfoByPath(testo.as_ptr(), CF_SYNC_ROOT_INFO_BASIC, (&raw mut info).cast(), size_of_val(&info) as u32, &mut scritti) };
    // Un errore di Windows dentro un HRESULT: 0x8007 e poi il suo numero.
    const fn errore(numero: u32) -> i32 {
        (0x8007_0000 | numero) as i32
    }
    const FUORI: i32 = errore(ERROR_CLOUD_FILE_NOT_UNDER_SYNC_ROOT);
    const SPENTO: i32 = errore(ERROR_INVALID_FUNCTION);
    match esito {
        0 => Ok(true),
        FUORI => Ok(false),
        // Su questo disco la sincronizzazione di Windows non è accesa. È normale dove nessuno l'ha mai usata, ma può essere solo ferma:
        // in quel caso il suo segno si vede ancora sulla cartella.
        SPENTO => via.ancestors().filter(|su| su.has_root()).try_fold(false, |trovato, su| Ok(trovato || della_nuvola(etichetta(su)?))),
        _ => Err(io::Error::from_raw_os_error(esito)),
    }
}

/// L'etichetta che Windows mette su una cartella o un file che non è come gli altri. Zero se non c'è.
fn etichetta(via: &Path) -> io::Result<u32> {
    let aperto = OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(via)?;
    let tag: FILE_ATTRIBUTE_TAG_INFO = chiedi(&aperto, FileAttributeTagInfo)?;
    Ok(if tag.FileAttributes & A_REPARSE != 0 { tag.ReparseTag } else { 0 })
}

/// Il percorso vero, senza il prefisso `\\?\`. Le cartelle di rete lo tengono: così non somigliano mai a quello di partenza.
fn percorso(aperto: &File) -> io::Result<PathBuf> {
    let mut nome = vec![0_u16; 1024];
    loop {
        // SAFETY: il file è aperto e il sistema scrive al massimo `nome.len()` caratteri.
        let lungo = unsafe { GetFinalPathNameByHandleW(aperto.as_raw_handle(), nome.as_mut_ptr(), nome.len() as u32, FILE_NAME_NORMALIZED | VOLUME_NAME_DOS) } as usize;
        match lungo {
            0 => return Err(io::Error::last_os_error()),
            _ if lungo < nome.len() => {
                let via = OsString::from_wide(&nome[..lungo]);
                let corta = via.to_str().and_then(|v| v.strip_prefix(r"\\?\")).filter(|v| v.as_bytes().get(1) == Some(&b':'));
                return Ok(corta.map_or_else(|| via.clone().into(), PathBuf::from));
            }
            // Non ci stava: `lungo` dice quanto serve.
            _ => nome.resize(lungo + 1, 0),
        }
    }
}

/// Lo stesso percorso, a parte maiuscole e minuscole.
fn stesso(a: &Path, b: &Path) -> bool {
    let uguali = |(a, b): (&OsStr, &OsStr)| a == b || a.to_str().zip(b.to_str()).is_some_and(|(a, b)| a.to_uppercase() == b.to_uppercase());
    let (mut a, mut b) = (a.components(), b.components());
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if uguali((x.as_os_str(), y.as_os_str())) => {}
            _ => return false,
        }
    }
}

/// La cartella personale e quella dei dati delle app che restano su questo computer.
pub fn cartelle_utente() -> Option<(PathBuf, PathBuf)> {
    nota(&FOLDERID_Profile).zip(nota(&FOLDERID_LocalAppData))
}

/// La cartella Download, dove la tiene chi usa il computer.
pub fn cartella_download() -> Option<PathBuf> {
    nota(&FOLDERID_Downloads)
}

/// Scrivania, Documenti, Download, Video, Musica e Immagini, dove le tiene chi usa il computer.
pub fn cartelle_dei_file() -> Vec<PathBuf> {
    [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Videos, FOLDERID_Music, FOLDERID_Pictures].iter().filter_map(nota).collect()
}
