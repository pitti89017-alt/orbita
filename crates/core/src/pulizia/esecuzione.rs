//! L'esecuzione: porta nel Cestino quello che l'utente ha confermato.
//!
//! Dall'anteprima può essere cambiato tutto. Perciò ogni voce si scrive nel registro, si riguarda da capo, si sposta,
//! e poi si controlla che nel Cestino sia finita proprio lei. Se una di queste cose non riesce, resta dov'era.

use super::{
    Adesso, Piano, Protetti, Registro, Salto, Stato, VocePiano, chi_c_e,
    piano::{Legati, controlla, permesso},
    registro::Nuova,
};
use crate::{Controllo, IdNodo, app::DaTogliere, doppioni::{al_suo_posto, resta_uguale}};
use orbita_platform::{Cestino, DataCartella, IdFile, Rifiuto, Tipo};
use std::{path::PathBuf, sync::Arc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Esito {
    NelCestino,
    /// È rimasta dov'era.
    Saltato(Salto),
    /// Non è più al suo posto, e nel Cestino non c'è o non è lei. Quello che si sa è nel registro.
    NonSo,
}

#[derive(Debug, Clone)]
pub struct VoceFatta {
    pub nodo: IdNodo,
    pub via: PathBuf,
    /// Un attimo prima di spostarla. Se è rimasta dov'era, quello dell'anteprima.
    pub peso: u64,
    /// Lo spazio che torna svuotando il Cestino.
    pub libera: u64,
    pub trattenuti: u64,
    pub esito: Esito,
}

#[derive(Debug, Clone)]
pub struct Riepilogo {
    /// Il numero nel registro. `None` se non si è provato a spostare niente.
    pub operazione: Option<u64>,
    /// Nello stesso ordine del piano.
    pub voci: Vec<VoceFatta>,
}

/// `adesso` si chiede per ogni voce: un'app può essere stata aperta mentre si spostava quella prima. `avanza` dice quante sono fatte.
pub fn esegui(piano: Piano, cestino: &dyn Cestino, registro: &mut Registro, protetti: &Protetti, adesso: &dyn Fn() -> Adesso<'static>, controllo: &Controllo, avanza: &dyn Fn(usize)) -> Riepilogo {
    let mut giro = Giro { cestino, registro, protetti, adesso, controllo, app: piano.app, legati: Legati::default(), operazione: None, basta: None };
    let voci = piano.voci.into_iter().enumerate().map(|(i, v)| {
        let (peso, libera, esito) = giro.una(&v);
        // Disinstallando, la prima è l'app: se resta, quello che ha lasciato non si tocca.
        if v.nodo == IdNodo(0) && giro.app.is_some() && esito != Esito::NelCestino {
            giro.basta.get_or_insert(Salto::AppRimasta);
        }
        avanza(i + 1);
        VoceFatta { nodo: v.nodo, via: v.via, peso, libera, trattenuti: if esito == Esito::NelCestino { peso - libera } else { 0 }, esito }
    });
    let voci = voci.collect();
    Riepilogo { operazione: giro.operazione, voci }
}

struct Giro<'a> {
    cestino: &'a dyn Cestino,
    registro: &'a mut Registro,
    protetti: &'a Protetti,
    adesso: &'a dyn Fn() -> Adesso<'static>,
    controllo: &'a Controllo,
    /// C'è se si sta disinstallando.
    app: Option<Arc<DaTogliere>>,
    /// I file con più nomi, delle voci già spostate.
    legati: Legati,
    operazione: Option<u64>,
    /// Perché da qui in poi non si sposta più niente.
    basta: Option<Salto>,
}

impl Giro<'_> {
    /// Il peso, quanto si libera e com'è andata.
    fn una(&mut self, v: &VocePiano) -> (u64, u64, Esito) {
        let resta = |s: Salto| (v.peso, 0, Esito::Saltato(s));
        let (None, Some(prima)) = (&v.salto, v.identita) else { return resta(v.salto.clone().unwrap_or(Salto::Cambiato)) };
        if self.basta.is_none() {
            self.basta = self.si_ferma();
        }
        if let Some(basta) = &self.basta {
            return resta(basta.clone());
        }

        let quando = (self.adesso)().quando;
        let segno = match &self.app {
            Some(d) => Some(format!("app:{}", d.nome())),
            None => v.regola.map(|r| r.id.clone()),
        };
        let nuova = Nuova { via: &v.via, regola: segno.as_deref(), id: prima.id, cartella: prima.tipo == Tipo::Cartella, peso: v.peso, libera: v.libera };
        let operazione = match self.operazione {
            Some(o) => Ok(o),
            None => self.registro.comincia(quando),
        };
        let Ok((operazione, voce)) = operazione.and_then(|o| Ok((o, self.registro.annota(o, &nuova, quando)?))) else {
            self.basta = Some(Salto::SenzaRegistro);
            return resta(Salto::SenzaRegistro);
        };
        self.operazione = Some(operazione);

        match self.sposta(v, prima.id, voce) {
            Ok((peso, libera)) => (peso, libera, Esito::NelCestino),
            Err(Esito::Saltato(perche)) => {
                let (chiave, app) = perche.chiave();
                if self.registro.salta(voce, chiave, app, quando).is_err() {
                    self.basta = Some(Salto::SenzaRegistro);
                }
                resta(perche)
            }
            Err(esito) => (v.peso, 0, esito),
        }
    }

    fn si_ferma(&self) -> Option<Salto> {
        if !self.controllo.si_continua() {
            return Some(Salto::Interrotto);
        }
        self.cestino.pronto().is_err().then_some(Salto::SenzaCestino)
    }

    fn sposta(&mut self, v: &VocePiano, id: IdFile, voce: u64) -> Result<(u64, u64), Esito> {
        let adesso = (self.adesso)();
        let app = self.app.clone();
        let (app, di_un_app) = (app.as_deref(), app.is_some());
        let guardata = controlla(&v.via, v.regola, app, &|i| v.e_lei(i, di_un_app), self.protetti, &adesso, self.controllo);
        // Di un doppione si rileggono il file e la copia che resta: per due file grandi ci vuole un po'.
        let uguale = guardata.is_ok() && v.resta.as_deref().is_none_or(|r| resta_uguale(&v.via, id, r, self.controllo));
        if !self.controllo.si_continua() {
            self.basta = Some(Salto::Interrotto);
            return Err(Esito::Saltato(Salto::Interrotto));
        }
        let (_, pesi) = guardata.map_err(Esito::Saltato)?;
        if !uguale {
            return Err(Esito::Saltato(Salto::CopiaCambiata));
        }
        // L'app può essere tornata dopo l'anteprima, e le sue cose le servono di nuovo.
        if app.is_some_and(|d| d.tolta() && d.app().symlink_metadata().is_ok()) {
            self.basta = Some(Salto::AppRimasta);
            return Err(Esito::Saltato(Salto::AppRimasta));
        }
        // Guardare una cartella grande può durare secondi: chi è e dov'è si richiede un attimo prima di toccarla.
        permesso(&v.via, v.regola, app, &|i| v.e_lei(i, di_un_app), self.protetti).map_err(Esito::Saltato)?;

        let data = DataCartella::di(&v.via);
        let dove = match self.cestino.sposta(&v.via) {
            Ok(dove) => dove,
            Err(no) => self.dov_e(v, id, no)?,
        };
        let lei = matches!(self.cestino.chi(&dove), Ok(Some(chi)) if chi == id);
        // Di un doppione si guarda anche che la copia che resta ci sia ancora, adesso che l'altra è partita.
        if !lei || v.resta.as_deref().is_some_and(|r| !al_suo_posto(&r.via, r.identita)) {
            // Se al suo posto c'è finito un altro, qualcuno sta lavorando proprio lì: ci si ferma.
            if !lei {
                self.basta = Some(Salto::Interrotto);
            }
            return Err(match self.cestino.rimetti(&dove, &v.via) {
                Ok(()) => Esito::Saltato(if lei { Salto::CopiaCambiata } else { Salto::Cambiato }),
                Err(_) => {
                    // Se non si può scrivere, il registro resta a «sto per spostarla»: lo chiarisce la prossima apertura.
                    let _ = self.registro.segna(voce, Stato::NonSo, Some(&dove), adesso.quando);
                    Esito::NonSo
                }
            });
        }
        if let Some(data) = data {
            data.rimetti();
        }
        let (peso, libera) = pesi.con(&mut self.legati);
        if self.registro.spostata(voce, &dove, peso, libera, adesso.quando).is_err() {
            self.basta = Some(Salto::SenzaRegistro);
            // Il registro non saprebbe dov'è. Se non si può nemmeno rimettere, è nel Cestino: alla prossima apertura lo si ritrova lì.
            if self.cestino.rimetti(&dove, &v.via).is_ok() {
                return Err(Esito::Saltato(Salto::SenzaRegistro));
            }
        }
        Ok((peso, libera))
    }

    /// Il sistema ha detto di no: di solito la voce è ancora al suo posto. Se non c'è più, conta dove si trova davvero.
    fn dov_e(&mut self, v: &VocePiano, id: IdFile, no: Rifiuto) -> Result<PathBuf, Esito> {
        match chi_c_e(&v.via) {
            Ok(Some(chi)) if chi == id => Err(Esito::Saltato(match no {
                Rifiuto::InUso => Salto::Occupato,
                Rifiuto::SenzaPermesso => Salto::SenzaPermesso,
                Rifiuto::NonCiSta => Salto::NonCiSta,
                Rifiuto::AltroDisco => Salto::AltroDisco,
                Rifiuto::Sparito | Rifiuto::Occupato | Rifiuto::Altro(_) => Salto::NonRiuscito,
            })),
            // Un attimo prima c'era, e adesso non è né lì né nel Cestino: non si può dire che è rimasta dov'era.
            _ => self.cestino.cerca(id, &v.via).ok_or(Esito::NonSo),
        }
    }
}
