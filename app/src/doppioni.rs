//! La pagina «Doppioni»: i gruppi di file identici, e cosa si toglierebbe. La finestra manda solo numeri.

use crate::apri;
use orbita_core::{
    Controllo, Vista,
    doppioni::{Avanzamento, Gruppo, Niente, ancora_copie, anteprima, candidati_e_chiuse, confronta, non_viste, proteggi},
    pulizia::{Adesso, Piano, Posti, Protetti},
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::Ordering::Relaxed},
};

/// Risultati di prima, o un numero che la finestra non ha avuto.
const VECCHIO: &str = "I doppioni mostrati sono di prima: cercali di nuovo.";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElencoDoppioni {
    /// Il numero da rimandare con l'anteprima.
    pub elenco: u64,
    /// La ricerca è stata fermata: ci sono solo i gruppi controllati fino in fondo.
    pub annullata: bool,
    /// Cartelle in cui si cerca ma dove non si è potuto guardare.
    pub non_viste: Vec<String>,
    /// Cartelle e file che non si sono lasciati leggere.
    pub non_letti: u64,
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
    /// Zero finché non si è cercato.
    elenco: u64,
    annullata: bool,
    non_viste: Vec<String>,
    non_letti: u64,
    download: Option<PathBuf>,
    gruppi: Arc<Vec<Gruppo>>,
}

/// L'ultima ricerca di doppioni. Le impronte non restano da nessuna parte.
#[derive(Default)]
pub struct Trovati {
    visto: Mutex<Visto>,
}

impl Trovati {
    /// `download`: la cartella Download com'è per il sistema, per dire quali copie stanno lì.
    pub fn cerca(&self, v: &Vista, posti: &Posti, cartelle: &[PathBuf], download: Option<PathBuf>, controllo: &Controllo, avanza: &Avanzamento) -> ElencoDoppioni {
        let (file, chiuse) = candidati_e_chiuse(v, posti, cartelle);
        let gruppi = Arc::new(confronta(file, controllo, avanza));
        let non_letti = chiuse + avanza.non_letti.load(Relaxed);
        let non_viste: Vec<String> = non_viste(v, posti, cartelle).iter().map(|c| c.to_string_lossy().into_owned()).collect();
        let annullata = controllo.annullato();
        let mut visto = apri(&self.visto);
        let elenco = visto.elenco + 1;
        *visto = Visto { elenco, annullata, non_viste: non_viste.clone(), non_letti, download: download.clone(), gruppi: gruppi.clone() };
        let tutte = gruppi.iter().flat_map(|g| &g.copie).map(|c| c.via.clone()).collect();
        ElencoDoppioni { elenco, annullata, non_viste, non_letti, gruppi: righe(&gruppi, download.as_deref(), &tutte) }
    }

    /// L'ultima ricerca, senza quello che nel frattempo è stato tolto. Si guardano solo i dati dei file, non il contenuto.
    pub fn ultimo(&self) -> Option<ElencoDoppioni> {
        // Il lucchetto non si tiene mentre si guarda il disco.
        let (elenco, annullata, non_viste, non_letti, download, gruppi) = {
            let v = apri(&self.visto);
            (v.elenco, v.annullata, v.non_viste.clone(), v.non_letti, v.download.clone(), v.gruppi.clone())
        };
        (elenco > 0).then(|| ElencoDoppioni { elenco, annullata, non_viste, non_letti, gruppi: righe(&gruppi, download.as_deref(), &ancora_copie(&gruppi)) })
    }

    /// Cosa succederebbe togliendo le copie `scelti` di quella ricerca. `None` se è stata annullata.
    pub fn anteprima(&self, elenco: u64, scelti: &[u32], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Option<Piano>, String> {
        let gruppi = {
            let visto = apri(&self.visto);
            if visto.elenco != elenco || elenco == 0 {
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

    /// Per la pagina Download, che dei gruppi non sa niente: di una copia conosciuta ne resta sempre una.
    pub fn proteggi(&self, piano: &mut Piano) {
        // Il lucchetto non si tiene mentre si guarda il disco.
        let gruppi = apri(&self.visto).gruppi.clone();
        proteggi(piano, &gruppi);
    }

    /// I file che, guardati adesso, hanno ancora una copia identica: per il segno nella pagina Download.
    pub fn con_una_copia(&self) -> HashSet<PathBuf> {
        // Il lucchetto non si tiene mentre si guarda il disco.
        let gruppi = apri(&self.visto).gruppi.clone();
        ancora_copie(&gruppi)
    }
}

/// I gruppi con le copie che sono in `ci`, numerate come in fila su tutti i gruppi. Un gruppo senza copie sparisce.
fn righe(gruppi: &[Gruppo], download: Option<&Path>, ci: &HashSet<PathBuf>) -> Vec<GruppoVisto> {
    let mut id = 0;
    gruppi
        .iter()
        .map(|g| {
            let mut cloni: HashMap<u64, usize> = HashMap::new();
            g.copie.iter().filter(|c| ci.contains(&c.via)).filter_map(|c| c.clone).for_each(|c| *cloni.entry(c).or_default() += 1);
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
                    condivide: c.clone.is_some_and(|c| cloni.get(&c).is_some_and(|n| *n > 1)),
                };
                id += 1;
                ci.contains(&c.via).then_some(vista)
            });
            GruppoVisto { peso: g.peso, copie: copie.flatten().collect() }
        })
        .filter(|g| !g.copie.is_empty())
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
        t.cerca(&vista(b, 0), &b.posti, &cartelle, Some(b.via("Downloads")), &Controllo::default(), &Avanzamento::default())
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
    fn l_elenco_riaperto_non_mostra_le_copie_che_non_ci_sono_piu() {
        let b = banco();
        b.file("Documents/terzo.mov", 2 * MB);
        let t = Trovati::default();
        let prima = cerca(&t, &b);
        let copie = |e: &ElencoDoppioni| e.gruppi.iter().flat_map(|g| &g.copie).map(|c| (c.nome.clone(), c.id)).collect::<Vec<_>>();
        let tolta = numero(&prima, "Documents/film.mov") as usize;
        std::fs::rename(b.via("Documents/film.mov"), b.via("Documents/via.tmp")).unwrap();
        std::fs::remove_file(b.via("Documents/OneDrive/a.bin")).unwrap();
        let dopo = t.ultimo().unwrap();
        // Le altre tengono il loro numero; un gruppo rimasto con una copia sola sparisce.
        assert_eq!(copie(&dopo), copie(&prima).into_iter().filter(|(_, id)| *id != tolta && *id < 3).collect::<Vec<_>>());
        std::fs::rename(b.via("Documents/via.tmp"), b.via("Documents/film.mov")).unwrap();
        assert_eq!(t.ultimo().unwrap().gruppi.iter().map(|g| g.copie.len()).collect::<Vec<_>>(), [3]);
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

    #[test]
    fn la_pagina_download_non_toglie_tutte_le_copie() {
        let b = banco();
        b.file("Downloads/gita.zip", 3 * MB);
        b.file("Downloads/gita (1).zip", 3 * MB);
        let t = Trovati::default();
        cerca(&t, &b);
        let s = crate::download::Scaricati::default();
        let elenco = s.elenco(&s.turno(), Some(b.via("Downloads")), &b.posti, &[], &orbita_platform::LettoreNormale).unwrap().unwrap();
        let scelti: Vec<u32> = elenco.voci.iter().filter(|v| v.nome.starts_with("gita")).map(|v| v.id as u32).collect();
        let mut piano = s.anteprima(elenco.elenco, &scelti, &Protetti::con(&b.posti, &[]), &ora(), &Controllo::default()).unwrap().unwrap();
        t.proteggi(&mut piano);
        let salti: Vec<_> = piano.voci.iter().filter_map(|v| v.salto.as_ref().map(|s| (v.via.file_name().unwrap().to_str().unwrap(), s.chiave().0))).collect();
        assert_eq!(salti, [("gita.zip", "ultima-copia")]);
    }

    #[test]
    fn la_finestra_sa_cosa_non_si_e_guardato() {
        let b = banco();
        let fuori = b.radice.join("Dati");
        std::fs::create_dir_all(&fuori).unwrap();
        let t = Trovati::default();
        let e = t.cerca(&vista(&b, 0), &b.posti, &[b.via("Downloads"), b.via("Documents"), fuori.clone()], None, &Controllo::default(), &Avanzamento::default());
        assert_eq!((e.non_viste.clone(), e.non_letti), (vec![fuori.to_string_lossy().into_owned()], 0));
        assert_eq!(t.ultimo().unwrap().non_viste, e.non_viste);
    }
}
