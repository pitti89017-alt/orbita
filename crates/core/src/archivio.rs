//! Un file SQLite nella cartella dei dati di Orbita: come si apre, e cosa si fa se non si capisce più.

use rusqlite::{Connection, ErrorCode};
use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
pub enum Guasto {
    /// Il file non si capisce: va messo da parte e si ricomincia.
    Rovinato,
    /// L'ha scritto una versione di Orbita più nuova: non si tocca.
    VersioneNuova(u32),
    /// Disco pieno, permessi, file occupato.
    Disco(io::Error),
}

impl From<io::Error> for Guasto {
    fn from(e: io::Error) -> Self {
        Guasto::Disco(e)
    }
}

impl From<rusqlite::Error> for Guasto {
    fn from(e: rusqlite::Error) -> Self {
        use rusqlite::Error::{FromSqlConversionFailure, IntegralValueOutOfRange, InvalidColumnType, QueryReturnedNoRows};
        match (e.sqlite_error_code(), &e) {
            (Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt), _) => Guasto::Rovinato,
            (_, FromSqlConversionFailure(..) | IntegralValueOutOfRange(..) | InvalidColumnType(..) | QueryReturnedNoRows) => Guasto::Rovinato,
            _ => Guasto::Disco(io::Error::other(e)),
        }
    }
}

/// Apre l'archivio, o lo crea con queste tabelle. Se il file non si capisce lo mette da parte e ricomincia da uno vuoto: in quel caso dice vero.
///
/// `tutto`: lo rilegge per intero prima di fidarsi. Costa quanto è grande.
pub fn apri(dove: &Path, versione: u32, tabelle: &str, tutto: bool) -> Result<(Connection, bool), Guasto> {
    match prova(dove, versione, tabelle, tutto) {
        Err(Guasto::Rovinato) => {
            metti_da_parte(dove)?;
            Ok((prova(dove, versione, tabelle, false)?, true))
        }
        altro => Ok((altro?, false)),
    }
}

fn prova(dove: &Path, mia: u32, tabelle: &str, tutto: bool) -> Result<Connection, Guasto> {
    solo_per_l_utente(dove)?;
    let mut db = Connection::open(dove)?;
    let versione: u32 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if versione > mia {
        return Err(Guasto::VersioneNuova(versione));
    }
    if versione == 0 {
        let gia: u32 = db.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0))?;
        if gia > 0 {
            return Err(Guasto::Rovinato);
        }
        let t = db.transaction()?;
        t.execute_batch(tabelle)?;
        t.pragma_update(None, "user_version", mia)?;
        t.commit()?;
    } else if tutto {
        // SQLite si accorge di una pagina rovinata solo quando la legge: meglio adesso che a metà di uno spostamento.
        let esito: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
        if esito != "ok" {
            return Err(Guasto::Rovinato);
        }
    }
    Ok(db)
}

/// Rinomina il file senza cancellarlo.
pub fn metti_da_parte(dove: &Path) -> io::Result<()> {
    let adesso = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let accanto = |fine: &str| -> PathBuf {
        let mut n = dove.as_os_str().to_owned();
        n.push(fine);
        n.into()
    };
    // Il diario di SQLite va con il suo archivio: lasciato lì, verrebbe applicato a quello nuovo.
    for coda in ["-journal", ""] {
        match fs::rename(accanto(coda), accanto(&format!(".rovinato-{adesso}{coda}"))) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// Crea il file se manca. Su Windows la cartella dei dati è già riservata all'utente.
fn solo_per_l_utente(dove: &Path) -> io::Result<()> {
    let mut come = fs::OpenOptions::new();
    come.append(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        come.mode(0o600).open(dove)?.set_permissions(fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    come.open(dove).map(drop)
}

// I nomi dei file possono non essere testo valido: si salvano i byte come sono.

#[cfg(unix)]
pub fn in_byte(n: &OsStr) -> &[u8] {
    std::os::unix::ffi::OsStrExt::as_bytes(n)
}

#[cfg(unix)]
pub fn da_byte(b: Vec<u8>) -> Result<std::ffi::OsString, Guasto> {
    Ok(std::os::unix::ffi::OsStringExt::from_vec(b))
}

#[cfg(windows)]
pub fn in_byte(n: &OsStr) -> Vec<u8> {
    std::os::windows::ffi::OsStrExt::encode_wide(n).flat_map(u16::to_le_bytes).collect()
}

#[cfg(windows)]
pub fn da_byte(b: Vec<u8>) -> Result<std::ffi::OsString, Guasto> {
    let (coppie, []) = b.as_chunks::<2>() else { return Err(Guasto::Rovinato) };
    let larghi: Vec<u16> = coppie.iter().map(|c| u16::from_le_bytes(*c)).collect();
    Ok(std::os::windows::ffi::OsStringExt::from_wide(&larghi))
}

/// I numeri nell'archivio sono fissi: cambiarli vuol dire cambiare `VERSIONE`.
macro_rules! numeri {
    ($in_numero:ident, $da_numero:ident, $tipo:ident, $($nome:ident = $n:literal),+) => {
        fn $in_numero(v: $tipo) -> u8 {
            match v { $($tipo::$nome => $n),+ }
        }
        fn $da_numero(n: u8) -> Result<$tipo, $crate::Guasto> {
            match n { $($n => Ok($tipo::$nome),)+ _ => Err($crate::Guasto::Rovinato) }
        }
    };
}
pub(crate) use numeri;
