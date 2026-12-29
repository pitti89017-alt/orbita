//! Interpreta il blocco di dati che `getattrlistbulk` restituisce per una cartella.
//! Formato: man 2 getattrlist e getattrlistbulk. Ogni attributo è allineato a 4 byte.

use orbita_platform::{IdFile, PrimoErrore, SF_DATALESS, Tipo, Voce};
use std::{ffi::OsString, io};

pub const RESTITUITI: u32 = 0x8000_0000;
pub const ERRORE: u32 = 0x2000_0000;
pub const NOME: u32 = 0x1;
pub const DISCO: u32 = 0x2;
pub const TIPO: u32 = 0x8;
pub const MODIFICA: u32 = 0x400;
pub const BANDIERE: u32 = 0x4_0000;
pub const ID: u32 = 0x200_0000;
pub const CARTELLA_MONTATA: u32 = 0x4;
pub const FILE_NOMI: u32 = 0x1;
pub const FILE_LOGICA: u32 = 0x2;
pub const FILE_OCCUPATA: u32 = 0x4;

pub const COMUNI: u32 = RESTITUITI | ERRORE | NOME | DISCO | TIPO | MODIFICA | BANDIERE | ID;
/// Attributi estesi: si chiedono con `FSOPT_ATTR_CMN_EXTENDED` e prendono il posto di quelli della «fork».
pub const CLONE: u32 = 0x100;
pub const SEGNI: u32 = 0x200;
pub const ESTESI: u32 = CLONE | SEGNI;
/// Quanto tornerebbe libero. Costa di più, quindi si chiede solo per quello che si sta per togliere.
pub const PRIVATA: u32 = 0x8;
pub const DI_CARTELLA: u32 = CARTELLA_MONTATA;
pub const DI_FILE: u32 = FILE_NOMI | FILE_LOGICA | FILE_OCCUPATA;

/// `EF_MAY_SHARE_BLOCKS`, in sys/stat.h.
const PUO_DIVIDERE_LO_SPAZIO: u64 = 1;
const T_FILE: u32 = 1;
const T_CARTELLA: u32 = 2;
const T_COLLEGAMENTO: u32 = 5;
/// `DIR_MNTSTATUS_MNTPOINT`: su questa cartella è montato un altro disco.
const MONTATA: u32 = 1;

/// Legge `quante` voci da `dati`. `None` se il blocco non ha la forma attesa.
pub fn interpreta(mut dati: &[u8], quante: usize, per_ogni: &mut dyn FnMut(Voce), errore: &mut PrimoErrore) -> Option<()> {
    for _ in 0..quante {
        let lunga = Cursore(dati, 0).u32()? as usize;
        match una(dati.get(..lunga)?)? {
            (voce, 0) => per_ogni(voce),
            (_, codice) => errore.segna(io::Error::from_raw_os_error(codice as i32)),
        }
        dati = &dati[lunga..];
    }
    Some(())
}

/// Una voce e il suo codice d'errore, 0 se si è letta bene.
pub fn una(dati: &[u8]) -> Option<(Voce, u32)> {
    let mut c = Cursore(dati, 4);
    let [comuni, _, cartella, file, estesi] = [c.u32()?, c.u32()?, c.u32()?, c.u32()?, c.u32()?];
    // Gli attributi presenti sono sempre in quest'ordine; quelli assenti non occupano spazio.
    let errore = if comuni & ERRORE != 0 { c.u32()? } else { 0 };
    if comuni & NOME == 0 {
        return None;
    }
    let da_qui = c.1;
    let (distanza, lungo) = (c.u32()? as i32, c.u32()? as usize);
    let inizio = da_qui.checked_add_signed(distanza.try_into().ok()?)?;
    let nome = dati.get(inizio..inizio.checked_add(lungo.checked_sub(1)?)?)?;

    let disco = if comuni & DISCO != 0 { c.u32()? } else { 0 };
    let tipo = if comuni & TIPO != 0 { c.u32()? } else { 0 };
    let modificata = if comuni & MODIFICA != 0 { (c.u64()? as i64, c.u64()?).0 } else { 0 };
    let bandiere = if comuni & BANDIERE != 0 { c.u32()? } else { 0 };
    let id = if comuni & ID != 0 { Some(IdFile { volume: disco.into(), file: c.u64()?.into() }) } else { None };
    let montata = cartella & CARTELLA_MONTATA != 0 && c.u32()? & MONTATA != 0;
    let nomi = if file & FILE_NOMI != 0 { c.u32()? } else { 0 };
    let logica = if file & FILE_LOGICA != 0 { c.u64()? } else { 0 };
    let occupata = if file & FILE_OCCUPATA != 0 { c.u64()? } else { 0 };
    let privata = if estesi & PRIVATA != 0 { Some(c.u64()?) } else { None };
    let codice = if estesi & CLONE != 0 { c.u64()? } else { 0 };
    let segni = if estesi & SEGNI != 0 { c.u64()? } else { 0 };
    // Il codice da solo c'è per ogni file: conta solo se il disco dice che lo spazio può essere diviso.
    let clone = (segni & PUO_DIVIDERE_LO_SPAZIO != 0 && codice != 0).then_some(codice);

    let tipo = match tipo {
        T_FILE => Tipo::File,
        T_CARTELLA if montata => Tipo::Montata,
        T_CARTELLA => Tipo::Cartella,
        T_COLLEGAMENTO => Tipo::Collegamento,
        _ => Tipo::Altro,
    };
    Some((Voce { nome: come_nome(nome), tipo, logica, occupata, modificata, id, nomi, solo_cloud: bandiere & SF_DATALESS != 0, sincronizzata: false, clone, privata }, errore))
}

/// Su macOS i nomi sono sequenze di byte: si tengono identici, anche se non fossero testo valido.
#[cfg(unix)]
fn come_nome(b: &[u8]) -> OsString {
    <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b).to_os_string()
}
#[cfg(not(unix))]
fn come_nome(b: &[u8]) -> OsString {
    String::from_utf8_lossy(b).into_owned().into()
}

struct Cursore<'a>(&'a [u8], usize);
impl Cursore<'_> {
    fn prendi<const N: usize>(&mut self) -> Option<[u8; N]> {
        let b = self.0.get(self.1..self.1.checked_add(N)?)?.try_into().ok()?;
        self.1 += N;
        Some(b)
    }
    fn u32(&mut self) -> Option<u32> {
        self.prendi().map(u32::from_ne_bytes)
    }
    fn u64(&mut self) -> Option<u64> {
        self.prendi().map(u64::from_ne_bytes)
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use orbita_platform::{IdFile, Tipo};

    /// Costruisce una voce come farebbe macOS. `montata` solo per le cartelle, `file` solo per i file.
    fn voce(nome: &str, tipo: u32, bandiere: u32, montata: Option<u32>, file: Option<(u32, i64, i64)>) -> Vec<u8> {
        let mut v = vec![0; 4];
        let mut metti = |b: &[u8]| v.extend_from_slice(b);
        let comuni = COMUNI & !ERRORE;
        for g in [comuni, 0, montata.map_or(0, |_| DI_CARTELLA), file.map_or(0, |_| DI_FILE), 0] {
            metti(&g.to_ne_bytes());
        }
        // Il nome sta in fondo; qui c'è solo quanto è lontano da questo punto e quanto è lungo.
        let resto = 8 + 4 + 4 + 16 + 4 + 8 + montata.map_or(0, |_| 4) + file.map_or(0, |_| 20);
        metti(&i32::to_ne_bytes(resto));
        metti(&u32::to_ne_bytes(nome.len() as u32 + 1));
        metti(&i32::to_ne_bytes(16_777_220));
        metti(&tipo.to_ne_bytes());
        metti(&1_700_000_000_i64.to_ne_bytes());
        metti(&5_i64.to_ne_bytes());
        metti(&bandiere.to_ne_bytes());
        metti(&987_654_321_u64.to_ne_bytes());
        if let Some(m) = montata {
            metti(&m.to_ne_bytes());
        }
        if let Some((nomi, logica, occupata)) = file {
            metti(&nomi.to_ne_bytes());
            metti(&logica.to_ne_bytes());
            metti(&occupata.to_ne_bytes());
        }
        metti(nome.as_bytes());
        metti(&[0]);
        while !v.len().is_multiple_of(8) {
            v.push(0);
        }
        let l = v.len() as u32;
        v[..4].copy_from_slice(&l.to_ne_bytes());
        v
    }

    /// Un file con gli attributi estesi: codice di clone e segni particolari, dopo quelli da file.
    fn con_estesi(nome: &str, clone: u64, segni: u64) -> Vec<u8> {
        let mut v = voce(nome, 1, 0, None, Some((1, 10, 4096)));
        // Quinto gruppo di attributi restituiti: gli estesi. Il nome si sposta di 16 byte.
        v[20..24].copy_from_slice(&ESTESI.to_ne_bytes());
        let distanza = i32::from_ne_bytes(v[24..28].try_into().unwrap()) + 16;
        v[24..28].copy_from_slice(&distanza.to_ne_bytes());
        let dove_nome = 24 + distanza as usize - 16;
        v.splice(dove_nome..dove_nome, [clone.to_ne_bytes(), segni.to_ne_bytes()].concat());
        let l = v.len() as u32;
        v[..4].copy_from_slice(&l.to_ne_bytes());
        v
    }

    #[test]
    fn riconosce_le_copie_che_dividono_lo_spazio() {
        const SENZA_ATTRIBUTI_IN_PIU: u64 = 2;
        let mut dati = con_estesi("copia.mov", 77, PUO_DIVIDERE_LO_SPAZIO | SENZA_ATTRIBUTI_IN_PIU);
        dati.extend(con_estesi("unico.mov", 88, SENZA_ATTRIBUTI_IN_PIU));
        dati.extend(voce("vecchio.mov", 1, 0, None, Some((1, 10, 4096))));
        let v = tutte(&dati, 3).unwrap();
        assert_eq!(v.iter().map(|v| (v.nome.to_str().unwrap(), v.clone)).collect::<Vec<_>>(), [("copia.mov", Some(77)), ("unico.mov", None), ("vecchio.mov", None)]);
        assert_eq!(v[0].occupata, 4096);
        for taglio in 0..con_estesi("a", 1, 1).len() - 8 {
            assert!(tutte(&con_estesi("a", 1, 1)[..taglio], 1).is_none(), "taglio {taglio}");
        }
    }

    #[test]
    fn quanto_torna_libero_viene_prima_del_codice_di_copia() {
        let mut dati = con_estesi("copia.mov", 77, PUO_DIVIDERE_LO_SPAZIO);
        dati[20..24].copy_from_slice(&(ESTESI | PRIVATA).to_ne_bytes());
        let distanza = i32::from_ne_bytes(dati[24..28].try_into().unwrap());
        dati[24..28].copy_from_slice(&(distanza + 8).to_ne_bytes());
        // Gli attributi vanno in ordine di numero: questo sta prima degli altri due.
        let qui = 24 + distanza as usize - 16;
        dati.splice(qui..qui, 1234_u64.to_ne_bytes());
        let l = dati.len() as u32;
        dati[..4].copy_from_slice(&l.to_ne_bytes());
        let v = &tutte(&dati, 1).unwrap()[0];
        assert_eq!((v.nome.to_str(), v.privata, v.clone), (Some("copia.mov"), Some(1234), Some(77)));
        assert_eq!(tutte(&con_estesi("a", 1, 1), 1).unwrap()[0].privata, None);
    }

    fn tutte(dati: &[u8], quante: usize) -> Option<Vec<Voce>> {
        con_errori(dati, quante).map(|(voci, _)| voci)
    }
    fn con_errori(dati: &[u8], quante: usize) -> Option<(Vec<Voce>, io::Result<()>)> {
        let (mut r, mut errore) = (Vec::new(), PrimoErrore::default());
        interpreta(dati, quante, &mut |v| r.push(v), &mut errore).map(|()| (r, errore.esito()))
    }

    #[test]
    fn file_cartella_e_collegamento_di_fila() {
        let mut dati = voce("perché 🪐.txt", 1, 0, None, Some((2, 5000, 8192)));
        dati.extend(voce("Library", 2, 0, Some(0), None));
        dati.extend(voce("giro", 5, 0, None, Some((1, 11, 0))));
        let v = tutte(&dati, 3).unwrap();
        assert_eq!(v[0].nome, "perché 🪐.txt");
        assert_eq!((v[0].tipo, v[0].logica, v[0].occupata, v[0].nomi), (Tipo::File, 5000, 8192, 2));
        assert_eq!(v[0].modificata, 1_700_000_000);
        assert_eq!(v[0].id, Some(IdFile { volume: 16_777_220, file: 987_654_321 }));
        assert_eq!((v[1].nome.to_str(), v[1].tipo), (Some("Library"), Tipo::Cartella));
        assert_eq!(v[2].tipo, Tipo::Collegamento);
    }

    #[test]
    fn riconosce_i_file_solo_in_icloud() {
        let dati = voce("foto.heic", 1, orbita_platform::SF_DATALESS, None, Some((1, 3_000_000, 0)));
        let v = &tutte(&dati, 1).unwrap()[0];
        assert!(v.solo_cloud);
        assert_eq!((v.logica, v.occupata), (3_000_000, 0));
    }

    #[test]
    fn un_disco_montato_e_un_collegamento() {
        assert_eq!(tutte(&voce("Esterno", 2, 0, Some(1), None), 1).unwrap()[0].tipo, Tipo::Montata);
    }

    #[test]
    fn una_voce_con_errore_non_ferma_le_altre_e_si_dice() {
        const NON_ESISTE: u32 = 2;
        for (codice, atteso) in [(1, Some(1)), (13, Some(13)), (NON_ESISTE, None)] {
            let mut dati = rotta(codice);
            dati.extend(voce("sano", 1, 0, None, Some((1, 1, 4096))));
            let (v, esito) = con_errori(&dati, 2).unwrap();
            assert_eq!(v.iter().map(|v| v.nome.to_str().unwrap()).collect::<Vec<_>>(), ["sano"]);
            assert_eq!(esito.err().and_then(|e| e.raw_os_error()), atteso, "errore {codice}");
        }
    }

    /// Con un errore macOS restituisce solo codice d'errore e nome.
    fn rotta(codice: u32) -> Vec<u8> {
        let mut dati = 0_u32.to_ne_bytes().to_vec();
        for g in [RESTITUITI | ERRORE | NOME, 0, 0, 0, 0, codice] {
            dati.extend(g.to_ne_bytes());
        }
        dati.extend(8_i32.to_ne_bytes());
        dati.extend(6_u32.to_ne_bytes());
        dati.extend(b"rotto\0\0\0");
        while !dati.len().is_multiple_of(8) {
            dati.push(0);
        }
        let l = dati.len() as u32;
        dati[..4].copy_from_slice(&l.to_ne_bytes());
        dati
    }

    #[test]
    fn dati_rovinati_danno_nessun_risultato_e_nessun_blocco() {
        let buona = voce("a", 1, 0, None, Some((1, 1, 1)));
        for taglio in 0..buona.len() - 8 {
            assert!(tutte(&buona[..taglio], 1).is_none(), "taglio {taglio}");
        }
        assert!(tutte(&[0; 64], 1).is_none(), "lunghezza zero");
        let mut fuori = buona;
        fuori[24..28].copy_from_slice(&i32::MIN.to_ne_bytes());
        assert!(tutte(&fuori, 1).is_none(), "nome prima dell'inizio");
    }
}
