//! Cartelle di prova ripetibili: stesso seme, stessi file. Servono ai test e alle misure.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy)]
pub struct Ricetta {
    pub file: u64,
    pub seme: u64,
}

/// Ciò che una scansione corretta deve trovare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Atteso {
    pub file: u64,
    pub cartelle: u64,
    /// Somma delle dimensioni dichiarate, contando una volta sola gli hard link.
    pub logica: u64,
    /// Hard link: nomi aggiuntivi di file già contati.
    pub nomi_in_piu: u64,
}

const FILE_PER_CARTELLA: u64 = 12;
const NOMI: [&str; 6] = ["foto", "perché no", "データ", "note 🪐", "Rapporto.finale", "x"];

/// Riempie `cartella`, che deve essere vuota: non si mescola mai con file veri.
pub fn genera(cartella: &Path, ricetta: Ricetta) -> io::Result<Atteso> {
    fs::create_dir_all(cartella)?;
    if fs::read_dir(cartella)?.next().is_some() {
        return Err(io::Error::new(io::ErrorKind::DirectoryNotEmpty, "la cartella di prova deve essere vuota"));
    }
    let mut caso = Caso(ricetta.seme);
    let mut atteso = Atteso::default();
    let mut cartelle: Vec<PathBuf> = vec![cartella.to_path_buf()];
    let contenuto = vec![0x5a_u8; 256 * 1024];
    for i in 0..ricetta.file {
        if i % FILE_PER_CARTELLA == 0 {
            // Una madre a caso tra le ultime: l'albero cresce sia in larghezza sia in profondità.
            let indietro = caso.sotto(cartelle.len().min(40) as u64) as usize;
            let madre = &cartelle[cartelle.len() - 1 - indietro];
            let nuova = madre.join(format!("{} {}", NOMI[caso.sotto(6) as usize], cartelle.len()));
            // Oltre questa lunghezza si torna in cima, per restare nei limiti di tutti i sistemi.
            let nuova = if nuova.as_os_str().len() > 700 { cartella.join(format!("cima {}", cartelle.len())) } else { nuova };
            fs::create_dir(&nuova)?;
            atteso.cartelle += 1;
            cartelle.push(nuova);
        }
        let qui = cartelle.last().expect("c'è sempre almeno la radice");
        let percorso = qui.join(format!("{} {i}.bin", NOMI[caso.sotto(6) as usize]));
        let dimensione = match caso.sotto(100) {
            0..=9 => 0,
            10..=94 => caso.sotto(6_000),
            95..=98 => caso.sotto(200_000),
            // File sparso: dichiara molto e, dove il disco lo permette, occupa quasi niente.
            _ => 3_000_000,
        };
        if dimensione == 3_000_000 {
            fs::File::create(&percorso)?.set_len(dimensione)?;
        } else {
            fs::write(&percorso, &contenuto[..dimensione as usize])?;
        }
        atteso.file += 1;
        atteso.logica += dimensione;
        if i % 50 == 49 {
            fs::hard_link(&percorso, cartelle[caso.sotto(cartelle.len() as u64) as usize].join(format!("secondo nome {i}")))?;
            atteso.nomi_in_piu += 1;
        }
    }
    Ok(atteso)
}

/// SplitMix64: poche righe, sempre uguale su ogni sistema.
struct Caso(u64);
impl Caso {
    fn sotto(&mut self, limite: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % limite
    }
}
