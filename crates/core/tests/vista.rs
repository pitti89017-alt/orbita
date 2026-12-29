use orbita_core::{Analisi, Controllo, Dettagli, Disco, FILE_DA_SOLO, Luoghi, Progresso, Ruolo, VoceVista, Vista, Volume, analizza, conto};
use orbita_platform::{Lettore, Tipo, Voce};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::Ordering::Relaxed,
};

const MB: u64 = FILE_DA_SOLO;
const RADICE: &str = if cfg!(windows) { r"\dati" } else { "/dati" };

/// Un disco come quello di un Mac, con i dati sotto `/dati`, e una cartella con centomila elementi.
struct Mac;
impl Lettore for Mac {
    fn nome(&self) -> &'static str { "mac" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let voce = |nome: &str, tipo, peso| Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata: 5, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
        let mut cartelle = |nomi: &[&str]| nomi.iter().for_each(|n| f(voce(n, Tipo::Cartella, 0)));
        let dove = c.strip_prefix(RADICE).unwrap().components().map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>();
        match dove[..] {
            [] => {
                cartelle(&["Applications", "Library", "Users"]);
                f(voce("sciolto.bin", Tipo::File, 7 * MB));
            }
            ["Users"] => cartelle(&["io", "ospite", "Shared"]),
            ["Users", "io"] => cartelle(&["Tante", "Profonda", "Posta"]),
            ["Users", "io", "Posta"] => return Err(io::Error::from_raw_os_error(1)),
            ["Users", "io", "Tante"] => (0..100_000_u64).for_each(|i| f(voce(&format!("{i}.mov"), Tipo::File, MB + i))),
            ["Users", "io", "Profonda", ref giu @ ..] => {
                if giu.len() < 9 {
                    cartelle(&["giù"]);
                }
                f(voce("grande.bin", Tipo::File, 900 * MB));
                f(voce("minuscolo.bin", Tipo::File, MB));
            }
            ["Users", "ospite"] => f(voce("film.mov", Tipo::File, 50 * MB)),
            ["Users", "Shared"] => f(voce("gioco.pak", Tipo::File, 20 * MB)),
            ["Applications"] => f(voce("App.app", Tipo::File, 400 * MB)),
            ["Library"] => f(voce("cache.db", Tipo::File, 30 * MB)),
            _ => panic!("{c:?}"),
        }
        Ok(())
    }
}

fn luoghi() -> Luoghi {
    let sotto = |nomi: &[&str]| Path::new(RADICE).join(nomi.iter().collect::<PathBuf>());
    // La barra in fondo c'è apposta: a volte il sistema la mette.
    let personale = sotto(&["Users", "io", ""]);
    Luoghi { personale: Some(personale), utenti: Some(sotto(&["Users"])), applicazioni: vec![sotto(&["Applications"]), sotto(&["Manca"])], ..Default::default() }
}

fn vista(liberi: u64) -> (Vista, Progresso) {
    let volume = |nome: &str, usati, ruolo| Volume { nome: nome.into(), punto: RADICE.into(), usati, ruolo };
    let disco = Disco::nuovo(500_000 * MB, liberi, volume("Data", 0, Ruolo::Dati), vec![volume("macOS", 9000 * MB, Ruolo::Sistema), volume("VM", 1000 * MB, Ruolo::Servizio)]);
    let progresso = Progresso::nuovo(&luoghi());
    let e = analizza(Path::new(RADICE), &Mac, 4, &Controllo::default(), &progresso).unwrap();
    let conto = conto(&disco, &disco, &e.totale, Dettagli::default());
    (Vista::nuova(Analisi { quando: 1, disco, conto, albero: e.albero }, &luoghi()), progresso)
}

fn gruppo<'a>(v: &'a VoceVista, chiave: &str) -> &'a VoceVista {
    v.figli.iter().find(|f| f.chiave == Some(chiave)).unwrap_or_else(|| panic!("manca {chiave}"))
}

/// Il gruppo aperto da solo, con tutto quello che contiene.
fn apri(v: &Vista, radice: &VoceVista, chiave: &str) -> VoceVista {
    v.ramo(gruppo(radice, chiave).id.unwrap(), 1).unwrap().nodo
}

fn nomi(v: &VoceVista) -> Vec<&str> {
    v.figli.iter().map(|f| f.nome.as_str()).collect()
}

#[test]
fn i_gruppi_sommati_fanno_lo_spazio_usato() {
    let (v, _) = vista(300_000 * MB);
    let r = v.ramo(v.radice(), 2).unwrap();
    assert_eq!(r.nodo.peso, 200_000 * MB);
    assert_eq!(r.nodo.figli.iter().map(|f| f.peso).sum::<u64>(), 200_000 * MB);
    assert!(r.nodo.figli.is_sorted_by(|a, b| a.peso >= b.peso));
    let chiavi: std::collections::BTreeSet<_> = r.nodo.figli.iter().map(|f| f.chiave.unwrap()).collect();
    assert_eq!(chiavi, ["altri-utenti", "altro", "applicazioni", "non-spiegato", "personale", "sistema"].into());
    assert_eq!(v.analisi().conto.non_spiegato(), gruppo(&r.nodo, "non-spiegato").peso);
    assert_eq!(v.pesi().iter().map(|p| p.1).sum::<u64>(), 200_000 * MB);
}

#[test]
fn ogni_cartella_sta_in_un_gruppo_solo() {
    let (v, _) = vista(300_000 * MB);
    let r = v.ramo(v.radice(), 2).unwrap();
    assert_eq!(nomi(&apri(&v, &r.nodo, "altri-utenti")), ["ospite", "Shared"]);
    assert_eq!(nomi(&apri(&v, &r.nodo, "altro")), ["Library", "sciolto.bin"]);
    assert_eq!(nomi(&apri(&v, &r.nodo, "sistema")), ["macOS", "VM"]);
    assert!(gruppo(&r.nodo, "altri-utenti").ha_figli && gruppo(&r.nodo, "altri-utenti").figli.is_empty(), "pesa troppo poco per vedersi da qui");
    assert_eq!(gruppo(&r.nodo, "applicazioni").nome, "Applications");
    assert_eq!(gruppo(&r.nodo, "personale").nome, "io");
}

#[test]
fn se_i_file_pesano_piu_del_sistema_non_c_e_una_voce_negativa() {
    let (v, _) = vista(499_999 * MB);
    let r = v.ramo(v.radice(), 1).unwrap();
    assert!(v.analisi().conto.di_troppo() > 0);
    assert!(r.nodo.figli.iter().all(|f| f.chiave != Some("non-spiegato")));
}

#[test]
fn ramo_rifiuta_numeri_che_non_esistono() {
    let (v, _) = vista(300_000 * MB);
    let nodi = v.analisi().albero.nodi() as u32;
    for id in [nodi, 0x7FFF_FFFF, v.radice() + 1000, u32::MAX] {
        assert!(v.ramo(id, 3).is_none(), "{id}");
        assert!(v.via(id).is_none(), "{id}");
    }
}

#[test]
fn ramo_non_supera_i_limiti() {
    let (v, _) = vista(300_000 * MB);
    let r = v.ramo(v.radice(), 2).unwrap();
    let casa = gruppo(&r.nodo, "personale");
    let tante = casa.figli.iter().find(|f| f.nome == "Tante").unwrap();
    let r = v.ramo(tante.id.unwrap(), 5).unwrap();
    assert_eq!(r.nodo.figli.len(), 501);
    let resto = r.nodo.figli.last().unwrap();
    assert_eq!((resto.genere, resto.id, resto.elementi), ("altri-elementi", None, 99_500));
    assert_eq!(r.nodo.figli.iter().map(|f| f.peso).sum::<u64>(), r.nodo.peso, "il resto è sommato, non perso");

    let profonda = casa.figli.iter().find(|f| f.nome == "Profonda").unwrap();
    let r = v.ramo(profonda.id.unwrap(), 99).unwrap();
    let (mut qui, mut strati) = (&r.nodo, 0);
    while let Some(giu) = qui.figli.iter().find(|f| f.nome == "giù") {
        if strati > 0 {
            assert!(qui.figli.iter().all(|f| f.peso * 500 >= r.nodo.peso), "sotto il primo livello solo ciò che si vede");
        }
        (qui, strati) = (giu, strati + 1);
    }
    assert_eq!(strati, 5);
    assert!(qui.ha_figli, "si può ancora aprire");
}

#[test]
fn la_strada_porta_dal_disco_alla_cartella() {
    let (v, _) = vista(300_000 * MB);
    let r = v.ramo(v.radice(), 3).unwrap();
    let strada = |id: u32| v.ramo(id, 1).unwrap().strada.iter().map(|p| p.nome.clone()).collect::<Vec<_>>();
    let profonda = gruppo(&r.nodo, "personale").figli.iter().find(|f| f.nome == "Profonda").unwrap();
    let giu = profonda.figli.iter().find(|f| f.nome == "giù").unwrap();
    assert_eq!(strada(giu.id.unwrap())[1..], ["io", "Profonda", "giù"]);
    let ospite = &apri(&v, &r.nodo, "altri-utenti").figli[0];
    assert_eq!(v.ramo(ospite.id.unwrap(), 1).unwrap().strada.iter().map(|p| p.chiave).collect::<Vec<_>>(), [Some("disco"), Some("altri-utenti"), None]);
    let mac = &apri(&v, &r.nodo, "sistema").figli[0];
    assert_eq!(v.ramo(mac.id.unwrap(), 1).unwrap().strada.iter().map(|p| p.chiave).collect::<Vec<_>>(), [Some("disco"), Some("sistema"), None]);
    assert_eq!(strada(v.radice()).len(), 1);
    // Il volume dei dati è un dettaglio di macOS: il percorso si mostra come lo conosce chi usa il computer.
    assert_eq!(v.via(giu.id.unwrap()).unwrap(), if cfg!(windows) { r"\dati\Users\io\Profonda\giù" } else { "/Users/io/Profonda/giù" });
}

#[test]
fn i_parziali_per_gruppo_arrivano_al_peso_finale() {
    let (v, p) = vista(300_000 * MB);
    let finali = v.pesi();
    for (gruppo, peso) in p.gruppi() {
        let atteso = finali.iter().find(|f| f.0 == gruppo.chiave()).map_or(0, |f| f.1);
        // Il gruppo di sistema ha in più i volumi, che non si leggono.
        assert_eq!(peso, if gruppo.chiave() == "sistema" { 0 } else { atteso }, "{gruppo:?}");
    }
    assert_eq!(p.gruppi().iter().map(|g| g.1).sum::<u64>(), p.occupata.load(Relaxed));
    let l = v.lette_male();
    assert_eq!((l.chiuse + l.in_parte + l.protette, l.protette), (1, u64::from(cfg!(unix))));
}

/// Un Mac dove una cartella di sistema resta chiusa sempre, e una personale solo senza permesso.
struct ConPermesso(bool);
impl Lettore for ConPermesso {
    fn nome(&self) -> &'static str { "con permesso" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let dove = c.strip_prefix(RADICE).unwrap().components().map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>();
        let nomi: &[&str] = match dove[..] {
            [] => &["Users", "private"],
            ["Users"] => &["io", "ospite"],
            ["Users", "io"] => &["Posta"],
            ["private", "sigillata"] | ["Users", "ospite"] => return Err(io::Error::from_raw_os_error(1)),
            ["Users", "io", "Posta"] if !self.0 => return Err(io::Error::from_raw_os_error(1)),
            ["private"] => &["sigillata"],
            _ => &[],
        };
        for n in nomi {
            f(Voce { nome: (*n).into(), tipo: Tipo::Cartella, logica: 0, occupata: 0, modificata: 5, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None });
        }
        Ok(())
    }
}

#[test]
fn il_permesso_manca_solo_se_e_chiusa_una_cartella_personale() {
    let lette_male = |permesso| {
        let disco = Disco::nuovo(9 * MB, 0, Volume { nome: "Data".into(), punto: RADICE.into(), usati: 0, ruolo: Ruolo::Dati }, vec![]);
        let e = analizza(Path::new(RADICE), &ConPermesso(permesso), 2, &Controllo::default(), &Progresso::default()).unwrap();
        let conto = conto(&disco, &disco, &e.totale, Dettagli::default());
        let l = Vista::nuova(Analisi { quando: 1, disco, conto, albero: e.albero }, &luoghi()).lette_male();
        (l.protette, l.protette_personali)
    };
    // Su Windows quell'errore vuol dire altro, e un permesso simile non c'è.
    let atteso = |mac| if cfg!(unix) { mac } else { (0, 0) };
    assert_eq!(lette_male(false), atteso((3, 1)));
    assert_eq!(lette_male(true), atteso((2, 0)));
}
