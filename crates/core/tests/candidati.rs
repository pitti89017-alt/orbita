//! Dalle regole all'elenco di cosa si può togliere.
mod comune;

use comune::{Banco, MB, adesso, di_sistema, regole_mac, vista, vista_con};
use orbita_core::{
    Albero, Genere, IdNodo, VoceVista,
    pulizia::{Candidato, Livello, Regola, Sistema, leggi_regole, tutte_le_regole},
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn insieme(nomi: &[&str]) -> BTreeSet<String> {
    nomi.iter().map(|n| n.to_string()).collect()
}

fn regola(id: &str, livello: &str, altro: &str) -> Regola {
    let testo = format!("[[regola]]\nid = \"{id}\"\nversione = 1\nsistema = \"tutti\"\nlivello = \"{livello}\"\nnome = \"N\"\nchi = \"C\"\nse_tolgo = \"S.\"\nfonte = \"https://x\"\n{altro}");
    let lette = leggi_regole(&[("prova", &testo)]);
    assert_eq!(lette.rotte, Vec::<String>::new());
    lette.regole.into_iter().next().unwrap()
}

/// Per ogni regola: i file che ci sono, e quali cartelle devono diventare candidate. Il resto non si tocca.
struct Prova {
    id: &'static str,
    trova: &'static [&'static str],
    lascia: &'static [&'static str],
}

const PROVE: &[Prova] = &[
    Prova {
        id: "cargo",
        trova: &["{personale}/.cargo/registry/cache/", "{personale}/.cargo/registry/src/", "{personale}/.cargo/git/db/", "{personale}/.cargo/git/checkouts/"],
        lascia: &["{personale}/.cargo/credentials.toml", "{personale}/.cargo/config.toml", "{personale}/.cargo/bin/programma", "{personale}/.cargo/registry/index/x"],
    },
    Prova { id: "gradle", trova: &["{personale}/.gradle/caches/"], lascia: &["{personale}/.gradle/gradle.properties", "{personale}/.gradle/init.d/x", "{personale}/caches/x"] },
    Prova {
        id: "chrome-mac",
        trova: &["{cache}/Google/Chrome/Default/Cache/", "{cache}/Google/Chrome/Profile 1/Code Cache/"],
        lascia: &["{cache}/Google/Chrome/Default/Altro/x", "{cache}/Google/DriveFS/x", "{personale}/Library/Application Support/Google/Chrome/Default/Cookies"],
    },
    Prova { id: "firefox-mac", trova: &["{cache}/Firefox/Profiles/a.default/cache2/"], lascia: &["{cache}/Firefox/Profiles/a.default/startupCache/x", "{personale}/Library/Application Support/Firefox/Profiles/a.default/logins.json"] },
    Prova { id: "npm-mac", trova: &["{personale}/.npm/_cacache/"], lascia: &["{personale}/.npm/_logs/x", "{personale}/.npmrc"] },
    Prova { id: "pip-mac", trova: &["{cache}/pip/"], lascia: &["{cache}/pip-tools/x", "{personale}/Library/Application Support/pip/pip.conf"] },
    Prova { id: "homebrew", trova: &["{cache}/Homebrew/"], lascia: &["{personale}/homebrew/bin/x"] },
    Prova { id: "temporanei-mac", trova: &["{temporanei}/una/", "{temporanei}/grande.tmp"], lascia: &["{temporanei}/com.apple.launchd/x", "{temporanei}/TemporaryItems/x"] },
    Prova { id: "log-mac", trova: &["{log}/Una/", "{log}/vecchio.log", "{log}/DiagnosticReports/app.ips"], lascia: &["{personale}/Logs/diario.txt"] },
    Prova { id: "altre-cache-mac", trova: &["{cache}/com.una.app/", "{cache}/sciolta.bin"], lascia: &["{cache}/com.apple.Safari/x", "{cache}/com.orbita.desktop/x", "{personale}/Library/Containers/una/Data/Library/Caches/x"] },
    Prova { id: "xcode-derived-data", trova: &["{personale}/Library/Developer/Xcode/DerivedData/"], lascia: &["{personale}/Library/Developer/Xcode/Archives/x", "{personale}/Library/Developer/CoreSimulator/Devices/x"] },
    Prova {
        id: "chrome-windows",
        trova: &["{locale}/Google/Chrome/User Data/Default/Cache/", "{locale}/Google/Chrome/User Data/Default/Code Cache/"],
        lascia: &[
            "{locale}/Google/Chrome/User Data/Default/Login Data",
            "{locale}/Google/Chrome/User Data/Default/Cookies",
            "{locale}/Google/Chrome/User Data/Default/IndexedDB/x",
            "{locale}/Google/Chrome/User Data/Local State",
        ],
    },
    Prova { id: "firefox-windows", trova: &["{locale}/Mozilla/Firefox/Profiles/a.default/cache2/"], lascia: &["{locale}/Mozilla/Firefox/Profiles/a.default/altro/x", "{personale}/AppData/Roaming/Mozilla/Firefox/Profiles/a.default/logins.json"] },
    Prova { id: "npm-windows", trova: &["{locale}/npm-cache/_cacache/"], lascia: &["{locale}/npm-cache/_logs/x", "{personale}/AppData/Roaming/npm/node_modules/x"] },
    Prova { id: "pip-windows", trova: &["{locale}/pip/Cache/"], lascia: &["{locale}/pip/altro/x"] },
    Prova { id: "temporanei-windows", trova: &["{temporanei}/una/", "{temporanei}/grande.tmp"], lascia: &["{locale}/Programs/x"] },
    Prova { id: "crash-windows", trova: &["{locale}/CrashDumps/app.exe.1.dmp"], lascia: &["{locale}/Altro/app.dmp"] },
    Prova { id: "yarn-mac", trova: &["{cache}/Yarn/"], lascia: &["{personale}/.yarnrc", "{personale}/.yarn/releases/yarn.cjs"] },
    // Accanto alla cache Yarn su Windows tiene i pacchetti installati per tutto il computer.
    Prova { id: "yarn-windows", trova: &["{locale}/Yarn/Cache/"], lascia: &["{locale}/Yarn/Data/global/x", "{locale}/Yarn/bin/x"] },
    Prova { id: "go-mac", trova: &["{cache}/go-build/"], lascia: &["{personale}/go/pkg/mod/x", "{personale}/go/bin/programma"] },
    Prova { id: "go-windows", trova: &["{locale}/go-build/"], lascia: &["{personale}/go/pkg/mod/x", "{personale}/go/bin/programma.exe"] },
    Prova { id: "cocoapods", trova: &["{cache}/CocoaPods/"], lascia: &["{personale}/.cocoapods/repos/x"] },
    Prova { id: "bun", trova: &["{personale}/.bun/install/cache/"], lascia: &["{personale}/.bun/bin/bun", "{personale}/.bun/install/global/x", "{personale}/.bunfig.toml"] },
    Prova {
        id: "playwright-mac",
        trova: &["{cache}/ms-playwright/chromium-1259/", "{cache}/ms-playwright/chromium_headless_shell-1259/", "{cache}/ms-playwright/firefox-1588/", "{cache}/ms-playwright/webkit_mac14_special-2251/", "{cache}/ms-playwright/ffmpeg-1013/"],
        lascia: &["{cache}/ms-playwright/mcp-chrome-profile/Default/Cookies", "{cache}/ms-playwright/daemon/sessione/x", "{cache}/ms-playwright/sciolto.bin"],
    },
    Prova {
        id: "playwright-windows",
        trova: &["{locale}/ms-playwright/chromium-1259/", "{locale}/ms-playwright/firefox-1588/", "{locale}/ms-playwright/webkit-2412/"],
        lascia: &["{locale}/ms-playwright/mcp-msedge-profile/Default/Cookies", "{locale}/ms-playwright/daemon/sessione/x"],
    },
    Prova {
        id: "node-modules",
        trova: &["Progetti/sito/node_modules/"],
        lascia: &["Progetti/sito/package.json", "Progetti/sito/src/x", "Foto/node_modules/x", ".vscode/extensions/una/node_modules/x", ".vscode/extensions/una/package.json"],
    },
    Prova { id: "next", trova: &["Progetti/sito/.next/"], lascia: &["Progetti/sito/package.json", "Progetti/sito/next/x", "Foto/.next/x"] },
    Prova { id: "dist", trova: &["Progetti/sito/dist/"], lascia: &["Progetti/sito/package.json", "Foto/dist/x"] },
    Prova { id: "cargo-target", trova: &["Progetti/motore/target/"], lascia: &["Progetti/motore/Cargo.toml", "Foto/target/x"] },
];

#[test]
fn ogni_regola_ha_la_sua_prova() {
    let provate: BTreeSet<_> = PROVE.iter().map(|p| p.id).collect();
    let tutte: BTreeSet<_> = tutte_le_regole().regole.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(provate, tutte);
    assert_eq!(provate.len(), PROVE.len());

    for p in PROVE {
        let r = tutte_le_regole().regole.iter().find(|r| r.id == p.id).unwrap();
        let b = Banco::nuovo(r.sistema);
        for f in p.trova {
            // Con la barra in fondo è una cartella, con un file grande e uno piccolo.
            match f.strip_suffix('/') {
                Some(c) => {
                    b.file(&format!("{c}/dentro/grande.bin"), MB + 7);
                    b.file(&format!("{c}/{}", r.dentro.as_deref().unwrap_or("piccolo.txt")), 9);
                }
                None => drop(b.file(f, MB + 7)),
            }
        }
        for f in p.lascia {
            b.file(f, MB + 7);
        }
        let a = b.analizza();
        let attesi: BTreeSet<_> = p.trova.iter().map(|f| b.nome(&b.via(f))).collect();
        // Fra quattro mesi è tutto fermo.
        let trovati = b.trova(&a, std::slice::from_ref(r), 120);
        assert_eq!(b.nomi(&a, &trovati), attesi, "{}", p.id);
        assert!(trovati.iter().all(|c| c.livello == r.livello && c.peso >= MB && c.regola == 0), "{}", p.id);
        // Oggi no: chi chiede che sia fermo non trova niente.
        let oggi = b.trova(&a, std::slice::from_ref(r), 0).len();
        assert_eq!(oggi, if r.fermo_da_giorni.is_some() { 0 } else { attesi.len() }, "{}", p.id);
    }
}

#[test]
fn niente_si_conta_due_volte() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Progetti/sito/package.json", 5);
    b.file("Progetti/sito/node_modules/a/package.json", 5);
    b.file("Progetti/sito/node_modules/a/node_modules/b/grande.bin", 2 * MB);
    b.file("Progetti/sito/node_modules/a/dist/grande.bin", MB);
    b.file("{cache}/doppia/x", MB);
    let mut regole = di_sistema(Sistema::Macos);
    // Lo stesso posto detto da due regole: vale la più prudente, in qualunque ordine siano.
    regole.insert(0, regola("gialla", "giallo", "dove = [\"{cache}/doppia\"]"));
    regole.push(regola("verde", "verde", "dove = [\"{cache}/doppia\"]"));
    regole.push(regola("dentro", "verde", "dove = [\"{cache}/doppia/x\"]"));
    let a = b.analizza();
    let trovati = b.trova(&a, &regole, 120);
    assert_eq!(b.nomi(&a, &trovati), insieme(&["Users/io/Progetti/sito/node_modules", "Users/io/Library/Caches/doppia"]));
    assert_eq!(trovati.len(), 2);
    let doppia = trovati.iter().find(|c| b.nome(&a.via(c.nodo).unwrap()).ends_with("doppia")).unwrap();
    assert_eq!((doppia.livello, regole[doppia.regola].id.as_str()), (Livello::Giallo, "gialla"));
}

#[test]
fn una_regola_generica_cede_a_quella_precisa() {
    let b = Banco::nuovo(Sistema::Macos);
    for f in ["{cache}/Google/Chrome/Default/Cache/x", "{cache}/Google/DriveFS/x", "{cache}/Homebrew/x", "{cache}/com.altra/x"] {
        b.file(f, MB);
    }
    // Una cache di Firefox vuota: la regola precisa la riconosce lo stesso, e «Firefox» intera non si propone.
    b.file("{cache}/Firefox/Profiles/a/cache2/piccolo", 3);
    b.file("{cache}/Firefox/Profiles/a/altro", MB);
    let regole = di_sistema(Sistema::Macos);
    let a = b.analizza();
    let trovati = b.trova(&a, &regole, 0);
    assert_eq!(b.nomi(&a, &trovati), insieme(&["Users/io/Library/Caches/Google/Chrome/Default/Cache", "Users/io/Library/Caches/Homebrew", "Users/io/Library/Caches/com.altra"]));
    let livelli: BTreeMap<_, _> = trovati.iter().map(|c| (regole[c.regola].id.as_str(), c.livello)).collect();
    assert_eq!(livelli, BTreeMap::from([("altre-cache-mac", Livello::Giallo), ("chrome-mac", Livello::Verde), ("homebrew", Livello::Verde)]));
}

#[test]
fn i_profili_con_gli_accessi_non_si_propongono() {
    let b = Banco::nuovo(Sistema::Macos);
    // Solo profili di browser, senza i browser: nemmeno la regola generica propone la cartella intera.
    b.file("{cache}/ms-playwright/mcp-chrome-profile/Default/Cookies", 2 * MB);
    b.file("{cache}/ms-playwright-mcp/mcp-chrome-abc/Default/Cookies", 2 * MB);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&[]));
}

#[test]
fn col_deposito_condiviso_di_bun_la_cache_non_si_propone() {
    let b = Banco::nuovo(Sistema::Macos);
    // Con il deposito condiviso i progetti puntano qui dentro: toglierlo li rompe.
    b.file("{personale}/.bun/install/cache/react@18.3.1/grande.bin", 2 * MB);
    b.file("{personale}/.bun/install/cache/links/react@18.3.1-ab/x", MB);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&[]));
}

#[test]
fn col_corpus_del_fuzzing_la_cache_di_go_non_si_propone() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/go-build/00/grande.bin", 2 * MB);
    // «go clean -cache» questa la lascia: sono prove trovate in ore di lavoro.
    b.file("{cache}/go-build/fuzz/progetto/FuzzUno/caso", MB);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&[]));
}

#[test]
fn una_cartella_col_nome_giusto_ma_senza_progetto_non_vale() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Foto/target/matrimonio.jpg", 2 * MB);
    b.file("Foto/node_modules/vacanze.jpg", 2 * MB);
    b.file("Foto/dist/compleanno.jpg", 2 * MB);
    // Un progetto vero dentro una cartella che si chiama «dist» si trova lo stesso.
    b.file("Foto/dist/sito/package.json", 5);
    b.file("Foto/dist/sito/node_modules/a/x", MB);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&["Users/io/Foto/dist/sito/node_modules"]));
}

#[test]
fn un_progetto_su_cui_si_lavora_non_si_tocca() {
    let b = Banco::nuovo(Sistema::Macos);
    for sito in ["vivo", "fermo"] {
        b.file(&format!("Progetti/{sito}/package.json"), 5);
        b.file(&format!("Progetti/{sito}/src/pagina.js"), 5);
        b.file(&format!("Progetti/{sito}/node_modules/a/package.json"), 5);
        // Un pacchetto con altri pacchetti dentro: non è un progetto fermo, anche se nessuno lo tocca.
        b.file(&format!("Progetti/{sito}/node_modules/a/node_modules/b/x"), MB);
    }
    // Un file piccolo cambiato da poco basta a dire che il progetto è vivo.
    b.toccato_tra("Progetti/vivo/src/pagina.js", 100);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&["Users/io/Progetti/fermo/node_modules"]));
}

#[test]
fn i_pacchetti_dei_programmi_non_sono_progetti() {
    let b = Banco::nuovo(Sistema::Macos);
    // Una cartella nascosta di uno strumento, e pacchetti installati senza un progetto accanto.
    b.file("Progetti/sito/.strumento/uno/package.json", 5);
    b.file("Progetti/sito/.strumento/uno/node_modules/x", MB);
    b.file("Strumenti/node_modules/a/package.json", 5);
    b.file("Strumenti/node_modules/a/node_modules/b/x", MB);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 120)), insieme(&[]));
}

#[test]
fn una_regola_sbagliata_non_propone_niente_di_vietato() {
    let b = Banco::nuovo(Sistema::Macos);
    for f in ["Documents/x", ".ssh/x", "Library/Mail/x", "OneDrive/sito/dist/x", "Foto.photoslibrary/x", "Pictures/Foto.photoslibrary/x", "{cache}/com.apple.x/x", "Buona/x"] {
        b.file(f, MB);
    }
    let dove = ["*", "Documents", ".ssh", ".ssh/*", "Library/*", "Library/Mail/*", "OneDrive/*", "OneDrive/sito/dist", "Pictures/*", "Library/Caches", "Library/Caches/*"].map(|d| format!("\"{{personale}}/{d}\"")).join(", ");
    let sbagliata = regola("sbagliata", "verde", &format!("dove = [{dove}]"));
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &[sbagliata], 120)), insieme(&["Users/io/Buona"]));
}

/// Quello che un disco vero non lascia preparare: date sconosciute, cartelle chiuse, voci solo nel cloud.
#[test]
fn quello_che_non_si_sa_non_si_propone() {
    use orbita_core::{Controllo, Progresso, analizza, pulizia::{Posti, candidati}};
    use orbita_platform::{Lettore, Tipo, Voce};
    use std::{io, path::Path};
    struct Finto;
    impl Lettore for Finto {
        fn nome(&self) -> &'static str {
            "finto"
        }
        fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
            let voce = |nome: &str, tipo, peso, modificata| Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None };
            match c.file_name().unwrap().to_str().unwrap() {
                "T" => {
                    ["buona", "senza data", "chiusa", "a meta"].into_iter().for_each(|n| f(voce(n, Tipo::Cartella, 0, 5)));
                    f(Voce { solo_cloud: true, ..voce("nel cloud.bin", Tipo::File, 9 * MB, 5) });
                }
                "chiusa" => return Err(io::ErrorKind::PermissionDenied.into()),
                "a meta" => {
                    f(voce("grande.bin", Tipo::File, 2 * MB, 5));
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                "senza data" => {
                    f(voce("grande.bin", Tipo::File, 2 * MB, 5));
                    f(voce("piccolo", Tipo::File, 7, 0));
                }
                _ => {
                    f(voce("grande.bin", Tipo::File, 2 * MB, 5));
                    f(voce("piccolo", Tipo::File, 7, 6));
                }
            }
            Ok(())
        }
    }
    let radice = if cfg!(windows) { r"C:\T" } else { "/T" };
    let a = analizza(Path::new(radice), &Finto, 1, &Controllo::default(), &Progresso::default()).unwrap().albero;
    let posti = Posti { temporanei: Some(radice.into()), ..Default::default() };
    let trovati = candidati(&a, &Banco::disco(), &posti, &di_sistema(Sistema::Macos), 100 * comune::GIORNO);
    let nomi: Vec<_> = trovati.iter().map(|c| (a.nodo(c.nodo).unwrap().nome.to_str().unwrap().to_string(), c.modificata)).collect();
    // La data è quella dell'ultima cosa cambiata lì dentro, anche se è un file piccolo.
    assert_eq!(nomi, [("buona".to_string(), 6)]);
}

#[test]
fn i_temporanei_ancora_usati_restano() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{temporanei}/fermo/x", MB);
    b.file("{temporanei}/vivo/x", MB);
    b.file("{temporanei}/vivo/a/b/blocco", 1);
    b.toccato_tra("{temporanei}/vivo/a/b/blocco", 5);
    let a = b.analizza();
    assert_eq!(b.nomi(&a, &b.trova(&a, &di_sistema(Sistema::Macos), 8)), insieme(&["T/fermo"]));
}

fn pieno() -> Banco {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/a/uno", 3 * MB);
    b.file("{cache}/Homebrew/due", 10);
    b.file("{cache}/com.una/x", 2 * MB);
    b.file("{cache}/com.apple.x/x", 2 * MB);
    b.file("{temporanei}/una/x", MB);
    b.file("Progetti/sito/package.json", 5);
    b.file("Progetti/sito/src/x", MB);
    b.file("Progetti/sito/node_modules/a/x", MB);
    b.file("Documents/tesi.docx", MB);
    b.file(".zshrc", 5);
    b
}

#[test]
fn verdi_e_gialli_tornano_con_i_candidati() {
    let v = vista(&pieno(), 120);
    let a: &Albero = &v.analisi().albero;
    let candidati: &[Candidato] = v.candidati();
    assert_eq!(candidati.len(), 4);
    assert!(candidati.windows(2).all(|c| c[0].peso >= c[1].peso), "dal più pesante");

    let scelti: HashSet<_> = candidati.iter().map(|c| c.nodo).collect();
    let sotto = |n: IdNodo, su: IdNodo| std::iter::successors(Some(n), |i| a.nodo(*i).unwrap().su).any(|i| i == su);
    for i in 0..a.nodi() as u32 {
        let id = IdNodo(i);
        let voce = v.ramo(i, 1).unwrap().nodo;
        let somma = |l| candidati.iter().filter(|c| c.livello == l && sotto(c.nodo, id)).map(|c| c.peso).sum::<u64>();
        let dentro = candidati.iter().find(|c| sotto(id, c.nodo)).map(|c| c.livello);
        let atteso = match dentro {
            // Dentro a una voce verde è tutto verde.
            Some(Livello::Verde) => (voce.peso, 0),
            Some(_) => (0, voce.peso),
            None => (somma(Livello::Verde), somma(Livello::Giallo)),
        };
        assert_eq!((voce.verdi, voce.gialli), atteso, "{:?}", a.via(id));
        if let Some(l) = dentro {
            assert_eq!(voce.livello, Some(l), "{:?}", a.via(id));
        } else if voce.verdi + voce.gialli > 0 {
            assert_eq!(voce.livello, None, "contiene livelli diversi");
        }
        assert!(!scelti.contains(&id) || voce.livello.is_some());
    }
    // Il disco intero li somma tutti.
    let radice = v.ramo(v.radice(), 1).unwrap().nodo;
    assert_eq!(radice.verdi + radice.gialli, candidati.iter().map(|c| c.peso).sum::<u64>());
    let gruppi: u64 = radice.figli.iter().map(|g| g.verdi + g.gialli).sum();
    assert_eq!(gruppi, radice.verdi + radice.gialli);
}

#[test]
fn il_resto_e_dell_utente_o_del_sistema() {
    let b = pieno();
    let v = vista(&b, 120);
    let a = &v.analisi().albero;
    let voce = |p: &str| -> VoceVista {
        let cercata = b.nome(&b.via(p));
        let id = (0..a.nodi() as u32).find(|i| a.nodo(IdNodo(*i)).unwrap().genere != Genere::AltriFile && b.nome(&a.via(IdNodo(*i)).unwrap()) == cercata).unwrap();
        v.ramo(id, 1).unwrap().nodo
    };
    assert_eq!(voce("Documents").livello, Some(Livello::Rosso));
    assert_eq!(voce("Documents/tesi.docx").livello, Some(Livello::Rosso));
    assert_eq!(voce("Progetti/sito/src/x").livello, Some(Livello::Rosso));
    assert_eq!(voce("{cache}/com.apple.x").livello, Some(Livello::Bloccato));
    assert_eq!(voce("Progetti").livello, None, "dentro c'è anche una voce gialla");
    assert_eq!(voce("{personale}").livello, None);
}

#[test]
fn senza_posti_noti_non_si_propone_niente() {
    let b = pieno();
    let a = b.analizza();
    let vuoti = Default::default();
    assert_eq!(orbita_core::pulizia::candidati(&a, &Banco::disco(), &vuoti, regole_mac(), adesso() + 1000 * comune::GIORNO).len(), 0);
}

/// Sul computer vero, in sola lettura: niente di quello che le regole indicano è vietato dal motore.
#[test]
fn le_regole_vere_non_toccano_i_protetti() {
    use orbita_core::{Controllo, Progresso, analizza, disco_di_sistema, lavoratori, lettore_del_sistema};
    use orbita_core::pulizia::{Divieto, Motivo, Posti, Protetti, candidati, regole};
    if std::env::var_os("CI").is_none() {
        return eprintln!("saltato: legge tutta la cartella personale, si fa sulle macchine di GitHub");
    }
    let disco = disco_di_sistema().unwrap();
    let posti = Posti::del_sistema().unwrap();
    let protetti = Protetti::del_sistema(&posti);
    let mut quanti = 0;
    for radice in [Some(&posti.personale), posti.temporanei.as_ref()].into_iter().flatten() {
        let a = analizza(&disco.da_dentro(radice), lettore_del_sistema(), lavoratori(), &Controllo::default(), &Progresso::default()).unwrap().albero;
        for c in candidati(&a, &disco, &posti, regole(), adesso() + 120 * comune::GIORNO) {
            let via = disco.da_fuori(&a.via(c.nodo).unwrap());
            let esito = protetti.permette(&via, Motivo::Regola);
            // Un file può sparire o essere chiuso, ma non essere vietato.
            assert!(matches!(esito, Ok(_) | Err(Divieto::NonSiLegge(_))), "{}: {via:?} {esito:?}", regole()[c.regola].id);
            quanti += 1;
        }
    }
    println!("{quanti} voci proposte, nessuna vietata");
}

/// `cargo test --release -p orbita-core --test candidati -- --ignored --nocapture`
#[test]
#[ignore = "è una misura"]
fn mezzo_milione_di_voci() {
    use orbita_core::{Controllo, Progresso, analizza, pulizia::{Posti, candidati}};
    use orbita_platform::{Lettore, Tipo, Voce};
    use std::{io, path::Path, time::Instant};
    /// 700 progetti con node_modules, ognuno con 700 cartelle.
    struct Tanti;
    impl Lettore for Tanti {
        fn nome(&self) -> &'static str {
            "tanti"
        }
        fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
            let mut voce = |nome: &str, tipo, peso| f(Voce { nome: nome.into(), tipo, logica: peso, occupata: peso, modificata: 5, id: None, nomi: 1, solo_cloud: false, sincronizzata: false, clone: None, privata: None });
            match c.components().count() {
                2 => (0..700).for_each(|i| voce(&format!("progetto {i}"), Tipo::Cartella, 0)),
                3 => ["src", "node_modules", "dist", "target"].iter().for_each(|n| voce(n, Tipo::Cartella, 0)),
                4 if c.ends_with("node_modules") => (0..700).for_each(|i| voce(&format!("pacchetto {i}"), Tipo::Cartella, 0)),
                _ => voce("grande.bin", Tipo::File, 2 * MB),
            }
            Ok(())
        }
    }
    let radice = if cfg!(windows) { r"C:\casa" } else { "/casa" };
    let a = analizza(Path::new(radice), &Tanti, 4, &Controllo::default(), &Progresso::default()).unwrap().albero;
    let posti = Posti { personale: radice.into(), cache: Some(radice.into()), ..Default::default() };
    for _ in 0..3 {
        let inizio = Instant::now();
        let trovati = candidati(&a, &Banco::disco(), &posti, &di_sistema(Sistema::Macos), adesso());
        println!("{} voci, {} candidati in {:.0} ms", a.nodi(), trovati.len(), inizio.elapsed().as_secs_f64() * 1e3);
    }
}

#[test]
fn il_nome_dice_di_quale_cartella_si_parla() {
    let nome = |id: &str, via: &str| {
        let r = tutte_le_regole().regole.iter().find(|r| r.id == id).unwrap();
        r.titolo(&via.split('/').collect::<std::path::PathBuf>())
    };
    // Il posto è uno solo: basta il nome della regola.
    assert_eq!(nome("homebrew", "io/Library/Caches/Homebrew"), None);
    assert_eq!(nome("chrome-mac", "io/Library/Caches/Google/Chrome/Default/Cache"), None);
    // La regola vale per tante voci diverse: ognuna ha il suo.
    assert_eq!(nome("altre-cache-mac", "io/Library/Caches/com.una.app").as_deref(), Some("com.una.app"));
    assert_eq!(nome("log-mac", "io/Library/Logs/DiagnosticReports/app.ips").as_deref(), Some("app.ips"));
    // Dei progetti conta quale progetto è.
    assert_eq!(nome("node-modules", "io/Progetti/negozio/node_modules").as_deref(), Some("negozio/node_modules"));
}

#[test]
fn un_analisi_di_prima_della_pulizia_si_riconosce() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/x", 2 * MB);
    b.file("{cache}/Homebrew/piccolo", 9);
    assert!(!vista(&b, 0).senza_date());

    /// Come leggeva Orbita prima della 0.2.0: dei file piccoli non teneva la data.
    struct Prima;
    impl orbita_platform::Lettore for Prima {
        fn nome(&self) -> &'static str {
            "prima"
        }
        fn leggi(&self, c: &std::path::Path, f: &mut dyn FnMut(orbita_platform::Voce)) -> std::io::Result<()> {
            orbita_core::lettore_del_sistema().leggi(c, &mut |v| f(orbita_platform::Voce { modificata: if v.logica < MB { 0 } else { v.modificata }, ..v }))
        }
    }
    let vecchia = vista_con(&b, 0, &Prima);
    assert!(vecchia.senza_date());
}
