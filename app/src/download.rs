//! La pagina «Download»: l'elenco, e cosa si toglierebbe. La finestra manda solo numeri.

use crate::{apri, pulizia::Perche};
use orbita_core::{
    Controllo,
    download::{Categoria, Scaricato, anteprima, elenco, installer_di},
    pulizia::{Adesso, Divieto, NientePiano, Piano, Posti, Protetti, Salto},
};
use orbita_platform::{Installata, Lettore};
use serde::Serialize;
use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Un elenco di prima, o un numero che la finestra non ha avuto.
const VECCHIO: &str = "L’elenco dei download è di prima: va riletto.";

#[derive(Debug, Serialize)]
pub struct ElencoDownload {
    /// Il numero da rimandare con l'anteprima.
    pub elenco: u64,
    pub cartella: String,
    /// Il sistema non lascia leggere la cartella.
    pub negato: bool,
    /// Qualche voce non si è lasciata leggere.
    pub incompleto: bool,
    pub voci: Vec<VoceDownload>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoceDownload {
    pub id: usize,
    pub nome: String,
    pub via: String,
    pub tipo: &'static str,
    pub peso: u64,
    pub parziale: bool,
    /// Secondi dal 1970, zero se non si sa.
    pub arrivato: i64,
    pub sito: Option<String>,
    /// L'app installata di cui sembra l'installer.
    pub installer_di: Option<String>,
    pub fermo: Option<Perche>,
    /// C'è un file identico da un'altra parte, secondo l'ultima ricerca di doppioni.
    pub ha_una_copia: bool,
}

impl ElencoDownload {
    pub fn segna_copie(&mut self, con: &HashSet<PathBuf>) {
        self.voci.iter_mut().for_each(|v| v.ha_una_copia = con.contains(Path::new(&v.via)));
    }
}

#[derive(Default)]
struct Visto {
    elenco: u64,
    voci: Arc<Vec<Scaricato>>,
}

/// L'ultimo elenco dei download mostrato.
#[derive(Default)]
pub struct Scaricati {
    visto: Mutex<Visto>,
    /// La lettura in corso.
    leggendo: Mutex<Arc<Controllo>>,
}

impl Scaricati {
    /// Il turno di una lettura nuova: quella di prima si ferma. Si prende all'arrivo della richiesta, prima di ogni
    /// altro lavoro, così una richiesta vecchia che si prepara lentamente non ferma quella nuova.
    pub fn turno(&self) -> Arc<Controllo> {
        let turno = Arc::new(Controllo::default());
        std::mem::replace(&mut *apri(&self.leggendo), turno.clone()).annulla();
        turno
    }

    /// Ferma la lettura in corso: la pagina è stata lasciata.
    pub fn basta(&self) {
        apri(&self.leggendo).annulla();
    }

    /// Legge la cartella e numera le voci. `None` se il turno è passato o si è lasciata la pagina.
    pub fn elenco(&self, turno: &Controllo, cartella: Option<PathBuf>, posti: &Posti, app: &[Installata], lettore: &dyn Lettore) -> Result<Option<ElencoDownload>, String> {
        let cartella = cartella.ok_or("Non trovo la cartella Download.")?;
        let letto = match elenco(&cartella, posti, lettore, turno) {
            Ok(Some(e)) => Some(e),
            Ok(None) => return Ok(None),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => None,
            Err(e) => return Err(format!("La cartella Download non si può leggere: {e}")),
        };
        let negato = letto.is_none();
        let (voci, incompleto) = letto.map_or_else(Default::default, |e| (e.voci, e.incompleto));
        let righe = voci.iter().enumerate().map(|(id, s)| riga(id, s, app)).collect();
        let mut visto = apri(&self.visto);
        if turno.annullato() {
            return Ok(None);
        }
        *visto = Visto { elenco: visto.elenco + 1, voci: Arc::new(voci) };
        Ok(Some(ElencoDownload { elenco: visto.elenco, cartella: cartella.to_string_lossy().into_owned(), negato, incompleto, voci: righe }))
    }

    /// Cosa succederebbe togliendo le voci `scelti` di quell'elenco. `None` se è stata annullata.
    pub fn anteprima(&self, elenco: u64, scelti: &[u32], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Option<Piano>, String> {
        let voci = {
            let visto = apri(&self.visto);
            if visto.elenco != elenco {
                return Err(VECCHIO.into());
            }
            visto.voci.clone()
        };
        let scelti: Vec<usize> = scelti.iter().map(|n| *n as usize).collect();
        match anteprima(&voci, &scelti, protetti, adesso, controllo) {
            Ok(piano) => Ok(Some(piano)),
            Err(NientePiano::Annullato) => Ok(None),
            Err(NientePiano::NumeroInventato) => Err(VECCHIO.into()),
        }
    }
}

fn riga(id: usize, s: &Scaricato, app: &[Installata]) -> VoceDownload {
    let nome = s.via.file_name().unwrap_or_default().to_string_lossy().into_owned();
    VoceDownload {
        id,
        via: s.via.to_string_lossy().into_owned(),
        tipo: tipo(s.categoria),
        peso: s.peso,
        parziale: s.parziale,
        arrivato: s.arrivato,
        sito: s.sito.clone(),
        installer_di: (s.categoria == Categoria::Installer).then(|| installer_di(&nome, app)).flatten().map(str::to_string),
        fermo: s.fermo.map(|d| {
            Perche::from(&match d {
                Divieto::NonSiLegge(_) => Salto::SenzaPermesso,
                d => Salto::Vietato(d),
            })
        }),
        nome,
        ha_una_copia: false,
    }
}

fn tipo(c: Categoria) -> &'static str {
    match c {
        Categoria::Cartella => "cartella",
        Categoria::Installer => "installer",
        Categoria::Archivio => "archivio",
        Categoria::Documento => "documento",
        Categoria::Immagine => "immagine",
        Categoria::Video => "video",
        Categoria::Audio => "audio",
        Categoria::Altro => "altro",
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::pulizia::comune::{Banco, MB, adesso};
    use orbita_core::pulizia::Sistema;
    use orbita_platform::LettoreNormale;

    fn banco() -> Banco {
        let b = Banco::nuovo(Sistema::Macos);
        b.file("Downloads/Slack-4.39.dmg", 3 * MB);
        b.file("Downloads/foto.zip", 2 * MB);
        b.file("Downloads/Strumento.app/Contents/x", MB);
        b
    }

    fn leggi(s: &Scaricati, b: &Banco) -> ElencoDownload {
        let app = [Installata { nome: "Slack".into(), ..Default::default() }];
        s.elenco(&s.turno(), Some(b.via("Downloads")), &b.posti, &app, &LettoreNormale).unwrap().unwrap()
    }

    #[test]
    fn la_finestra_riceve_righe_numerate_e_parole_che_conosce() {
        let b = banco();
        let e = leggi(&Scaricati::default(), &b);
        assert!(!e.negato && !e.incompleto);
        assert_eq!(e.voci.iter().map(|v| (v.id, v.nome.as_str(), v.tipo)).collect::<Vec<_>>(), [(0, "Slack-4.39.dmg", "installer"), (1, "foto.zip", "archivio"), (2, "Strumento.app", "cartella")]);
        assert_eq!(e.voci.iter().map(|v| v.installer_di.as_deref()).collect::<Vec<_>>(), [Some("Slack"), None, None]);
        assert_eq!(e.voci.iter().map(|v| v.fermo.as_ref().map(|p| p.perche.as_str())).collect::<Vec<_>>(), [None, None, Some("vietato")]);
        assert!(e.voci.iter().all(|v| v.arrivato > 0 && v.via.ends_with(&v.nome)));
    }

    #[test]
    fn un_numero_di_un_elenco_di_prima_si_rifiuta() {
        let b = banco();
        let s = Scaricati::default();
        let prima = leggi(&s, &b).elenco;
        let dopo = leggi(&s, &b).elenco;
        assert!(dopo > prima);
        let protetti = Protetti::con(&b.posti, &[]);
        let ora = Adesso { quando: adesso(), aperte: Some(vec![]), ..Adesso::del_sistema() };
        let prova = |elenco, scelti: &[u32]| s.anteprima(elenco, scelti, &protetti, &ora, &Controllo::default());
        assert!(prova(prima, &[0]).is_err() && prova(dopo, &[9]).is_err() && prova(dopo, &[u32::MAX]).is_err());
        let piano = prova(dopo, &[1]).unwrap().unwrap();
        assert_eq!((piano.voci.len(), piano.voci[0].nodo.0, &piano.voci[0].salto), (1, 1, &None));
        let c = Controllo::default();
        c.annulla();
        assert!(s.anteprima(dopo, &[1], &protetti, &ora, &c).unwrap().is_none());
    }

    #[test]
    fn si_segna_chi_ha_una_copia_da_un_altra_parte() {
        let b = banco();
        let mut e = leggi(&Scaricati::default(), &b);
        e.segna_copie(&[b.via("Downloads/foto.zip"), b.via("Documents/altro")].into());
        assert_eq!(e.voci.iter().map(|v| v.ha_una_copia).collect::<Vec<_>>(), [false, true, false]);
    }

    #[test]
    fn senza_cartella_o_senza_permesso_lo_dice() {
        let b = banco();
        let s = Scaricati::default();
        assert!(s.elenco(&s.turno(), None, &b.posti, &[], &LettoreNormale).is_err());
        assert!(s.elenco(&s.turno(), Some(b.via("Downloads/non-c-e")), &b.posti, &[], &LettoreNormale).is_err());
        struct Chiuso;
        impl Lettore for Chiuso {
            fn nome(&self) -> &'static str {
                "chiuso"
            }
            fn leggi(&self, _: &Path, _: &mut dyn FnMut(orbita_platform::Voce)) -> std::io::Result<()> {
                Err(std::io::ErrorKind::PermissionDenied.into())
            }
        }
        let e = s.elenco(&s.turno(), Some(b.via("Downloads")), &b.posti, &[], &Chiuso).unwrap().unwrap();
        assert!(e.negato && e.voci.is_empty());
    }

    #[test]
    fn una_lettura_superata_non_ne_ferma_una_piu_nuova_e_quella_lasciata_si_ferma() {
        let b = banco();
        let s = Scaricati::default();
        let leggi = |turno: &Controllo| s.elenco(turno, Some(b.via("Downloads")), &b.posti, &[], &LettoreNormale).unwrap();
        // Il turno si prende all'arrivo della richiesta: poi non conta chi finisce prima di prepararsi.
        let (vecchia, nuova) = (s.turno(), s.turno());
        assert!(leggi(&vecchia).is_none());
        assert!(leggi(&nuova).is_some());
        let lasciata = s.turno();
        s.basta();
        assert!(leggi(&lasciata).is_none());
    }
}
