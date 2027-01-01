//! La pagina «Doppioni»: i gruppi di file identici, e cosa si toglierebbe. La finestra manda solo numeri.

use crate::apri;
use orbita_core::{
    Controllo, Vista,
    doppioni::{Avanzamento, Gruppo, Niente, anteprima, candidati, confronta, ancora_copie},
    pulizia::{Adesso, Piano, Posti, Protetti},
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Risultati di prima, o un numero che la finestra non ha avuto.
const VECCHIO: &str = "I doppioni mostrati sono di prima: cercali di nuovo.";

#[derive(Debug, Clone, Serialize)]
pub struct ElencoDoppioni {
    /// Il numero da rimandare con l'anteprima.
    pub elenco: u64,
    /// La ricerca è stata fermata: ci sono solo i gruppi controllati fino in fondo.
    pub annullata: bool,
    pub gruppi: Vec<GruppoVisto>,
}

/// Quanto si è letto finora, in byte: numeri veri, non una stima.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Letti {
    pub letti: u64,
    pub da_leggere: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GruppoVisto {
    pub peso: u64,
    pub copie: Vec<CopiaVista>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopiaVista {
    /// La posizione nella fila di tutte le copie, un gruppo dopo l'altro.
    pub id: usize,
    pub nome: String,
    pub via: String,
    pub cartella: String,
    pub modificata: i64,
    pub in_download: bool,
    pub sincronizzata: bool,
    /// Occupa spazio una volta sola insieme a un'altra copia del gruppo: toglierla non ne libera.
    pub condivide: bool,
}

#[derive(Default)]
struct Visto {
    gruppi: Arc<Vec<Gruppo>>,
    ultimo: Option<ElencoDoppioni>,
}

/// L'ultima ricerca di doppioni. Le impronte non restano da nessuna parte.
#[derive(Default)]
pub struct Trovati {
    visto: Mutex<Visto>,
}

impl Trovati {
    pub fn cerca(&self, v: &Vista, posti: &Posti, cartelle: &[PathBuf], controllo: &Controllo, avanza: &Avanzamento) -> ElencoDoppioni {
        let gruppi = confronta(candidati(v, posti, cartelle), controllo, avanza);
        let download = orbita_core::download::cartella(posti);
        let mut visto = apri(&self.visto);
        let elenco = visto.ultimo.as_ref().map_or(0, |u| u.elenco) + 1;
        let mostrato = ElencoDoppioni { elenco, annullata: controllo.annullato(), gruppi: righe(&gruppi, download.as_deref()) };
        *visto = Visto { gruppi: Arc::new(gruppi), ultimo: Some(mostrato.clone()) };
        mostrato
    }

    pub fn ultimo(&self) -> Option<ElencoDoppioni> {
        apri(&self.visto).ultimo.clone()
    }

    /// Cosa succederebbe togliendo le copie `scelti` di quella ricerca. `None` se è stata annullata.
    pub fn anteprima(&self, elenco: u64, scelti: &[u32], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Option<Piano>, String> {
        let gruppi = {
            let visto = apri(&self.visto);
            if visto.ultimo.as_ref().is_none_or(|u| u.elenco != elenco) {
                return Err(VECCHIO.into());
            }
            visto.gruppi.clone()
        };
        let scelti: Vec<usize> = scelti.iter().map(|n| *n as usize).collect();
        match anteprima(&gruppi, &scelti, protetti, adesso, controllo) {
            Ok(piano) => Ok(Some(piano)),
            Err(Niente::Annullato) => Ok(None),
            Err(Niente::NumeroInventato) => Err(VECCHIO.into()),
            Err(Niente::TutteLeCopie) => Err("Di ogni file deve restare almeno una copia.".into()),
        }
    }

    /// I file che, guardati adesso, hanno ancora una copia identica: per il segno nella pagina Download.
    pub fn con_una_copia(&self) -> HashSet<PathBuf> {
        // Il lucchetto non si tiene mentre si guarda il disco.
        let gruppi = apri(&self.visto).gruppi.clone();
        ancora_copie(&gruppi)
    }
}

fn righe(gruppi: &[Gruppo], download: Option<&Path>) -> Vec<GruppoVisto> {
    let mut id = 0;
    gruppi
        .iter()
        .map(|g| {
            let mut cloni: HashMap<u64, usize> = HashMap::new();
            g.copie.iter().filter_map(|c| c.clone).for_each(|c| *cloni.entry(c).or_default() += 1);
            let copie = g.copie.iter().map(|c| {
                let testo = |p: &Path| p.to_string_lossy().into_owned();
                let vista = CopiaVista {
                    id,
                    nome: c.via.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                    via: testo(&c.via),
                    cartella: c.via.parent().map(testo).unwrap_or_default(),
                    modificata: c.identita.modificata,
                    in_download: download.is_some_and(|d| c.via.starts_with(d)),
                    sincronizzata: c.sincronizzato,
                    condivide: c.clone.is_some_and(|c| cloni[&c] > 1),
                };
                id += 1;
                vista
            });
            GruppoVisto { peso: g.peso, copie: copie.collect() }
        })
        .collect()
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::pulizia::{
        VoceAnteprima,
        comune::{Banco, MB, adesso, vista},
    };
    use orbita_core::{doppioni::Avanzamento, pulizia::Sistema};

    fn banco() -> Banco {
        let b = Banco::nuovo(Sistema::Macos);
        b.file("Downloads/film.mov", 2 * MB);
        b.file("Documents/film.mov", 2 * MB);
        b.file("Downloads/a.bin", MB);
        b.file("Documents/OneDrive/a.bin", MB);
        b
    }

    fn cerca(t: &Trovati, b: &Banco) -> ElencoDoppioni {
        let cartelle = [b.via("Downloads"), b.via("Documents")];
        t.cerca(&vista(b, 0), &b.posti, &cartelle, &Controllo::default(), &Avanzamento::default())
    }

    fn ora() -> Adesso<'static> {
        Adesso { quando: adesso(), aperte: Some(vec![]), ..Adesso::del_sistema() }
    }

    fn numero(e: &ElencoDoppioni, dove: &str) -> u32 {
        e.gruppi.iter().flat_map(|g| &g.copie).find(|c| c.via.replace('\\', "/").ends_with(dove)).unwrap().id as u32
    }

    #[test]
    fn la_finestra_riceve_gruppi_con_le_copie_numerate_in_fila() {
        let b = banco();
        let t = Trovati::default();
        assert!(t.ultimo().is_none());
        let e = cerca(&t, &b);
        assert!(!e.annullata);
        assert_eq!(e.gruppi.iter().map(|g| (g.peso, g.copie.len())).collect::<Vec<_>>(), [(2 * MB, 2), (MB, 2)]);
        assert_eq!(e.gruppi.iter().flat_map(|g| &g.copie).map(|c| c.id).collect::<Vec<_>>(), [0, 1, 2, 3]);
        let copia = |dove: &str| {
            let n = numero(&e, dove) as usize;
            e.gruppi.iter().flat_map(|g| &g.copie).nth(n).unwrap()
        };
        let film = copia("Downloads/film.mov");
        assert_eq!((film.nome.as_str(), film.in_download, film.sincronizzata, film.condivide), ("film.mov", true, false, false));
        assert!(film.via.starts_with(&film.cartella) && film.modificata > 0);
        assert_eq!((copia("OneDrive/a.bin").sincronizzata, copia("OneDrive/a.bin").in_download), (true, false));
        // La finestra riaperta ritrova quello che si era trovato, senza rileggere.
        assert_eq!(t.ultimo().unwrap().elenco, e.elenco);
    }

    #[test]
    fn l_anteprima_dice_quando_resta_solo_la_copia_sincronizzata() {
        let b = banco();
        let t = Trovati::default();
        let e = cerca(&t, &b);
        let protetti = Protetti::con(&b.posti, &[]);
        let scelti = [numero(&e, "Downloads/a.bin"), numero(&e, "Downloads/film.mov")];
        let piano = t.anteprima(e.elenco, &scelti, &protetti, &ora(), &Controllo::default()).unwrap().unwrap();
        let viste: Vec<VoceAnteprima> = piano.voci.iter().map(Into::into).collect();
        let sole: Vec<_> = viste.iter().filter(|v| v.solo_sincronizzata).map(|v| v.id).collect();
        assert_eq!(sole, [numero(&e, "Downloads/a.bin")]);
        assert!(viste.iter().all(|v| v.salto.is_none()));
    }

    #[test]
    fn numeri_di_un_elenco_di_prima_o_tutte_le_copie_si_rifiutano() {
        let b = banco();
        let t = Trovati::default();
        let prima = cerca(&t, &b).elenco;
        let e = cerca(&t, &b);
        assert!(e.elenco > prima);
        let protetti = Protetti::con(&b.posti, &[]);
        let prova = |elenco, scelti: &[u32]| t.anteprima(elenco, scelti, &protetti, &ora(), &Controllo::default());
        let tutte = [numero(&e, "Downloads/film.mov"), numero(&e, "Documents/film.mov")];
        assert!(prova(prima, &[0]).is_err() && prova(e.elenco, &[u32::MAX]).is_err());
        assert!(prova(e.elenco, &tutte).unwrap_err().contains("copia"));
        let fermata = Controllo::default();
        fermata.annulla();
        assert!(t.anteprima(e.elenco, &[0], &protetti, &ora(), &fermata).unwrap().is_none());
    }

    #[test]
    fn il_segno_ha_una_copia_c_e_solo_finche_l_altra_e_al_suo_posto() {
        let b = banco();
        let t = Trovati::default();
        assert!(t.con_una_copia().is_empty());
        cerca(&t, &b);
        assert!(t.con_una_copia().contains(&b.via("Downloads/film.mov")));
        std::fs::remove_file(b.via("Documents/film.mov")).unwrap();
        let con = t.con_una_copia();
        assert!(!con.contains(&b.via("Downloads/film.mov")) && con.contains(&b.via("Downloads/a.bin")));
    }
}
