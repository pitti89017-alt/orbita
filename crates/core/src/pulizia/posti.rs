//! Le cartelle da cui partono le regole.

use std::{
    io,
    path::{Path, PathBuf},
};

/// Percorsi veri, senza collegamenti in mezzo, come li conosce chi usa il computer.
#[derive(Debug, Clone, Default)]
pub struct Posti {
    pub personale: PathBuf,
    /// Mac: «Library/Caches».
    pub cache: Option<PathBuf>,
    /// Mac: «Library/Logs».
    pub log: Option<PathBuf>,
    pub temporanei: Option<PathBuf>,
    /// Windows: «AppData\Local».
    pub locale: Option<PathBuf>,
}

/// Le cartelle di partenza, con il nome che hanno nelle regole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Base {
    Personale,
    Cache,
    Log,
    Temporanei,
    Locale,
}

impl Base {
    pub const TUTTE: [Base; 5] = [Base::Personale, Base::Cache, Base::Log, Base::Temporanei, Base::Locale];

    pub fn nome(self) -> &'static str {
        match self {
            Base::Personale => "personale",
            Base::Cache => "cache",
            Base::Log => "log",
            Base::Temporanei => "temporanei",
            Base::Locale => "locale",
        }
    }
}

impl Posti {
    /// Li chiede al sistema. Quelli che mancano restano vuoti, e le loro regole non trovano niente.
    pub fn del_sistema() -> io::Result<Posti> {
        let c_e = |via: PathBuf| percorso_vero(&via).ok();
        #[cfg(windows)]
        {
            let (personale, locale) = orbita_platform_windows::cartelle_utente().ok_or(io::ErrorKind::NotFound)?;
            let locale = c_e(locale);
            // Non si usa la variabile TEMP: chiunque può farla puntare ai documenti.
            let temporanei = locale.as_ref().and_then(|l| c_e(l.join("Temp")));
            Ok(Posti { personale: percorso_vero(&personale)?, temporanei, locale, cache: None, log: None })
        }
        #[cfg(not(windows))]
        {
            let personale = percorso_vero(&std::env::home_dir().ok_or(io::ErrorKind::NotFound)?)?;
            #[cfg(target_os = "macos")]
            return Ok(Posti {
                cache: c_e(personale.join("Library/Caches")),
                log: c_e(personale.join("Library/Logs")),
                temporanei: orbita_platform_macos::temporanei().and_then(c_e),
                locale: None,
                personale,
            });
            #[cfg(not(target_os = "macos"))]
            {
                let _ = c_e;
                Ok(Posti { personale, ..Default::default() })
            }
        }
    }

    pub(super) fn base(&self, quale: Base) -> Option<&Path> {
        let via = match quale {
            Base::Personale => Some(&self.personale),
            Base::Cache => self.cache.as_ref(),
            Base::Log => self.log.as_ref(),
            Base::Temporanei => self.temporanei.as_ref(),
            Base::Locale => self.locale.as_ref(),
        };
        via.map(PathBuf::as_path).filter(|v| v.is_absolute())
    }
}

/// Il percorso con i collegamenti già risolti. Si usa una volta sola per i posti noti: su Mac anche «/var» è un collegamento.
pub fn percorso_vero(via: &Path) -> io::Result<PathBuf> {
    let vero = via.canonicalize()?;
    #[cfg(windows)]
    if let Some(corto) = vero.to_str().and_then(|v| v.strip_prefix(r"\\?\")).filter(|v| v.as_bytes().get(1) == Some(&b':')) {
        return Ok(corto.into());
    }
    Ok(vero)
}
