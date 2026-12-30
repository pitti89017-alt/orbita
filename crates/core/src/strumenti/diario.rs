//! Il diario: cosa Orbita ha chiesto agli strumenti dei sistemi, e com'è andata.
//!
//! È un file a parte dal registro. Il registro sa dove sono le cose nel Cestino: cambiarne la forma impedirebbe a una Orbita più vecchia di rimetterle a posto.

use super::{Adesso, Azione, Peso, Rifiutata, Trovata};
use crate::archivio::{self, Guasto, numeri};
use rusqlite::{Connection, Row, params};
use std::{path::Path, time::Duration};

const VERSIONE: u32 = 1;
const PAZIENZA: Duration = Duration::from_secs(2);
/// Per quanti secondi una cosa lasciata a metà può essere ancora in corso: lo strumento va avanti anche se Orbita si è chiusa.
const IN_CORSO: i64 = 15 * 60;

/// `stima`: come leggere il peso, [`in_colonne`]. `perche` e `parole` ci sono solo per quello che non è stato tolto.
const TABELLE: &str = "
CREATE TABLE voci (
    id INTEGER PRIMARY KEY AUTOINCREMENT, quando INTEGER NOT NULL, azione TEXT NOT NULL, regola TEXT NOT NULL, nome TEXT NOT NULL,
    peso INTEGER, stima INTEGER NOT NULL, stato INTEGER NOT NULL, perche TEXT, parole TEXT, liberati INTEGER
) STRICT;
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stato {
    /// Orbita sta per chiederlo, o non sa com'è andata. Lo chiarisce [`Diario::chiarisci`].
    Previsto,
    Fatta,
    Rifiutata,
}

numeri!(stato_in_numero, stato_da_numero, Stato, Previsto = 0, Fatta = 1, Rifiutata = 2);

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

/// Chi dà il diario, solo per il tempo di scriverci: mentre uno strumento lavora il Registro deve potersi aprire.
pub trait Taccuino {
    fn con<T>(&self, fai: impl FnOnce(&mut Diario) -> Result<T, Guasto>) -> Result<T, Guasto>;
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

    /// Mette da parte quello che c'è, senza cancellarlo, e ne comincia uno vuoto. Prima va chiuso.
    pub fn ricomincia(dove: &Path) -> Result<Diario, Guasto> {
        archivio::metti_da_parte(dove)?;
        Ok(Diario { ricominciato: true, ..Diario::apri(dove)? })
    }

    /// Vero se quello di prima non si capiva ed è stato messo da parte.
    pub fn ricominciato(&self) -> bool {
        self.ricominciato
    }

    /// Da chiamare prima di chiedere: se non riesce, non si chiede.
    pub fn annota(&mut self, azione: &Azione, t: &Trovata, quando: i64) -> Result<u64, Guasto> {
        let (peso, stima) = in_colonne(t.peso);
        self.db.execute(
            "INSERT INTO voci (quando, azione, regola, nome, peso, stima, stato) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![quando, azione.to_string(), t.regola, t.nome, peso, stima, stato_in_numero(Stato::Previsto)],
        )?;
        Ok(self.db.last_insert_rowid() as u64)
    }

    pub fn fatta(&mut self, voce: u64, liberati: Option<u64>) -> Result<(), Guasto> {
        self.cambia(voce, Stato::Fatta, None, liberati)
    }

    pub fn rifiutata(&mut self, voce: u64, perche: &Rifiutata) -> Result<(), Guasto> {
        self.cambia(voce, Stato::Rifiutata, Some((perche.chiave(), perche.parole())), None)
    }

    fn cambia(&mut self, voce: u64, stato: Stato, perche: Option<(&str, &str)>, liberati: Option<u64>) -> Result<(), Guasto> {
        let (perche, parole) = perche.unzip();
        let cambiate = self.db.execute("UPDATE voci SET stato = ?, perche = ?, parole = ?, liberati = ? WHERE id = ?", params![stato_in_numero(stato), perche, parole, liberati, voce])?;
        if cambiate == 1 { Ok(()) } else { Err(Guasto::Rovinato) }
    }

    /// Dalla più recente.
    pub fn voci(&self) -> Result<Vec<Fatta>, Guasto> {
        let mut chiedi = self.db.prepare("SELECT id, quando, azione, regola, nome, peso, stima, stato, perche, parole, liberati FROM voci ORDER BY id DESC")?;
        let mut righe = chiedi.query([])?;
        let mut voci = Vec::new();
        while let Some(r) = righe.next()? {
            voci.push(voce(r)?);
        }
        Ok(voci)
    }

    /// Quello che è rimasto a metà. Da chiedere quando non c'è niente in corso.
    pub fn sospese(&self) -> Result<Vec<Fatta>, Guasto> {
        Ok(self.voci()?.into_iter().filter(|v| v.stato == Stato::Previsto).collect())
    }

    /// Dice com'è finita una di quelle, da com'è adesso.
    pub fn chiarisci(&mut self, v: &Fatta, adesso: Adesso, quando: i64) -> Result<(), Guasto> {
        match adesso {
            Adesso::NonCePiu => self.fatta(v.numero, None),
            Adesso::CE(_) | Adesso::InUso if quando.saturating_sub(v.quando) > IN_CORSO => self.cambia(v.numero, Stato::Rifiutata, Some(("interrotta", "")), None),
            _ => Ok(()),
        }
    }
}

fn in_colonne(peso: Peso) -> (Option<u64>, i64) {
    let stima = match peso {
        Peso::Esatto(_) | Peso::NonSiSa => 0,
        Peso::Almeno(_) => 1,
        Peso::AlMassimo(_) => 2,
    };
    (peso.byte(), stima)
}

fn voce(r: &Row) -> Result<Fatta, Guasto> {
    Ok(Fatta {
        numero: r.get(0)?,
        quando: r.get(1)?,
        azione: r.get::<_, String>(2)?.parse().map_err(|_| Guasto::Rovinato)?,
        regola: r.get(3)?,
        nome: r.get(4)?,
        peso: match (r.get(5)?, r.get(6)?) {
            (None, _) => Peso::NonSiSa,
            (Some(p), 0) => Peso::Esatto(p),
            (Some(p), 1) => Peso::Almeno(p),
            (Some(p), 2) => Peso::AlMassimo(p),
            _ => return Err(Guasto::Rovinato),
        },
        stato: stato_da_numero(r.get(7)?)?,
        perche: r.get::<_, Option<String>>(8)?.zip(r.get(9)?),
        liberati: r.get(10)?,
    })
}
