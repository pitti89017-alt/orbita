//! Interpreta il blocco di dati `FILE_ID_EXTD_DIR_INFO` che Windows restituisce per una cartella.

use orbita_platform::{IdFile, Tipo, Voce, cloud_windows};
use std::ffi::OsString;

// Posizione dei campi in FILE_ID_EXTD_DIR_INFO.
const PROSSIMA: usize = 0;
const ULTIMA_SCRITTURA: usize = 24;
const LOGICA: usize = 40;
const OCCUPATA: usize = 48;
const ATTRIBUTI: usize = 56;
const LUNGO_NOME: usize = 60;
const ETICHETTA: usize = 68;
const ID: usize = 72;
const NOME: usize = 88;

pub const A_CARTELLA: u32 = 0x10;
pub const A_REPARSE: u32 = 0x400;
/// Bit che Windows mette nelle etichette che rimandano a un altro percorso: junction e collegamenti simbolici.
/// OneDrive e i file compressi usano etichette senza questo bit, e restano file e cartelle normali.
pub const RIMANDA_ALTROVE: u32 = 0x2000_0000;
/// Le cartelle sincronizzate e quello che contengono: da `IO_REPARSE_TAG_CLOUD` a `IO_REPARSE_TAG_CLOUD_F`, dove cambia una sola cifra.
pub const fn della_nuvola(etichetta: u32) -> bool {
    etichetta & !0xF000 == 0x9000_001A
}
/// Secondi tra il 1601, da cui conta Windows, e il 1970.
const DAL_1601: i64 = 11_644_473_600;

/// Legge le voci da `dati`. `None` se il blocco non ha la forma attesa.
pub fn interpreta(mut dati: &[u8], per_ogni: &mut dyn FnMut(Voce)) -> Option<()> {
    loop {
        let attributi = u32_a(dati, ATTRIBUTI)?;
        let nome = dati.get(NOME..NOME + u32_a(dati, LUNGO_NOME)? as usize)?;
        let nome: Vec<u16> = nome.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        const PUNTO: u16 = b'.' as u16;
        if nome != [PUNTO] && nome != [PUNTO, PUNTO] {
            let etichetta = if attributi & A_REPARSE != 0 { u32_a(dati, ETICHETTA)? } else { 0 };
            let tipo = match () {
                () if etichetta & RIMANDA_ALTROVE != 0 => Tipo::Collegamento,
                () if attributi & A_CARTELLA != 0 => Tipo::Cartella,
                () => Tipo::File,
            };
            per_ogni(Voce {
                nome: come_nome(&nome),
                tipo,
                logica: i64_a(dati, LOGICA)?.max(0) as u64,
                occupata: i64_a(dati, OCCUPATA)?.max(0) as u64,
                modificata: i64_a(dati, ULTIMA_SCRITTURA)? / 10_000_000 - DAL_1601,
                id: Some(IdFile { volume: 0, file: u128::from_le_bytes(pezzo(dati, ID)?) }),
                nomi: 0,
                solo_cloud: cloud_windows(attributi),
                sincronizzata: della_nuvola(etichetta),
                clone: None,
                privata: None,
            });
        }
        match u32_a(dati, PROSSIMA)? as usize {
            0 => return Some(()),
            passo => dati = dati.get(passo..)?,
        }
    }
}

fn pezzo<const N: usize>(dati: &[u8], da: usize) -> Option<[u8; N]> {
    dati.get(da..da + N)?.try_into().ok()
}
fn u32_a(dati: &[u8], da: usize) -> Option<u32> {
    pezzo(dati, da).map(u32::from_le_bytes)
}
fn i64_a(dati: &[u8], da: usize) -> Option<i64> {
    pezzo(dati, da).map(i64::from_le_bytes)
}

/// Windows ammette nomi che non sono testo valido: si tengono identici.
#[cfg(windows)]
fn come_nome(n: &[u16]) -> OsString {
    std::os::windows::ffi::OsStringExt::from_wide(n)
}
#[cfg(not(windows))]
fn come_nome(n: &[u16]) -> OsString {
    String::from_utf16_lossy(n).into()
}

#[cfg(test)]
mod prove {
    use super::*;
    use orbita_platform::Tipo;

    fn voce(nome: &str, attributi: u32, etichetta: u32, logica: i64, occupata: i64) -> Vec<u8> {
        let nome: Vec<u16> = nome.encode_utf16().collect();
        let mut v = vec![0; 8];
        // 1 gennaio 2020 in unità da 100 nanosecondi dal 1601.
        for d in [0_i64, 0, 132_223_104_000_000_000, 0, logica, occupata] {
            v.extend(d.to_le_bytes());
        }
        for n in [attributi, nome.len() as u32 * 2, 0, etichetta] {
            v.extend(n.to_le_bytes());
        }
        v.extend(42_u128.to_le_bytes());
        nome.iter().for_each(|n| v.extend(n.to_le_bytes()));
        v
    }

    /// Mette le voci in fila come Windows: ognuna dice quanto dista la prossima, l'ultima dice zero.
    fn in_fila(voci: &[Vec<u8>]) -> Vec<u8> {
        let mut tutto = Vec::new();
        for (i, v) in voci.iter().enumerate() {
            let mut v = v.clone();
            if i + 1 < voci.len() {
                v.resize(v.len().next_multiple_of(8), 0);
                let l = v.len() as u32;
                v[..4].copy_from_slice(&l.to_le_bytes());
            }
            tutto.extend(v);
        }
        tutto
    }

    fn tutte(dati: &[u8]) -> Option<Vec<Voce>> {
        let mut r = Vec::new();
        interpreta(dati, &mut |v| r.push(v)).map(|()| r)
    }

    #[test]
    fn legge_file_e_cartelle_e_salta_punto_e_due_punti() {
        let v = tutte(&in_fila(&[voce(".", 0x10, 0, 0, 0), voce("..", 0x10, 0, 0, 0), voce("perché 🪐.txt", 0x20, 0, 5000, 8192), voce("Users", 0x10, 0, 0, 0)])).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].nome.to_str(), v[0].tipo, v[0].logica, v[0].occupata), (Some("perché 🪐.txt"), Tipo::File, 5000, 8192));
        assert_eq!((v[0].modificata, v[0].nomi, v[0].id.unwrap().file), (1_577_836_800, 0, 42));
        assert_eq!(v[1].tipo, Tipo::Cartella);
    }

    #[test]
    fn junction_e_collegamenti_non_sono_cartelle_ma_onedrive_si() {
        let v = tutte(&in_fila(&[
            voce("junction", 0x410, 0xA000_0003, 0, 0),
            voce("simbolico", 0x420, 0xA000_000C, 0, 0),
            voce("OneDrive", 0x410, 0x9000_601A, 0, 0),
        ]))
        .unwrap();
        assert_eq!(v.iter().map(|v| v.tipo).collect::<Vec<_>>(), [Tipo::Collegamento, Tipo::Collegamento, Tipo::Cartella]);
    }

    #[test]
    fn le_etichette_della_nuvola_sono_sedici() {
        // La seconda è quella che Windows ha messo davvero su una cartella sincronizzata di prova.
        for si in [0x9000_001A, 0x9000_301A, 0x9000_601A, 0x9000_F01A] {
            assert!(della_nuvola(si), "{si:x}");
        }
        // Nessuna etichetta, junction, collegamento, file compresso, doppioni di Windows Server, app dello Store.
        for no in [0, 0xA000_0003, 0xA000_000C, 0x8000_0017, 0x8000_0013, 0x8000_001B] {
            assert!(!della_nuvola(no), "{no:x}");
        }
    }

    #[test]
    fn riconosce_i_file_solo_in_onedrive() {
        let v = tutte(&voce("foto.jpg", 0x0040_0420, 0x9000_601A, 3_000_000, 0)).unwrap();
        assert!(v[0].solo_cloud && v[0].sincronizzata);
        assert_eq!((v[0].tipo, v[0].logica, v[0].occupata), (Tipo::File, 3_000_000, 0));
    }

    #[test]
    fn riconosce_una_cartella_sincronizzata_anche_se_e_tutta_qui() {
        let v = tutte(&in_fila(&[voce("Lavoro", 0x0410, 0x9000_301A, 0, 0), voce("Altro", 0x10, 0x9000_301A, 0, 0), voce("Giro", 0x0410, 0xA000_0003, 0, 0)])).unwrap();
        // Senza il segno di Windows, il numero dell'etichetta non vuol dire niente.
        assert_eq!(v.iter().map(|v| (v.sincronizzata, v.solo_cloud, v.tipo)).collect::<Vec<_>>(), [(true, false, Tipo::Cartella), (false, false, Tipo::Cartella), (false, false, Tipo::Collegamento)]);
    }

    #[test]
    fn dati_rovinati_danno_nessun_risultato_e_nessun_blocco() {
        let buona = voce("abc", 0x20, 0, 1, 1);
        for taglio in 0..buona.len() {
            assert!(tutte(&buona[..taglio]).is_none(), "taglio {taglio}");
        }
        let mut oltre = buona;
        oltre[..4].copy_from_slice(&9999_u32.to_le_bytes());
        assert!(tutte(&oltre).is_none(), "la prossima voce è fuori dal blocco");
    }
}
