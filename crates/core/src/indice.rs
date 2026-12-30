//! L'ultima analisi e lo storico, in un file SQLite nella cartella dei dati di Orbita. Non esce mai dal computer.

use crate::{
    Albero, Conto, Disco, Genere, IdNodo, Lettura, Nodo, Ruolo, Totali, Volume,
    archivio::{self, Guasto, da_byte, in_byte, numeri},
    conto::Dettagli,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use std::{collections::HashSet, ffi::OsString, io, path::Path};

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

/// Le cartelle delle analisi passate. Si aggiunge senza cambiare `VERSIONE`: la 0.5.1 continua a leggere l'archivio.
const CARTELLE: &str = "
CREATE TABLE IF NOT EXISTS storico_cartelle (
    punto INTEGER NOT NULL REFERENCES storico (id), id INTEGER NOT NULL, su INTEGER, nome BLOB NOT NULL, peso INTEGER NOT NULL,
    chiuse INTEGER NOT NULL, letta INTEGER NOT NULL, PRIMARY KEY (punto, id)
) STRICT, WITHOUT ROWID;
";

/// Sotto questo peso una cartella letta tutta non si ricorda.
pub const CARTELLA_DA_RICORDARE: u64 = 20_000_000;
/// Quante analisi passate tengono le loro cartelle.
const PUNTI: usize = 30;
const GIORNO: i64 = 86_400;

/// Una cartella di un'analisi passata. Chi la contiene viene prima di lei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cartella {
    pub su: Option<u32>,
    pub nome: OsString,
    pub peso: u64,
    /// Cartelle non lette per intero, lei compresa.
    pub chiuse: u32,
    /// Falso se è lei a non essersi lasciata leggere: di quello che contiene non si sa niente.
    pub letta: bool,
}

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
        let (db, ricominciato) = archivio::apri(dove, VERSIONE, TABELLE, false)?;
        // Le cartelle dello storico sono in più: se la tabella non si crea (disco pieno, file rovinato) l'archivio si apre lo stesso.
        let _ = db.execute_batch(CARTELLE);
        Ok(Indice { db, ricominciato })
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
    /// Le cartelle per il confronto si scrivono dopo, a parte: se non ci si riesce l'analisi resta salvata.
    pub fn salva(&mut self, a: &Analisi, gruppi: &[(String, u64)]) -> Result<(), Guasto> {
        let t = self.db.transaction()?;
        let punto;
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
            punto = t.last_insert_rowid();
            let mut metti = t.prepare("INSERT INTO storico_gruppi VALUES (?, ?, ?, ?)")?;
            for (ordine, (nome, peso)) in gruppi.iter().enumerate() {
                metti.execute(params![punto, ordine, nome, peso])?;
            }
        }
        t.commit()?;
        let c = cartelle(&a.albero);
        if let Err(Guasto::Rovinato) = self.ricorda(punto, a.quando, &c) {
            // Le pagine rovinate sono solo di questa tabella: si ricomincia da una vuota.
            let via = format!("ALTER TABLE storico_cartelle RENAME TO storico_cartelle_rotta_{punto}");
            let _ = self.db.execute_batch("DROP TABLE storico_cartelle").or_else(|_| self.db.execute_batch(&via));
            let _ = self.ricorda(punto, a.quando, &c);
        }
        Ok(())
    }

    fn ricorda(&mut self, punto: i64, quando: i64, c: &[Cartella]) -> Result<(), Guasto> {
        self.db.execute_batch(CARTELLE)?;
        let t = self.db.transaction()?;
        metti_cartelle(&t, punto, c)?;
        sfoltisci(&t, punto, quando)?;
        t.commit()?;
        Ok(())
    }

    /// Numero e momento dell'ultima analisi salvata. L'ordine è quello di salvataggio: l'ora del computer può cambiare.
    fn ultimo_punto(&self) -> Result<Option<(i64, i64)>, Guasto> {
        Ok(self.db.query_row("SELECT id, quando FROM storico ORDER BY id DESC LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
    }

    fn ha_cartelle(&self, punto: i64) -> Result<bool, Guasto> {
        Ok(self.db.query_row("SELECT EXISTS (SELECT 1 FROM storico_cartelle WHERE punto = ?)", [punto], |r| r.get(0))?)
    }

    fn cartelle_di(&self, punto: i64) -> Result<Vec<Cartella>, Guasto> {
        let mut chiedi = self.db.prepare("SELECT su, nome, peso, chiuse, letta FROM storico_cartelle WHERE punto = ? ORDER BY id")?;
        let mut righe = chiedi.query([punto])?;
        let mut c: Vec<Cartella> = Vec::new();
        while let Some(r) = righe.next()? {
            let su: Option<u32> = r.get(0)?;
            if su.is_some_and(|s| s as usize >= c.len()) {
                return Err(Guasto::Rovinato);
            }
            c.push(Cartella { su, nome: da_byte(r.get(1)?)?, peso: r.get(2)?, chiuse: r.get(3)?, letta: r.get(4)? });
        }
        Ok(c)
    }

    /// Le cartelle dell'ultima analisi.
    pub fn ultime_cartelle(&self) -> Result<Vec<Cartella>, Guasto> {
        self.ultimo_punto()?.map_or(Ok(Vec::new()), |(punto, _)| self.cartelle_di(punto))
    }

    /// L'analisi da confrontare con l'ultima, con le sue cartelle: la più recente di almeno un giorno prima,
    /// altrimenti la più vecchia che c'è.
    pub fn di_prima(&self) -> Result<Option<(i64, Vec<Cartella>)>, Guasto> {
        let Some((ultimo, quando)) = self.ultimo_punto()? else { return Ok(None) };
        if !self.ha_cartelle(ultimo)? {
            return Ok(None);
        }
        const ALTRI: &str = "SELECT id, quando FROM storico s WHERE id <> ?1 AND EXISTS (SELECT 1 FROM storico_cartelle WHERE punto = s.id)";
        let leggi = |r: &Row| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?));
        let vecchio = self.db.query_row(&format!("{ALTRI} AND quando <= ?2 ORDER BY quando DESC, id DESC LIMIT 1"), params![ultimo, quando.saturating_sub(GIORNO)], leggi).optional()?;
        let scelto = match vecchio {
            Some(v) => Some(v),
            None => self.db.query_row(&format!("{ALTRI} ORDER BY id LIMIT 1"), [ultimo], leggi).optional()?,
        };
        scelto.map(|(punto, quando)| Ok((quando, self.cartelle_di(punto)?))).transpose()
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

/// Le cartelle da ricordare: quelle pesanti, e quelle che non si sono lette per intero anche se sembrano vuote,
/// perché quando si aprono o si chiudono non è cambiato niente sul disco.
fn cartelle(a: &Albero) -> Vec<Cartella> {
    let nodi = a.tutti();
    // Quello che sta solo nel cloud non occupa spazio: non è una cosa che non si è letta.
    let letto = |l: Lettura| matches!(l, Lettura::Completa | Lettura::SoloCloud);
    let mut chiuse = vec![0_u32; nodi.len()];
    for (i, n) in nodi.iter().enumerate().rev() {
        chiuse[i] += u32::from(!letto(n.lettura));
        if let Some(su) = n.su {
            chiuse[su.0 as usize] += chiuse[i];
        }
    }
    // Con quello che divide lo spazio con altri file: così non dipende da quale nome è stato letto per primo.
    let peso = |n: &Nodo| n.totali.occupata + n.totali.condivisa;
    let mut numeri = vec![None; nodi.len()];
    let mut c = Vec::new();
    for (i, n) in nodi.iter().enumerate() {
        if i > 0 && (n.genere != Genere::Cartella || (peso(n) < CARTELLA_DA_RICORDARE && chiuse[i] == 0)) {
            continue;
        }
        numeri[i] = Some(c.len() as u32);
        let su = n.su.and_then(|s| numeri[s.0 as usize]);
        c.push(Cartella { su, nome: n.nome.to_os_string(), peso: peso(n), chiuse: chiuse[i], letta: letto(n.lettura) });
    }
    c
}

fn metti_cartelle(t: &Transaction, punto: i64, c: &[Cartella]) -> Result<(), Guasto> {
    let mut metti = t.prepare("INSERT INTO storico_cartelle VALUES (?, ?, ?, ?, ?, ?, ?)")?;
    for (i, c) in c.iter().enumerate() {
        metti.execute(params![punto, i, c.su, in_byte(&c.nome), c.peso, c.chiuse, c.letta])?;
    }
    Ok(())
}

/// Restano le cartelle dell'analisi appena fatta, della prima di oggi e dell'ultima di ogni altro giorno, fino a [`PUNTI`].
fn sfoltisci(t: &Transaction, nuovo: i64, quando: i64) -> Result<(), Guasto> {
    let mut chiedi = t.prepare("SELECT id, quando FROM storico s WHERE EXISTS (SELECT 1 FROM storico_cartelle WHERE punto = s.id) ORDER BY id DESC")?;
    let punti = chiedi.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?.div_euclid(GIORNO))))?.collect::<Result<Vec<_>, _>>()?;
    let oggi = quando.div_euclid(GIORNO);
    let primo_di_oggi = punti.iter().rev().find(|p| p.1 == oggi).map(|p| p.0);
    let mut giorni = HashSet::new();
    let mut restano = 0;
    for (punto, giorno) in punti {
        let resta = if giorno == oggi { punto == nuovo || Some(punto) == primo_di_oggi } else { giorni.insert(giorno) };
        if resta && restano < PUNTI {
            restano += 1;
        } else {
            t.execute("DELETE FROM storico_cartelle WHERE punto = ?", [punto])?;
        }
    }
    Ok(())
}

fn nodo(r: &Row) -> Result<Nodo, Guasto> {
    let totali = Totali { file: r.get(5)?, cartelle: r.get(6)?, logica: r.get(7)?, occupata: r.get(8)?, condivisa: r.get(9)?, solo_cloud: r.get(10)? };
    let su = r.get::<_, Option<u32>>(0)?.map(IdNodo);
    Ok(Nodo::nuovo(da_byte(r.get(1)?)?.into(), su, genere_da_numero(r.get(2)?)?, lettura_da_numero(r.get(3)?)?, totali, r.get(4)?))
}

numeri!(ruolo_in_numero, ruolo_da_numero, Ruolo, Dati = 0, Sistema = 1, Servizio = 2);
numeri!(genere_in_numero, genere_da_numero, Genere, Cartella = 0, File = 1, AltriFile = 2);
numeri!(lettura_in_numero, lettura_da_numero, Lettura, Completa = 0, InParte = 1, Chiusa = 2, Protetta = 3, SoloCloud = 4);
