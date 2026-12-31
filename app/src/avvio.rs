//! La parte «All’avvio» della pagina App. Come per le app, la finestra manda solo numeri: cosa si tocca lo decide l'elenco mostrato.

use crate::{apri, cestino::Cestinaio};
use orbita_core::avvio::{Origine, VoceAvvio};
use serde::Serialize;
use std::{io, sync::Mutex};

#[derive(Debug, Serialize)]
pub struct ElencoAvvio {
    /// Il numero da rimandare con ogni richiesta.
    pub elenco: u64,
    pub sistema: &'static str,
    pub voci: Vec<AvvioRiga>,
}

#[derive(Debug, Serialize)]
pub struct AvvioRiga {
    pub id: usize,
    /// L'app di cui è, o il nome con cui il sistema la conosce.
    pub nome: String,
    pub etichetta: String,
    /// «tua», «di-tutti» o «sistema».
    pub da: &'static str,
    /// Vuoto se non si sa.
    pub accesa: Option<bool>,
    pub spegnibile: bool,
    pub dove: String,
}

/// L'ultimo elenco mostrato.
#[derive(Default)]
pub struct Avvio {
    visto: Mutex<(u64, Vec<VoceAvvio>)>,
}

impl Avvio {
    pub fn elenco(&self, voci: Vec<VoceAvvio>) -> ElencoAvvio {
        let righe = voci.iter().enumerate().map(riga).collect();
        let mut visto = apri(&self.visto);
        *visto = (visto.0 + 1, voci);
        ElencoAvvio { elenco: visto.0, sistema: std::env::consts::OS, voci: righe }
    }

    /// Spegne o riaccende la voce `id` di quell'elenco. `adesso` rilegge: conta com'è ora, non com'era quando si è mostrata.
    #[allow(clippy::too_many_arguments)]
    pub fn cambia(&self, elenco: u64, id: usize, accesa: bool, adesso: &dyn Fn() -> Vec<VoceAvvio>, registro: &Cestinaio, fai: &dyn Fn(&str, bool) -> io::Result<()>, quando: i64) -> Result<(), String> {
        let vista = {
            let visto = apri(&self.visto);
            (visto.0 == elenco).then(|| visto.1.get(id).cloned()).flatten()
        }
        .ok_or("L’elenco è di prima: va riletto.")?;
        if !vista.si_cambia() {
            return Err("Questa voce si cambia solo dalle Impostazioni.".into());
        }
        if !adesso().iter().any(|v| v.via == vista.via && v.etichetta == vista.etichetta && v.si_cambia()) {
            return Err("La voce è cambiata da quando è stato letto l’elenco: non l’ho toccata.".into());
        }
        registro.cambia_avvio(&vista.etichetta, nome(&vista), accesa, quando, fai)
    }
}

fn nome(v: &VoceAvvio) -> &str {
    v.app.as_deref().unwrap_or(&v.etichetta)
}

fn riga((id, v): (usize, &VoceAvvio)) -> AvvioRiga {
    let da = match v.da {
        Origine::Tua => "tua",
        Origine::DiTutti => "di-tutti",
        Origine::Sistema => "sistema",
    };
    AvvioRiga { id, nome: nome(v).into(), etichetta: v.etichetta.clone(), da, accesa: v.accesa, spegnibile: v.si_cambia(), dove: v.via.to_string_lossy().into_owned() }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::cestino::Cestinaio;
    use orbita_core::avvio::{Origine, VoceAvvio};
    use std::{cell::RefCell, io};

    fn voce(etichetta: &str, app: Option<&str>, da: Origine, spegnibile: bool) -> VoceAvvio {
        VoceAvvio { etichetta: etichetta.into(), app: app.map(Into::into), da, accesa: Some(true), spegnibile, via: format!("/x/{etichetta}.plist").into() }
    }

    fn voci() -> Vec<VoceAvvio> {
        vec![voce("com.ditta.mia", Some("Mia"), Origine::Tua, true), voce("com.ditta.demone", None, Origine::Sistema, false)]
    }

    struct Prova {
        _d: tempfile::TempDir,
        registro: Cestinaio,
        avvio: Avvio,
        chiesto: RefCell<Vec<(String, bool)>>,
    }

    impl Prova {
        fn nuova() -> Prova {
            let d = tempfile::tempdir().unwrap();
            let registro = Cestinaio::nuovo(d.path().join("registro.db"));
            Prova { _d: d, registro, avvio: Avvio::default(), chiesto: RefCell::default() }
        }

        fn cambia(&self, elenco: u64, id: usize, accesa: bool, adesso: Vec<VoceAvvio>) -> Result<(), String> {
            let fai = |e: &str, a: bool| {
                self.chiesto.borrow_mut().push((e.to_string(), a));
                Ok(())
            };
            self.avvio.cambia(elenco, id, accesa, &|| adesso.clone(), &self.registro, &fai, 100)
        }
    }

    #[test]
    fn l_elenco_dice_il_nome_dell_app_e_di_chi_e_la_voce() {
        let e = Avvio::default().elenco(voci());
        let visto: Vec<_> = e.voci.iter().map(|v| (v.id, v.nome.as_str(), v.etichetta.as_str(), v.da, v.spegnibile)).collect();
        assert_eq!(visto, [(0, "Mia", "com.ditta.mia", "tua", true), (1, "com.ditta.demone", "com.ditta.demone", "sistema", false)]);
    }

    #[test]
    fn si_tocca_solo_una_voce_mostrata_e_spegnibile() {
        let p = Prova::nuova();
        let e = p.avvio.elenco(voci()).elenco;
        for (elenco, id) in [(e, 1), (e, 7), (e + 1, 0)] {
            assert!(p.cambia(elenco, id, false, voci()).is_err(), "{elenco} {id}");
        }
        assert!(p.chiesto.borrow().is_empty());
        p.cambia(e, 0, false, voci()).unwrap();
        assert_eq!(*p.chiesto.borrow(), [("com.ditta.mia".to_string(), false)]);
    }

    #[test]
    fn se_intanto_la_voce_e_cambiata_non_si_tocca() {
        let p = Prova::nuova();
        let e = p.avvio.elenco(voci()).elenco;
        // Sparita, o non più spegnibile: per esempio è comparsa la stessa etichetta altrove.
        for adesso in [vec![], vec![VoceAvvio { spegnibile: false, ..voci().remove(0) }], vec![VoceAvvio { etichetta: "com.ditta.altra".into(), ..voci().remove(0) }]] {
            assert!(p.cambia(e, 0, false, adesso).is_err());
        }
        assert!(p.chiesto.borrow().is_empty());
    }

    #[test]
    fn quello_che_spengo_si_riaccende_dal_registro() {
        let p = Prova::nuova();
        let e = p.avvio.elenco(voci()).elenco;
        p.cambia(e, 0, false, voci()).unwrap();
        let cambi = p.registro.cambi_avvio().unwrap();
        assert_eq!((cambi.len(), cambi[0].nome.as_str(), cambi[0].accesa, cambi[0].riaccendibile), (1, "Mia", false, true));
        let numero = cambi[0].numero;
        let fai = |e: &str, a: bool| {
            p.chiesto.borrow_mut().push((e.to_string(), a));
            Ok(())
        };
        p.registro.riaccendi(numero, &fai, 200).unwrap();
        assert_eq!(p.chiesto.borrow().last(), Some(&("com.ditta.mia".to_string(), true)));
        let cambi = p.registro.cambi_avvio().unwrap();
        assert_eq!(cambi.iter().map(|c| (c.accesa, c.riaccendibile)).collect::<Vec<_>>(), [(true, false), (false, false)]);
        // Un numero già usato, o inventato, non fa niente.
        assert!(p.registro.riaccendi(numero, &fai, 300).is_err());
        assert!(p.registro.riaccendi(999, &fai, 300).is_err());
        assert_eq!(p.chiesto.borrow().len(), 2);
    }

    #[test]
    fn se_il_sistema_rifiuta_si_dice_e_non_resta_scritto() {
        let p = Prova::nuova();
        let e = p.avvio.elenco(voci()).elenco;
        let no = |_: &str, _: bool| Err(io::Error::other("negato"));
        let errore = p.avvio.cambia(e, 0, false, &voci, &p.registro, &no, 100).unwrap_err();
        assert!(errore.contains("negato"), "{errore}");
        assert_eq!(p.registro.cambi_avvio().unwrap().len(), 0);
    }

    #[test]
    fn se_il_sistema_non_risponde_in_tempo_non_si_dice_che_non_e_cambiato_niente() {
        let p = Prova::nuova();
        let e = p.avvio.elenco(voci()).elenco;
        let lento = |_: &str, _: bool| Err(io::ErrorKind::TimedOut.into());
        let errore = p.avvio.cambia(e, 0, false, &voci, &p.registro, &lento, 100).unwrap_err();
        assert!(errore.contains("non so se è riuscito") && !errore.contains("non è cambiato niente"), "{errore}");
        assert_eq!(p.registro.cambi_avvio().unwrap().len(), 1);
    }
}
