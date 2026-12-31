//! Quello che parte da solo: l'elenco, e lo spegnere e riaccendere, con il suo posto nel Registro.

use crate::{Guasto, pulizia::Registro};
pub use orbita_platform::{Origine, VoceAvvio};
use std::{io, path::Path};

/// Perché una voce è rimasta com'era.
#[derive(Debug)]
pub enum NonCambiata {
    /// Il Registro non si scrive: non si è toccato niente.
    Registro(Guasto),
    Sistema(io::Error),
    /// Il sistema non ha risposto in tempo: può ancora farlo. La riga resta, così si può riaccendere.
    NonSo,
}

/// Prima si scrive cosa si sta per fare, poi si fa. Se il sistema rifiuta, non resta scritto.
pub fn cambia(registro: &mut Registro, etichetta: &str, nome: &str, accesa: bool, quando: i64, fai: impl FnOnce() -> io::Result<()>) -> Result<(), NonCambiata> {
    let numero = registro.annota_avvio(etichetta, nome, accesa, quando).map_err(NonCambiata::Registro)?;
    fai().map_err(|e| {
        if e.kind() == io::ErrorKind::TimedOut {
            return NonCambiata::NonSo;
        }
        let _ = registro.dimentica_avvio(numero);
        NonCambiata::Sistema(e)
    })
}

/// Quello che parte da solo, letto adesso.
pub fn voci(personale: &Path) -> Vec<VoceAvvio> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::avvio::voci(personale);
    #[cfg(windows)]
    {
        let _ = personale;
        orbita_platform_windows::avvio::voci()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = personale;
        Vec::new()
    }
}

/// Spegne o riaccende, dal prossimo accesso. Solo sul Mac.
pub fn chiedi_al_sistema(etichetta: &str, accesa: bool) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::avvio::cambia(etichetta, accesa);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (etichetta, accesa);
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// La pagina delle Impostazioni per quello che da qui non si cambia.
pub fn apri_impostazioni() -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return orbita_platform_macos::avvio::apri_elementi_login();
    #[cfg(windows)]
    return orbita_platform_windows::avvio::apri_impostazioni();
    #[cfg(not(any(target_os = "macos", windows)))]
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod prove {
    use super::*;

    fn registro() -> (tempfile::TempDir, Registro) {
        let d = tempfile::tempdir().unwrap();
        let r = Registro::apri(&d.path().join("registro.db")).unwrap();
        (d, r)
    }

    #[test]
    fn ogni_cambio_va_nel_registro_prima_di_farlo() {
        let (d, mut r) = registro();
        let dove = d.path().join("registro.db");
        cambia(&mut r, "com.ditta.x", "X", false, 5, || {
            // Mentre si fa, è già scritto.
            assert_eq!(Registro::apri(&dove).unwrap().cambi_avvio().unwrap().len(), 1);
            Ok(())
        })
        .unwrap();
        let c = r.cambi_avvio().unwrap().remove(0);
        assert_eq!((c.etichetta.as_str(), c.nome.as_str(), c.accesa, c.quando), ("com.ditta.x", "X", false, 5));
    }

    #[test]
    fn un_cambio_di_cui_non_si_sa_l_esito_resta_nel_registro() {
        let d = tempfile::tempdir().unwrap();
        let mut r = Registro::apri(&d.path().join("registro.db")).unwrap();
        let lento = || Err(io::ErrorKind::TimedOut.into());
        assert!(matches!(cambia(&mut r, "com.ditta.x", "X", false, 1, lento), Err(NonCambiata::NonSo)));
        assert_eq!(r.cambi_avvio().unwrap().len(), 1);
    }

    #[test]
    fn un_cambio_che_non_riesce_non_resta_nel_registro() {
        let (_d, mut r) = registro();
        let errore = cambia(&mut r, "com.ditta.x", "X", false, 5, || Err(io::Error::other("no"))).unwrap_err();
        assert!(matches!(errore, NonCambiata::Sistema(_)), "{errore:?}");
        assert_eq!(r.cambi_avvio().unwrap(), []);
    }
}
