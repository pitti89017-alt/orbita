//! L'ultima analisi e lo storico, in un file SQLite nella cartella dei dati di Orbita. Non esce mai dal computer.

use crate::{
    Albero, Conto, Disco, Genere, IdNodo, Lettura, Nodo, Ruolo, Totali, Volume,
    archivio::{self, Guasto, da_byte, in_byte, numeri},
    conto::Dettagli,
};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::{io, path::Path};

const VERSIONE: u32 = 1;

/// La tabella `analisi` ha una riga sola: l'ultima. I nodi sono i suoi.
const TABELLE: &str = "
CREATE TABLE analisi (
    una INTEGER PRIMARY KEY CHECK (una = 1), quando INTEGER NOT NULL, capienza INTEGER NOT NULL, liberi INTEGER NOT NULL,
    cambiato INTEGER NOT NULL, istantanee INTEGER, liberabili INTEGER
) STRICT;
CREATE TABLE volumi (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, punto BLOB NOT NULL, usati INTEGER NOT NULL, ruolo INTEGER NOT NULL) STRICT;
CREATE TABLE nodi (
    id INTEGER PRIMARY KEY, su INTEGER, nome BLOB NOT NULL, genere INTEGER NOT NULL, lettura INTEGER NOT NULL, modificata INTEGER NOT NULL,
    file INTEGER NOT NULL, cartelle INTEGER NOT NULL, logica INTEGER NOT NULL, occupata INTEGER NOT NULL, condivisa INTEGER NOT NULL, solo_cloud INTEGER NOT NULL
) STRICT;
CREATE TABLE storico (id INTEGER PRIMARY KEY, quando INTEGER NOT NULL, capienza INTEGER NOT NULL, liberi INTEGER NOT NULL, scarto INTEGER NOT NULL) STRICT;
CREATE TABLE storico_gruppi (punto INTEGER NOT NULL REFERENCES storico (id), ordine INTEGER NOT NULL, nome TEXT NOT NULL, peso INTEGER NOT NULL, PRIMARY KEY (punto, ordine)) STRICT, WITHOUT ROWID;
";

/// Un'analisi finita, con quello che serve per mostrarla di nuovo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analisi {
    /// Quando è finita, in secondi dal 1970.
    pub quando: i64,
    pub disco: Disco,
    pub conto: Conto,
    pub albero: Albero,
}

/// Un'analisi passata, in breve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Punto {
    pub quando: i64,
    pub capienza: u64,
    pub liberi: u64,
    pub scarto: i64,
    /// Peso dei gruppi principali, con il loro nome interno.
    pub primi: Vec<(String, u64)>,
}

pub struct Indice {
    db: Connection,
    ricominciato: bool,
}

impl Indice {
    /// Apre l'archivio, o lo crea. Se il file non si capisce lo mette da parte e ricomincia da uno vuoto.
    pub fn apri(dove: &Path) -> Result<Indice, Guasto> {
        archivio::apri(dove, VERSIONE, TABELLE, false).map(|(db, ricominciato)| Indice { db, ricominciato })
    }

    /// Vero se all'apertura l'archivio non si capiva ed è stato messo da parte.
    pub fn ricominciato(&self) -> bool {
        self.ricominciato
    }

    /// Rinomina il file senza cancellarlo: dentro potrebbe esserci lo storico. Da usare quando [`Indice::ultima`] dice `Rovinato`.
    pub fn metti_da_parte(dove: &Path) -> io::Result<()> {
        archivio::metti_da_parte(dove)
    }

    /// Sostituisce l'ultima analisi e aggiunge una riga allo storico. O tutto o niente.
    pub fn salva(&mut self, a: &Analisi, gruppi: &[(String, u64)]) -> Result<(), Guasto> {
        let t = self.db.transaction()?;
        t.execute_batch("DELETE FROM analisi; DELETE FROM volumi; DELETE FROM nodi;")?;
        t.execute(
            "INSERT INTO analisi VALUES (1, ?, ?, ?, ?, ?, ?)",
            params![a.quando, a.disco.capienza, a.disco.liberi, a.conto.cambiato, a.conto.dettagli.istantanee, a.conto.dettagli.liberabili],
        )?;
        {
            let mut metti = t.prepare("INSERT INTO volumi (nome, punto, usati, ruolo) VALUES (?, ?, ?, ?)")?;
            for v in a.disco.volumi() {
                metti.execute(params![v.nome, in_byte(v.punto.as_os_str()), v.usati, ruolo_in_numero(v.ruolo)])?;
            }
            let mut metti = t.prepare("INSERT INTO nodi VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?;
            for (i, n) in a.albero.tutti().iter().enumerate() {
                let p = &n.totali;
                metti.execute(params![
                    i,
                    n.su.map(|s| s.0),
                    in_byte(&n.nome),
                    genere_in_numero(n.genere),
                    lettura_in_numero(n.lettura),
                    n.modificata,
                    p.file,
                    p.cartelle,
                    p.logica,
                    p.occupata,
                    p.condivisa,
                    p.solo_cloud
                ])?;
            }
            t.execute(
                "INSERT INTO storico (quando, capienza, liberi, scarto) VALUES (?, ?, ?, ?)",
                params![a.quando, a.disco.capienza, a.disco.liberi, a.conto.scarto],
            )?;
            let punto = t.last_insert_rowid();
            let mut metti = t.prepare("INSERT INTO storico_gruppi VALUES (?, ?, ?, ?)")?;
            for (ordine, (nome, peso)) in gruppi.iter().enumerate() {
                metti.execute(params![punto, ordine, nome, peso])?;
            }
        }
        t.commit()?;
        Ok(())
    }

    /// L'ultima analisi salvata, se c'è.
    pub fn ultima(&self) -> Result<Option<Analisi>, Guasto> {
        let testa = self
            .db
            .query_row("SELECT quando, capienza, liberi, cambiato, istantanee, liberabili FROM analisi", [], |r| {
                let dettagli = Dettagli { istantanee: r.get(4)?, liberabili: r.get(5)? };
                Ok((r.get::<_, i64>(0)?, r.get::<_, u64>(1)?, r.get::<_, u64>(2)?, r.get::<_, i64>(3)?, dettagli))
            })
            .optional()?;
        let Some((quando, capienza, liberi, cambiato, dettagli)) = testa else { return Ok(None) };

        let mut chiedi = self.db.prepare("SELECT nome, punto, usati, ruolo FROM volumi ORDER BY id")?;
        let volumi = chiedi.query_map([], |r| Ok((r.get(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?, r.get::<_, u8>(3)?)))?;
        let mut volumi = volumi
            .map(|v| {
                let (nome, punto, usati, ruolo) = v?;
                Ok(Volume { nome, punto: da_byte(punto)?.into(), usati, ruolo: ruolo_da_numero(ruolo)? })
            })
            .collect::<Result<Vec<_>, Guasto>>()?
            .into_iter();
        let dati = volumi.next().filter(|v| v.ruolo == Ruolo::Dati).ok_or(Guasto::Rovinato)?;
        let disco = Disco::nuovo(capienza, liberi, dati, volumi.collect());

        let mut chiedi = self.db.prepare("SELECT su, nome, genere, lettura, modificata, file, cartelle, logica, occupata, condivisa, solo_cloud, id FROM nodi ORDER BY id")?;
        let mut righe = chiedi.query([])?;
        let mut nodi = Vec::new();
        while let Some(r) = righe.next()? {
            if r.get::<_, usize>(11)? != nodi.len() {
                return Err(Guasto::Rovinato);
            }
            nodi.push(nodo(r)?);
        }
        let albero = Albero::da_nodi(nodi).ok_or(Guasto::Rovinato)?;
        let letti = albero.nodo(albero.radice()).map_or(Totali::default(), |n| n.totali);
        Ok(Some(Analisi { quando, conto: Conto::fai(&disco, &letti, cambiato, dettagli), disco, albero }))
    }

    /// Tutte le analisi fatte, dalla più vecchia.
    pub fn storico(&self) -> Result<Vec<Punto>, Guasto> {
        let mut gruppi = self.db.prepare("SELECT nome, peso FROM storico_gruppi WHERE punto = ? ORDER BY ordine")?;
        let mut chiedi = self.db.prepare("SELECT id, quando, capienza, liberi, scarto FROM storico ORDER BY id")?;
        let punti = chiedi.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, Punto { quando: r.get(1)?, capienza: r.get(2)?, liberi: r.get(3)?, scarto: r.get(4)?, primi: Vec::new() }))
        })?;
        punti
            .map(|p| {
                let (id, mut p) = p?;
                p.primi = gruppi.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
                Ok(p)
            })
            .collect()
    }
}

fn nodo(r: &Row) -> Result<Nodo, Guasto> {
    let totali = Totali { file: r.get(5)?, cartelle: r.get(6)?, logica: r.get(7)?, occupata: r.get(8)?, condivisa: r.get(9)?, solo_cloud: r.get(10)? };
    let su = r.get::<_, Option<u32>>(0)?.map(IdNodo);
    Ok(Nodo::nuovo(da_byte(r.get(1)?)?.into(), su, genere_da_numero(r.get(2)?)?, lettura_da_numero(r.get(3)?)?, totali, r.get(4)?))
}

numeri!(ruolo_in_numero, ruolo_da_numero, Ruolo, Dati = 0, Sistema = 1, Servizio = 2);
numeri!(genere_in_numero, genere_da_numero, Genere, Cartella = 0, File = 1, AltriFile = 2);
numeri!(lettura_in_numero, lettura_da_numero, Lettura, Completa = 0, InParte = 1, Chiusa = 2, Protetta = 3, SoloCloud = 4);
