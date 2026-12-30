//! Il diario: cosa Orbita ha chiesto agli strumenti dei sistemi, e com'è andata.
//!
//! È un file a parte dal registro. Il registro sa dove sono le cose nel Cestino: cambiarne la forma impedirebbe a una Orbita più vecchia di rimetterle a posto.

use super::{Adesso, Azione, Peso, Rifiutata, Trovata};
use crate::archivio::{self, Guasto, numeri};
use rusqlite::{Connection, Row, params};
use std::{path::Path, time::Duration};

const VERSIONE: u32 = 1;
const PAZIENZA: Duration = Duration::from_secs(2);

/// `certo`: il peso era esatto. `perche` e `parole` ci sono solo per quello che non è stato tolto.
const TABELLE: &str = "
CREATE TABLE voci (
    id INTEGER PRIMARY KEY AUTOINCREMENT, quando INTEGER NOT NULL, azione TEXT NOT NULL, regola TEXT NOT NULL, nome TEXT NOT NULL,
    peso INTEGER, certo INTEGER NOT NULL, stato INTEGER NOT NULL, perche TEXT, parole TEXT, liberati INTEGER
) STRICT;
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stato {
    /// Orbita sta per chiederlo, o lo strumento non ha ancora finito. Se resta così, lo chiarisce [`Diario::riconcilia`].
    Previsto,
    Fatta,
    Rifiutata,
    /// Si è interrotta, e lo strumento non dice com'è andata.
    NonSo,
}

numeri!(stato_in_numero, stato_da_numero, Stato, Previsto = 0, Fatta = 1, Rifiutata = 2, NonSo = 3);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fatta {
    pub numero: u64,
    pub quando: i64,
    pub azione: Azione,
    pub regola: String,
    pub nome: String,
    pub peso: Peso,
    pub stato: Stato,
    /// Perché non è stata tolta, e con le parole dello strumento se ne ha dette.
    pub perche: Option<(String, String)>,
    /// Lo spazio in più sul disco, misurato subito dopo.
    pub liberati: Option<u64>,
}

pub struct Diario {
    db: Connection,
    ricominciato: bool,
}

impl Diario {
    pub fn apri(dove: &Path) -> Result<Diario, Guasto> {
        let (db, ricominciato) = archivio::apri(dove, VERSIONE, TABELLE, true)?;
        db.busy_timeout(PAZIENZA)?;
        db.pragma_update(None, "synchronous", "EXTRA")?;
        db.pragma_update(None, "fullfsync", true)?;
        Ok(Diario { db, ricominciato })
    }

    /// Vero se quello di prima non si capiva ed è stato messo da parte.
    pub fn ricominciato(&self) -> bool {
        self.ricominciato
    }

    /// Da chiamare prima di chiedere: se non riesce, non si chiede.
    pub fn annota(&mut self, azione: &Azione, t: &Trovata, quando: i64) -> Result<u64, Guasto> {
        let (peso, certo) = match t.peso {
            Peso::Esatto(p) => (Some(p), true),
            Peso::Almeno(p) => (Some(p), false),
            Peso::NonSiSa => (None, false),
        };
        self.db.execute(
            "INSERT INTO voci (quando, azione, regola, nome, peso, certo, stato) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![quando, azione.to_string(), t.regola, t.nome, peso, certo, stato_in_numero(Stato::Previsto)],
        )?;
        Ok(self.db.last_insert_rowid() as u64)
    }

    pub fn fatta(&mut self, voce: u64, liberati: Option<u64>) -> Result<(), Guasto> {
        self.cambia(voce, Stato::Fatta, None, liberati)
    }

    pub fn rifiutata(&mut self, voce: u64, perche: &Rifiutata) -> Result<(), Guasto> {
        let parole = if let Rifiutata::Altro(p) = perche { p } else { "" };
        self.cambia(voce, Stato::Rifiutata, Some((in_parola(perche), parole)), None)
    }

    fn cambia(&mut self, voce: u64, stato: Stato, perche: Option<(&str, &str)>, liberati: Option<u64>) -> Result<(), Guasto> {
        let (perche, parole) = perche.unzip();
        let cambiate = self.db.execute("UPDATE voci SET stato = ?, perche = ?, parole = ?, liberati = ? WHERE id = ?", params![stato_in_numero(stato), perche, parole, liberati, voce])?;
        if cambiate == 1 { Ok(()) } else { Err(Guasto::Rovinato) }
    }

    /// Dalla più recente.
    pub fn voci(&self) -> Result<Vec<Fatta>, Guasto> {
        let mut chiedi = self.db.prepare("SELECT id, quando, azione, regola, nome, peso, certo, stato, perche, parole, liberati FROM voci ORDER BY id DESC")?;
        let mut righe = chiedi.query([])?;
        let mut voci = Vec::new();
        while let Some(r) = righe.next()? {
            voci.push(voce(r)?);
        }
        Ok(voci)
    }

    /// Chiarisce quello che era rimasto a metà, guardando com'è adesso. Da chiamare quando non c'è niente in corso.
    pub fn riconcilia(&mut self, adesso: &dyn Fn(&Azione) -> Adesso) -> Result<(), Guasto> {
        for v in self.voci()?.into_iter().filter(|v| matches!(v.stato, Stato::Previsto | Stato::NonSo)) {
            match adesso(&v.azione) {
                Adesso::NonCePiu => self.fatta(v.numero, None)?,
                Adesso::CE | Adesso::InUso => self.cambia(v.numero, Stato::Rifiutata, Some(("interrotta", "")), None)?,
                Adesso::NonSiSa if v.stato == Stato::Previsto => self.cambia(v.numero, Stato::NonSo, None, None)?,
                Adesso::NonSiSa => {}
            }
        }
        Ok(())
    }
}

/// Una parola fissa per ogni motivo: la usano il diario e la finestra.
pub(crate) fn in_parola(perche: &Rifiutata) -> &'static str {
    match perche {
        Rifiutata::InUso => "in-uso",
        Rifiutata::Sparita => "sparita",
        Rifiutata::Spento => "spento",
        Rifiutata::NonRisponde => "non-risponde",
        Rifiutata::Resta => "resta",
        Rifiutata::Lento => "lento",
        Rifiutata::Altro(_) => "altro",
    }
}

fn voce(r: &Row) -> Result<Fatta, Guasto> {
    Ok(Fatta {
        numero: r.get(0)?,
        quando: r.get(1)?,
        azione: r.get::<_, String>(2)?.parse().map_err(|_| Guasto::Rovinato)?,
        regola: r.get(3)?,
        nome: r.get(4)?,
        peso: match (r.get(5)?, r.get(6)?) {
            (Some(p), true) => Peso::Esatto(p),
            (Some(p), false) => Peso::Almeno(p),
            (None, _) => Peso::NonSiSa,
        },
        stato: stato_da_numero(r.get(7)?)?,
        perche: r.get::<_, Option<String>>(8)?.zip(r.get(9)?),
        liberati: r.get(10)?,
    })
}
