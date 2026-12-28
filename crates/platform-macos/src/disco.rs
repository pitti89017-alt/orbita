//! Lo spazio del disco di macOS: più volumi APFS che si dividono gli stessi byte.

/// I tre numeri che `getattrlist` dà per un volume: capienza, liberi, usati dal volume.
///
/// Formato: man 2 getattrlist. Prima la lunghezza, poi gli attributi nell'ordine dei loro bit.
fn interpreta(dati: &[u8]) -> Option<[u64; 3]> {
    let lunga = u32::from_ne_bytes(dati.get(..4)?.try_into().ok()?);
    if lunga != 28 {
        return None;
    }
    let numero = |i: usize| Some(u64::from_ne_bytes(dati.get(4 + i * 8..12 + i * 8)?.try_into().ok()?));
    Some([numero(0)?, numero(1)?, numero(2)?])
}

/// «/dev/disk3s5» e «/dev/disk3s1s1» stanno nello stesso contenitore, «disk3».
fn contenitore(da: &str) -> Option<&str> {
    let nome = da.strip_prefix("/dev/")?;
    let cifre = nome.strip_prefix("disk")?.bytes().take_while(u8::is_ascii_digit).count();
    (cifre > 0).then(|| &nome[..4 + cifre])
}

#[cfg(target_os = "macos")]
pub use mac::disco_di_sistema;

#[cfg(target_os = "macos")]
mod mac {
    use super::{contenitore, interpreta};
    use orbita_platform::{Disco, Ruolo, Volume};
    use std::{
        ffi::{CStr, OsStr, c_char},
        io,
        mem::MaybeUninit,
        os::unix::ffi::OsStrExt,
        path::PathBuf,
        ptr::null_mut,
    };

    const DATI: &str = "/System/Volumes/Data";

    pub fn disco_di_sistema() -> io::Result<Disco> {
        let montati = montati()?;
        // Da macOS 10.15 i dati stanno in un volume loro. Se non c'è, il disco è uno solo.
        let mio = montati.iter().find(|m| m.punto.as_os_str() == DATI).or_else(|| montati.iter().find(|m| m.punto.as_os_str() == "/"));
        let mio = mio.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "volume dei dati non trovato"))?;
        let [capienza, liberi, usati] = spazi(mio)?;
        let altri = montati
            .iter()
            .filter(|m| m.punto != mio.punto && m.contenitore.is_some() && m.contenitore == mio.contenitore)
            .filter_map(|m| {
                let ruolo = if m.punto.as_os_str() == "/" { Ruolo::Sistema } else { Ruolo::Servizio };
                Some(Volume { nome: m.nome(), punto: m.punto.clone(), usati: spazi(m).ok()?[2], ruolo })
            })
            .collect();
        Ok(Disco::nuovo(capienza, liberi, Volume { nome: mio.nome(), punto: mio.punto.clone(), usati, ruolo: Ruolo::Dati }, altri))
    }

    struct Montato {
        punto: PathBuf,
        contenitore: Option<String>,
    }

    impl Montato {
        fn nome(&self) -> String {
            self.punto.file_name().map_or_else(|| "macOS".into(), |n| n.to_string_lossy().into_owned())
        }
    }

    fn montati() -> io::Result<Vec<Montato>> {
        // SAFETY: senza spazio dove scrivere, il sistema dice solo quanti sono.
        let quanti = unsafe { libc::getfsstat(null_mut(), 0, libc::MNT_NOWAIT) };
        if quanti < 0 {
            return Err(io::Error::last_os_error());
        }
        // Qualche posto in più, se nel frattempo si collega un disco.
        let mut v = vec![MaybeUninit::<libc::statfs>::zeroed(); quanti as usize + 8];
        // SAFETY: il sistema scrive al massimo la grandezza indicata, che è quella di `v`.
        let quanti = unsafe { libc::getfsstat(v.as_mut_ptr().cast(), size_of_val(v.as_slice()) as i32, libc::MNT_NOWAIT) };
        if quanti < 0 {
            return Err(io::Error::last_os_error());
        }
        let testo = |c: &[c_char]| -> Vec<u8> { c.iter().take_while(|b| **b != 0).map(|b| *b as u8).collect() };
        Ok(v[..quanti as usize]
            .iter()
            .map(|m| {
                // SAFETY: i primi `quanti` li ha riempiti il sistema, e tutti partivano da zeri.
                let m = unsafe { m.assume_init_ref() };
                let da = String::from_utf8_lossy(&testo(&m.f_mntfromname)).into_owned();
                Montato { punto: OsStr::from_bytes(&testo(&m.f_mntonname)).into(), contenitore: contenitore(&da).map(Into::into) }
            })
            .collect())
    }

    fn spazi(m: &Montato) -> io::Result<[u64; 3]> {
        let mut punto = m.punto.as_os_str().as_bytes().to_vec();
        punto.push(0);
        let punto = CStr::from_bytes_with_nul(&punto).map_err(io::Error::other)?;
        let mut richiesta = libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: 0,
            volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_SIZE | libc::ATTR_VOL_SPACEFREE | libc::ATTR_VOL_SPACEUSED,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        };
        let mut dati = [0_u8; 64];
        // SAFETY: il percorso finisce con zero, `richiesta` è inizializzata e il sistema scrive al massimo `dati.len()` byte.
        let esito = unsafe { libc::getattrlist(punto.as_ptr(), (&raw mut richiesta).cast(), dati.as_mut_ptr().cast(), dati.len(), 0) };
        if esito != 0 {
            return Err(io::Error::last_os_error());
        }
        interpreta(&dati).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "spazio del volume non riconosciuto"))
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn legge_i_tre_numeri_e_rifiuta_forme_diverse() {
        let mut dati = 28_u32.to_ne_bytes().to_vec();
        for n in [494_384_795_648_u64, 100, 224_300_000_000] {
            dati.extend(n.to_ne_bytes());
        }
        assert_eq!(interpreta(&dati), Some([494_384_795_648, 100, 224_300_000_000]));
        assert_eq!(interpreta(&dati[..20]), None);
        dati[0] = 20;
        assert_eq!(interpreta(&dati), None);
    }

    #[test]
    fn riconosce_il_contenitore() {
        assert_eq!(contenitore("/dev/disk3s5"), Some("disk3"));
        assert_eq!(contenitore("/dev/disk3s1s1"), Some("disk3"));
        assert_eq!(contenitore("/dev/disk13s1"), Some("disk13"));
        for no in ["devfs", "map auto_home", "/dev/disk", "//utente@nas/cartella"] {
            assert_eq!(contenitore(no), None, "{no}");
        }
    }
}
