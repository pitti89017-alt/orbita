use orbita_core::{Albero, Controllo, FILE_DA_SOLO, Genere, IdNodo, Lettura, Progresso, Totali, analizza};
use orbita_platform::{Lettore, Tipo, Voce};
use std::{ffi::OsStr, io, path::Path};

fn voce(nome: &str, tipo: Tipo, peso: u64) -> Voce {
    Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata: 5, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None }
}

fn leggi(l: &dyn Lettore, thread: usize) -> (Albero, Totali) {
    let e = analizza(Path::new("/radice"), l, thread, &Controllo::default(), &Progresso::default()).unwrap();
    (e.albero, e.totale)
}

/// Percorso, genere, stato e totali di ogni nodo, nell'ordine in cui si incontrano scendendo.
fn elenco(a: &Albero) -> Vec<(String, Genere, Lettura, Totali)> {
    let mut fuori = Vec::new();
    let mut da_vedere = vec![a.radice()];
    while let Some(id) = da_vedere.pop() {
        let n = a.nodo(id).unwrap();
        fuori.push((a.via(id).unwrap().display().to_string(), n.genere, n.lettura, n.totali));
        da_vedere.extend(a.figli(id));
    }
    fuori
}

fn trova(a: &Albero, su: IdNodo, nome: &str) -> IdNodo {
    a.figli(su).find(|f| *a.nodo(*f).unwrap().nome == *OsStr::new(nome)).unwrap_or_else(|| panic!("manca {nome}"))
}

/// Un bosco sempre uguale: quattro livelli da sei cartelle, file grandi e piccoli con pesi che dipendono dal percorso.
struct Bosco;
impl Lettore for Bosco {
    fn nome(&self) -> &'static str { "bosco" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        let seme = c.as_os_str().as_encoded_bytes().iter().fold(7_u64, |s, b| s.wrapping_mul(31).wrapping_add((*b).into()));
        if c.components().count() < 6 {
            (0..6).for_each(|i| f(voce(&format!("ramo {i}"), Tipo::Cartella, 0)));
        }
        for i in 0..5_u64 {
            f(voce(&format!("grande {i}"), Tipo::File, FILE_DA_SOLO + (seme >> i) % 1000));
            f(voce(&format!("piccolo {i}"), Tipo::File, (seme >> i) % 1000));
        }
        Ok(())
    }
}

#[test]
fn ogni_cartella_pesa_quanto_i_suoi_figli() {
    let (a, totale) = leggi(&Bosco, 1);
    let mut cartelle = 0;
    for id in (0..).map(IdNodo).take_while(|id| a.nodo(*id).is_some()) {
        let n = a.nodo(id).unwrap();
        let figli: Vec<_> = a.figli(id).map(|f| a.nodo(f).unwrap()).collect();
        assert!(figli.iter().all(|f| f.su == Some(id)));
        assert!(figli.is_sorted_by(|a, b| a.totali.occupata >= b.totali.occupata), "in ordine di peso");
        if n.genere != Genere::Cartella {
            assert!(figli.is_empty());
            continue;
        }
        cartelle += 1;
        let somma = |che: fn(&Totali) -> u64| figli.iter().map(|f| che(&f.totali)).sum::<u64>();
        assert_eq!(n.totali.occupata, somma(|t| t.occupata));
        assert_eq!(n.totali.logica, somma(|t| t.logica));
        assert_eq!(n.totali.file, somma(|t| t.file));
        // Una cartella conta anche sé stessa, la radice no.
        assert_eq!(n.totali.cartelle, somma(|t| t.cartelle) + u64::from(n.su.is_some()));
    }
    assert_eq!(cartelle, 1 + 6 + 36 + 216 + 1296);
    assert_eq!(a.nodo(a.radice()).unwrap().totali, totale);
    assert_eq!(elenco(&a), elenco(&leggi(&Bosco, 8).0), "uno o otto lavoratori, stesso albero");
}

struct Casa;
impl Lettore for Casa {
    fn nome(&self) -> &'static str { "casa" }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        match c.file_name().and_then(|n| n.to_str()) {
            Some("radice") => {
                for n in ["Posta", "Altrui", "Foto", "A metà"] {
                    f(voce(n, Tipo::Cartella, 0));
                }
                f(Voce { solo_cloud: true, ..voce("Nel cloud", Tipo::Cartella, 0) });
                Ok(())
            }
            Some("Posta") => Err(io::Error::from_raw_os_error(1)),
            Some("Altrui") => Err(io::Error::from_raw_os_error(13)),
            Some("A metà") => {
                f(voce("letto.txt", Tipo::File, 10));
                Err(io::Error::from_raw_os_error(13))
            }
            Some("Foto") => {
                f(voce("a.jpg", Tipo::File, 100));
                f(voce("b.jpg", Tipo::File, 200));
                f(voce("appena sotto.jpg", Tipo::File, FILE_DA_SOLO - 1));
                f(voce("grande.mov", Tipo::File, FILE_DA_SOLO));
                f(Voce { solo_cloud: true, occupata: 0, ..voce("lontano.mov", Tipo::File, 5 * FILE_DA_SOLO) });
                Ok(())
            }
            altro => panic!("aperta {altro:?}"),
        }
    }
}

#[test]
fn i_file_piccoli_stanno_insieme() {
    let (a, _) = leggi(&Casa, 2);
    let foto = trova(&a, a.radice(), "Foto");
    let figli: Vec<_> = a.figli(foto).map(|f| a.nodo(f).unwrap()).map(|n| (n.nome.to_str().unwrap(), n.genere, n.totali.file, n.totali.occupata)).collect();
    assert_eq!(
        figli,
        [
            ("", Genere::AltriFile, 3, FILE_DA_SOLO + 299),
            ("grande.mov", Genere::File, 1, FILE_DA_SOLO),
            ("lontano.mov", Genere::File, 1, 0),
        ]
    );
    // Un file solo nel cloud non pesa, ma se è grande si vede lo stesso.
    let lontano = a.nodo(trova(&a, foto, "lontano.mov")).unwrap();
    assert_eq!((lontano.lettura, lontano.totali.logica), (Lettura::SoloCloud, 5 * FILE_DA_SOLO));
    assert_eq!(a.via(trova(&a, foto, "grande.mov")).unwrap(), Path::new("/radice/Foto/grande.mov"));
    assert_eq!(a.via(a.radice()).unwrap(), Path::new("/radice"));
}

#[test]
fn una_cartella_protetta_resta_nell_albero() {
    let (a, _) = leggi(&Casa, 2);
    let stato = |n: &str| a.nodo(trova(&a, a.radice(), n)).unwrap().lettura;
    assert_eq!(stato("Posta"), if cfg!(unix) { Lettura::Protetta } else { Lettura::Chiusa });
    assert_eq!(stato("Altrui"), Lettura::Chiusa);
    assert_eq!(stato("A metà"), Lettura::InParte);
    assert_eq!(stato("Nel cloud"), Lettura::SoloCloud);
    assert_eq!(stato("Foto"), Lettura::Completa);
}

#[test]
fn un_numero_inventato_non_trova_niente() {
    let (a, _) = leggi(&Casa, 1);
    for id in [u32::MAX, 1000].map(IdNodo) {
        assert!(a.nodo(id).is_none());
        assert_eq!(a.figli(id).count(), 0);
        assert!(a.via(id).is_none());
    }
}
