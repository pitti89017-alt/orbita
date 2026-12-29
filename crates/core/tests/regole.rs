//! Le regole vere, quelle compilate dentro l'app.

use orbita_core::pulizia::{Livello, Sistema, leggi_regole, regole, tutte_le_regole};
use std::collections::HashSet;

#[test]
fn ogni_regola_e_completa() {
    let lette = tutte_le_regole();
    assert_eq!(lette.rotte, Vec::<String>::new());
    assert!(lette.regole.len() >= 15, "{} soltanto", lette.regole.len());
    let mut id = HashSet::new();
    for r in &lette.regole {
        let dove = &r.id;
        assert!(id.insert(&r.id), "{dove}: due regole con lo stesso nome interno");
        assert!(r.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{dove}");
        assert!(r.versione >= 1, "{dove}");
        for testo in [&r.nome, &r.chi, &r.se_tolgo] {
            assert!(!testo.trim().is_empty() && testo.trim() == testo, "{dove}: «{testo}»");
        }
        assert!(r.se_tolgo.ends_with('.'), "{dove}: «{}»", r.se_tolgo);
        assert!(r.fonte.starts_with("https://"), "{dove}: serve la pagina da cui viene");
        // Chi chiede di guardare prima dice perché.
        assert!(r.dubbio.as_ref().is_none_or(|d| d.ends_with('.') && d.trim() == d), "{dove}: {:?}", r.dubbio);
        assert!(r.salvo_accanto.is_empty() || r.dubbio.is_some(), "{dove}");
        // Un posto preciso oppure una cartella da cercare nei progetti, mai tutti e due.
        assert!(r.dove.is_empty() != r.ovunque.is_none(), "{dove}");
        assert!(matches!(r.livello, Livello::Verde | Livello::Giallo), "{dove}");
        // Quello che si cerca dappertutto si sceglie a mano, e solo se accanto c'è la prova che è un progetto fermo.
        if r.ovunque.is_some() {
            assert_eq!(r.livello, Livello::Giallo, "{dove}");
            assert!(r.accanto.is_some() || r.dentro.is_some(), "{dove}");
            assert!(r.fermo_da_giorni >= Some(90), "{dove}");
        }
        assert!(!r.generica || r.livello == Livello::Giallo, "{dove}: una regola generica non sa cosa trova");
        for via in &r.dove {
            let (base, resto) = via.split_once('}').unwrap_or_else(|| panic!("{dove}: {via}"));
            assert!(["{personale", "{cache", "{log", "{temporanei", "{locale"].contains(&base), "{dove}: {via}");
            assert!(resto.len() > 1 && resto.starts_with('/') && !resto.ends_with('/'), "{dove}: {via} è una cartella intera");
            assert!(!resto.contains("..") && !resto.contains('\\') && !resto.contains("//"), "{dove}: {via}");
            assert!(resto[1..].split('/').all(|p| p == "*" || !p.contains('*')), "{dove}: {via}: «*» vale per un nome intero");
        }
    }
}

#[test]
fn su_ogni_sistema_ci_sono_solo_le_sue() {
    let qui = if cfg!(target_os = "macos") { Some(Sistema::Macos) } else if cfg!(windows) { Some(Sistema::Windows) } else { None };
    assert!(regole().iter().all(|r| r.sistema == Sistema::Tutti || Some(r.sistema) == qui));
    let di = |s| tutte_le_regole().regole.iter().filter(|r| r.sistema == s).count();
    assert_eq!(regole().len(), di(Sistema::Tutti) + qui.map_or(0, di));
}

const BUONA: &str = r#"
[[regola]]
id = "buona"
versione = 1
sistema = "tutti"
livello = "verde"
nome = "Buona"
chi = "Prova"
dove = ["{cache}/prova"]
se_tolgo = "Niente."
fonte = "https://example.com"
"#;

#[test]
fn una_regola_rotta_non_ferma_le_altre_e_si_dice() {
    let rotte = [
        ("senza campi", "[[regola]]\nid = \"rotta\"".to_string()),
        ("rossa", BUONA.replace("\"verde\"", "\"rosso\"").replace("\"buona\"", "\"rotta\"")),
        ("bloccata", BUONA.replace("\"verde\"", "\"bloccato\"").replace("\"buona\"", "\"rotta\"")),
        ("campo sbagliato", BUONA.replace("versione = 1", "versione = 1\nfermo_da = 3").replace("\"buona\"", "\"rotta\"")),
        ("posto inventato", BUONA.replace("{cache}/prova", "{documenti}/prova").replace("\"buona\"", "\"rotta\"")),
        ("posto intero", BUONA.replace("{cache}/prova", "{cache}").replace("\"buona\"", "\"rotta\"")),
        ("giro", BUONA.replace("{cache}/prova", "{cache}/../Documents").replace("\"buona\"", "\"rotta\"")),
        ("percorso a mano", BUONA.replace("{cache}/prova", "/Users").replace("\"buona\"", "\"rotta\"")),
        ("senza posto", BUONA.replace("[\"{cache}/prova\"]", "[]").replace("\"buona\"", "\"rotta\"")),
    ];
    for (come, rotta) in &rotte {
        let lette = leggi_regole(&[("prova.toml", &format!("{rotta}\n{BUONA}"))]);
        assert_eq!(lette.regole.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["buona"], "{come}");
        assert_eq!(lette.rotte.len(), 1, "{come}: {:?}", lette.rotte);
        assert!(lette.rotte[0].contains("prova.toml") && lette.rotte[0].contains("rotta"), "{come}: {:?}", lette.rotte);
    }
    // Un file che non si capisce proprio non porta via gli altri.
    let lette = leggi_regole(&[("a.toml", "[[regola"), ("b.toml", BUONA)]);
    assert_eq!((lette.regole.len(), lette.rotte.len()), (1, 1));
    assert!(lette.rotte[0].contains("a.toml"));
}
