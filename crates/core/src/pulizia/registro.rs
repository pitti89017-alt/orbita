//! Il registro: cosa ha spostato Orbita, quando, e dove si trova adesso. Sta in un file suo, leggibile solo dall'utente.
//!
//! Prima si scrive cosa si sta per fare, poi si fa: se l'app si interrompe a metà, alla riapertura si capisce dov'è ogni cosa.

use super::chi_c_e;
use crate::archivio::{self, Guasto, da_byte, in_byte, numeri};
use orbita_platform::{Cestino, IdFile};
use rusqlite::{Connection, OptionalExtension, Params, Row, params};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const VERSIONE: u32 = 1;
/// Quanto si aspetta un registro occupato, prima di rinunciare.
const PAZIENZA: Duration = Duration::from_secs(2);

/// `perche` e `app` ci sono solo per quello che è rimasto dov'era.
const TABELLE: &str = "
CREATE TABLE operazioni (id INTEGER PRIMARY KEY AUTOINCREMENT, quando INTEGER NOT NULL) STRICT;
CREATE TABLE voci (
    id INTEGER PRIMARY KEY AUTOINCREMENT, operazione INTEGER NOT NULL REFERENCES operazioni (id), via BLOB NOT NULL, regola TEXT,
    volume BLOB NOT NULL, file BLOB NOT NULL, cartella INTEGER NOT NULL, peso INTEGER NOT NULL, libera INTEGER NOT NULL,
    stato INTEGER NOT NULL, dove BLOB, perche TEXT, app TEXT, quando INTEGER NOT NULL
) STRICT;
CREATE INDEX di_operazione ON voci (operazione);
";

/// Le voci all'avvio spente e riaccese. Si aggiunge senza cambiare `VERSIONE`: la 0.7.0 continua a leggere il registro.
const AVVIO: &str = "
CREATE TABLE IF NOT EXISTS avvio (id INTEGER PRIMARY KEY AUTOINCREMENT, quando INTEGER NOT NULL, etichetta TEXT NOT NULL, nome TEXT NOT NULL, accesa INTEGER NOT NULL) STRICT;
";

/// Una voce all'avvio spenta o riaccesa da Orbita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CambioAvvio {
    pub numero: u64,
    pub quando: i64,
    pub etichetta: String,
    /// Come si chiamava nell'elenco.
    pub nome: String,
    /// Vero se è stata riaccesa.
    pub accesa: bool,
}

/// Dov'è una cosa, per quello che ne sa Orbita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stato {
    /// Orbita sta per spostarla. Se resta così, si è interrotta: lo chiarisce [`Registro::riconcilia`].
    Previsto,
    NelCestino,
    /// È rimasta dov'era.
    Saltato,
    Rimesso,
    /// Orbita la sta eliminando dal Cestino. Se resta così ne manca già una parte: si può solo finire.
    Elimino,
    Eliminato,
    /// Non si vede più nel Cestino e non l'ha tolta Orbita: di solito il Cestino è stato svuotato.
    Svuotato,
    /// Si è interrotta mentre la spostava, e non si trova più.
    NonSo,
}

numeri!(stato_in_numero, stato_da_numero, Stato, Previsto = 0, NelCestino = 1, Saltato = 2, Rimesso = 3, Elimino = 4, Eliminato = 5, Svuotato = 6, NonSo = 7);

/// Quello che si scrive prima di toccare una cosa.
#[derive(Debug, Clone, Copy)]
pub struct Nuova<'a> {
    pub via: &'a Path,
    /// L'`id` della regola che l'ha riconosciuta. `None` se l'ha scelta l'utente.
    pub regola: Option<&'a str>,
    pub id: IdFile,
    pub cartella: bool,
    pub peso: u64,
    pub libera: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoceRegistro {
    pub numero: u64,
    /// Dove stava.
    pub via: PathBuf,
    pub regola: Option<String>,
    pub id: IdFile,
    pub cartella: bool,
    pub peso: u64,
    pub libera: u64,
    pub stato: Stato,
    /// Il posto nel Cestino in cui Orbita l'ha vista l'ultima volta. `None` se è tornata a posto, o se l'ha eliminata Orbita.
    pub dove: Option<PathBuf>,
    /// Perché è rimasta dov'era, e l'app da chiudere se è per quello.
    pub perche: Option<(String, Option<String>)>,
    /// L'ultimo cambiamento, in secondi dal 1970.
    pub quando: i64,
}

/// Le cose spostate insieme, con una conferma sola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operazione {
    pub numero: u64,
    pub quando: i64,
    pub voci: Vec<VoceRegistro>,
}

pub struct Registro {
    db: Connection,
    ricominciato: bool,
}

impl Registro {
    /// Lo apre, o lo crea. Se il file non si capisce lo mette da parte e ricomincia da uno vuoto.
    pub fn apri(dove: &Path) -> Result<Registro, Guasto> {
        let (db, ricominciato) = archivio::apri(dove, VERSIONE, TABELLE, true)?;
        db.busy_timeout(PAZIENZA)?;
        // Quando SQLite dice «scritto» dev'essere sul disco, anche se un attimo dopo manca la corrente. Il secondo conta solo su Mac.
        db.pragma_update(None, "synchronous", "EXTRA")?;
        db.pragma_update(None, "fullfsync", true)?;
        // Se la tabella non si crea (il disco è pieno), il Cestino funziona lo stesso: si riprova quando serve.
        let _ = db.execute_batch(AVVIO);
        Ok(Registro { db, ricominciato })
    }

    /// Mette da parte quello che c'è, senza cancellarlo, e ne comincia uno vuoto. Prima va chiuso.
    pub fn ricomincia(dove: &Path) -> Result<Registro, Guasto> {
        archivio::metti_da_parte(dove)?;
        Ok(Registro { ricominciato: true, ..Registro::apri(dove)? })
    }

    /// Vero se quello di prima non si capiva ed è stato messo da parte.
    pub fn ricominciato(&self) -> bool {
        self.ricominciato
    }

    /// Da chiamare prima di spegnere o riaccendere: se non riesce, non si tocca.
    pub fn annota_avvio(&mut self, etichetta: &str, nome: &str, accesa: bool, quando: i64) -> Result<u64, Guasto> {
        self.db.execute_batch(AVVIO)?;
        self.db.execute("INSERT INTO avvio (quando, etichetta, nome, accesa) VALUES (?, ?, ?, ?)", params![quando, etichetta, nome, accesa])?;
        Ok(self.db.last_insert_rowid() as u64)
    }

    /// Il sistema non l'ha fatto: non resta scritto.
    pub fn dimentica_avvio(&mut self, numero: u64) -> Result<(), Guasto> {
        self.db.execute("DELETE FROM avvio WHERE id = ?", [numero])?;
        Ok(())
    }

    /// Dal più recente.
    pub fn cambi_avvio(&self) -> Result<Vec<CambioAvvio>, Guasto> {
        // Senza la tabella non è mai stato scritto niente, e il resto del Registro si deve vedere.
        if self.db.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'avvio'", [], |r| r.get::<_, i64>(0))? == 0 {
            return Ok(Vec::new());
        }
        let mut chiedi = self.db.prepare("SELECT id, quando, etichetta, nome, accesa FROM avvio ORDER BY id DESC")?;
        let righe = chiedi.query_map([], |r| Ok(CambioAvvio { numero: r.get(0)?, quando: r.get(1)?, etichetta: r.get(2)?, nome: r.get(3)?, accesa: r.get(4)? }))?;
        Ok(righe.collect::<Result<_, _>>()?)
    }

    pub fn comincia(&mut self, quando: i64) -> Result<u64, Guasto> {
        self.db.execute("INSERT INTO operazioni (quando) VALUES (?)", [quando])?;
        Ok(self.db.last_insert_rowid() as u64)
    }

    /// Da chiamare prima di toccare la cosa: se non riesce, non si tocca.
    pub fn annota(&mut self, operazione: u64, n: &Nuova, quando: i64) -> Result<u64, Guasto> {
        self.db.execute(
            "INSERT INTO voci (operazione, via, regola, volume, file, cartella, peso, libera, stato, quando) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                operazione,
                in_byte(n.via.as_os_str()),
                n.regola,
                n.id.volume.to_le_bytes(),
                n.id.file.to_le_bytes(),
                n.cartella,
                n.peso,
                n.libera,
                stato_in_numero(Stato::Previsto),
                quando
            ],
        )?;
        Ok(self.db.last_insert_rowid() as u64)
    }

    /// È nel Cestino, e pesava così un attimo prima di andarci.
    pub fn spostata(&mut self, voce: u64, dove: &Path, peso: u64, libera: u64, quando: i64) -> Result<(), Guasto> {
        let cambiate = self.db.execute(
            "UPDATE voci SET stato = ?, dove = ?, peso = ?, libera = ?, quando = ? WHERE id = ?",
            params![stato_in_numero(Stato::NelCestino), in_byte(dove.as_os_str()), peso, libera, quando, voce],
        )?;
        if cambiate == 1 { Ok(()) } else { Err(Guasto::Rovinato) }
    }

    /// `dove` è il posto nel Cestino, se è lì.
    pub fn segna(&mut self, voce: u64, stato: Stato, dove: Option<&Path>, quando: i64) -> Result<(), Guasto> {
        self.cambia(voce, stato, dove, None, None, quando)
    }

    /// È rimasta dov'era, e perché.
    pub fn salta(&mut self, voce: u64, perche: &str, app: Option<&str>, quando: i64) -> Result<(), Guasto> {
        self.cambia(voce, Stato::Saltato, None, Some(perche), app, quando)
    }

    fn cambia(&mut self, voce: u64, stato: Stato, dove: Option<&Path>, perche: Option<&str>, app: Option<&str>, quando: i64) -> Result<(), Guasto> {
        let dove = dove.map(|d| in_byte(d.as_os_str()));
        let cambiate = self.db.execute("UPDATE voci SET stato = ?, dove = ?, perche = ?, app = ?, quando = ? WHERE id = ?", params![stato_in_numero(stato), dove, perche, app, quando, voce])?;
        if cambiate == 1 { Ok(()) } else { Err(Guasto::Rovinato) }
    }

    /// Dalla più recente. Quelle interrotte prima di scrivere anche solo una voce non ci sono.
    pub fn operazioni(&self) -> Result<Vec<Operazione>, Guasto> {
        let mut chiedi = self.db.prepare("SELECT id, quando FROM operazioni AS o WHERE EXISTS (SELECT 1 FROM voci WHERE operazione = o.id) ORDER BY id DESC")?;
        let numeri = chiedi.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()?;
        numeri.into_iter().map(|(numero, quando)| Ok(Operazione { numero, quando, voci: self.voci("operazione = ?", [numero])? })).collect()
    }

    pub fn operazione(&self, numero: u64) -> Result<Option<Operazione>, Guasto> {
        let quando = self.db.query_row("SELECT quando FROM operazioni WHERE id = ?", [numero], |r| r.get(0)).optional()?;
        quando.map(|quando| Ok(Operazione { numero, quando, voci: self.voci("operazione = ?", [numero])? })).transpose()
    }

    fn voci(&self, quali: &str, valori: impl Params) -> Result<Vec<VoceRegistro>, Guasto> {
        let mut chiedi = self.db.prepare(&format!("SELECT id, via, regola, volume, file, cartella, peso, libera, stato, dove, perche, app, quando FROM voci WHERE {quali} ORDER BY id"))?;
        let mut righe = chiedi.query(valori)?;
        let mut voci = Vec::new();
        while let Some(r) = righe.next()? {
            voci.push(voce(r)?);
        }
        Ok(voci)
    }

    /// Guarda dov'è davvero quello che secondo il registro è in giro: dopo un'interruzione, o se qualcuno ha usato il Cestino da fuori.
    pub fn riconcilia(&mut self, cestino: &dyn Cestino, quando: i64) -> Result<(), Guasto> {
        // Un Cestino che non si lascia guardare sembra vuoto: non si sa niente di nuovo.
        if cestino.pronto().is_err() {
            return Ok(());
        }
        // Anche quello che sembrava sparito: chi non si vede oggi può tornare a vedersi. Se l'ha eliminato Orbita, `dove` è vuoto.
        let in_giro = self.voci(
            "stato IN (?, ?, ?, ?, ?) OR stato = ? AND dove IS NOT NULL",
            [Stato::Previsto, Stato::NelCestino, Stato::Elimino, Stato::Svuotato, Stato::NonSo, Stato::Eliminato].map(stato_in_numero),
        )?;
        for v in in_giro {
            let sparita = matches!(v.stato, Stato::Svuotato | Stato::NonSo | Stato::Eliminato);
            // Se una cartella non si lascia guardare non si sa niente di nuovo: resta scritto quello che c'era.
            let Ok(a_posto) = chi_c_e(&v.via).map(|c| c.is_some_and(|c| c.e_ancora(v.id))) else { continue };
            let trovata = match v.dove.as_deref().map(|d| cestino.chi(d)) {
                Some(Ok(Some(id))) if id.e_ancora(v.id) => v.dove.clone(),
                Some(Err(_)) => continue,
                _ if a_posto => None,
                // Si è già cercata dappertutto quando è sparita: farlo ogni volta, con un registro lungo, sarebbe lento.
                Some(_) if sparita => None,
                _ => cestino.cerca(v.id, &v.via),
            };
            let (stato, dove) = match (v.stato, trovata) {
                (Stato::Elimino | Stato::Eliminato, Some(dove)) => (Stato::Elimino, Some(dove)),
                (_, Some(dove)) => (Stato::NelCestino, Some(dove)),
                (Stato::Previsto, None) if a_posto => {
                    self.salta(v.numero, "interrotto", None, quando)?;
                    continue;
                }
                (_, None) if a_posto => (Stato::Rimesso, None),
                (stato, None) => {
                    let stato = match stato {
                        Stato::Previsto => Stato::NonSo,
                        Stato::Elimino => Stato::Eliminato,
                        Stato::NelCestino => Stato::Svuotato,
                        stato => stato,
                    };
                    (stato, v.dove.clone())
                }
            };
            if (stato, &dove) != (v.stato, &v.dove) {
                self.segna(v.numero, stato, dove.as_deref(), quando)?;
            }
        }
        Ok(())
    }
}

fn voce(r: &Row) -> Result<VoceRegistro, Guasto> {
    let via = |b: Vec<u8>| da_byte(b).map(PathBuf::from);
    Ok(VoceRegistro {
        numero: r.get(0)?,
        via: via(r.get(1)?)?,
        regola: r.get(2)?,
        id: IdFile { volume: u64::from_le_bytes(r.get(3)?), file: u128::from_le_bytes(r.get(4)?) },
        cartella: r.get(5)?,
        peso: r.get(6)?,
        libera: r.get(7)?,
        stato: stato_da_numero(r.get(8)?)?,
        dove: r.get::<_, Option<Vec<u8>>>(9)?.map(via).transpose()?,
        perche: r.get::<_, Option<String>>(10)?.map(|p| Ok::<_, Guasto>((p, r.get(11)?))).transpose()?,
        quando: r.get(12)?,
    })
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Come un disco pieno: SQLite non può più allungare il file.
    #[test]
    fn se_il_disco_e_pieno_lo_dice_e_non_perde_quello_che_c_era() {
        let d = tempfile::tempdir().unwrap();
        let mut r = Registro::apri(&d.path().join("registro.db")).unwrap();
        let via = PathBuf::from("/una/cartella con un nome lungo abbastanza da riempire presto una pagina");
        let nuova = Nuova { via: &via, regola: None, id: IdFile { volume: u64::MAX, file: u128::MAX }, cartella: true, peso: 1, libera: 1 };
        let op = r.comincia(1).unwrap();
        let prima = r.annota(op, &nuova, 1).unwrap();
        r.segna(prima, Stato::NelCestino, Some(&via), 1).unwrap();
        let pagine: u32 = r.db.pragma_query_value(None, "page_count", |r| r.get(0)).unwrap();
        r.db.pragma_update_and_check(None, "max_page_count", pagine, |_| Ok(())).unwrap();
        let mut scritte = 1;
        let errore = loop {
            match r.annota(op, &nuova, 1) {
                Ok(_) => scritte += 1,
                Err(e) => break e,
            }
            assert!(scritte < 1000);
        };
        assert!(matches!(errore, Guasto::Disco(_)), "{errore:?}");
        let voci = r.operazioni().unwrap().remove(0).voci;
        assert_eq!((voci.len(), voci[0].stato, voci[0].id), (scritte, Stato::NelCestino, nuova.id));
    }

    #[test]
    fn i_cambi_all_avvio_si_ricordano_dal_piu_recente() {
        let d = tempfile::tempdir().unwrap();
        let mut r = Registro::apri(&d.path().join("registro.db")).unwrap();
        assert_eq!(r.cambi_avvio().unwrap(), []);
        let uno = r.annota_avvio("com.ditta.uno", "Uno", false, 10).unwrap();
        let due = r.annota_avvio("com.ditta.uno", "Uno", true, 20).unwrap();
        let tre = r.annota_avvio("com.ditta.tre", "Tre", false, 30).unwrap();
        r.dimentica_avvio(tre).unwrap();
        let visti: Vec<_> = r.cambi_avvio().unwrap().into_iter().map(|c| (c.numero, c.quando, c.etichetta, c.nome, c.accesa)).collect();
        assert_eq!(visti, [(due, 20, "com.ditta.uno".to_string(), "Uno".to_string(), true), (uno, 10, "com.ditta.uno".to_string(), "Uno".to_string(), false)]);
        // Le operazioni del Cestino restano una cosa a parte.
        assert_eq!(r.operazioni().unwrap(), []);
    }

    /// La 0.7.0 non ha questa tabella: il suo registro deve restare, con quello che c'era.
    #[test]
    fn senza_la_tabella_dell_avvio_il_registro_si_legge_e_la_ricrea_quando_serve() {
        let d = tempfile::tempdir().unwrap();
        let mut r = Registro::apri(&d.path().join("registro.db")).unwrap();
        // Come quando il disco era pieno al primo avvio e la tabella non si è creata.
        r.db.execute_batch("DROP TABLE avvio").unwrap();
        assert_eq!(r.cambi_avvio().unwrap(), []);
        r.annota_avvio("com.ditta.x", "X", false, 1).unwrap();
        assert_eq!(r.cambi_avvio().unwrap().len(), 1);
    }

    #[test]
    fn il_registro_di_prima_si_apre_lo_stesso() {
        let d = tempfile::tempdir().unwrap();
        let dove = d.path().join("registro.db");
        let via = PathBuf::from("/una/cosa");
        {
            let (db, _) = archivio::apri(&dove, VERSIONE, TABELLE, true).unwrap();
            let mut vecchio = Registro { db, ricominciato: false };
            let op = vecchio.comincia(1).unwrap();
            vecchio.annota(op, &Nuova { via: &via, regola: None, id: IdFile { volume: 1, file: 2 }, cartella: false, peso: 3, libera: 3 }, 1).unwrap();
        }
        let mut r = Registro::apri(&dove).unwrap();
        assert!(!r.ricominciato());
        assert_eq!(r.operazioni().unwrap().remove(0).voci[0].via, via);
        r.annota_avvio("com.ditta.x", "X", false, 2).unwrap();
        // La versione resta quella: chi torna indietro lo legge ancora.
        let versione: u32 = r.db.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
        assert_eq!(versione, VERSIONE);
    }
}
