//! Meglio toglierlo o tenerlo? Sul computer di prova, con le regole vere.

mod comune;

use comune::{Banco, MB, vista};
use orbita_core::pulizia::{Consiglio, Cosa, Perche, Sistema, consiglia};
use std::collections::BTreeMap;

/// Cosa si consiglia per ogni voce, fra `tra` giorni. Ci sono solo le app `ci_sono`.
fn consigli(b: &Banco, tra: i64, ci_sono: &[&str]) -> BTreeMap<String, (Cosa, Perche)> {
    let v = vista(b, tra);
    let installata = |chi: &str| Some(ci_sono.contains(&chi));
    let nome = |n| b.nome(&v.analisi().disco.da_fuori(&v.analisi().albero.via(n).unwrap()));
    v.candidati().iter().map(|c| {
        let Consiglio { cosa, perche } = consiglia(&v, c, &installata);
        (nome(c.nodo).rsplit('/').take(2).collect::<Vec<_>>().join(" in "), (cosa, perche))
    }).collect()
}

#[test]
fn una_cache_di_un_app_si_toglie_se_e_ferma_o_se_l_app_non_c_e_piu() {
    let b = Banco::nuovo(Sistema::Macos);
    for c in ["com.usata.app", "com.sparita.app", "com.usata.app.ShipIt", "Senza nome interno"] {
        b.file(&format!("{{cache}}/{c}/x"), 2 * MB);
    }
    let prova = |tra| consigli(&b, tra, &["com.usata.app"]);
    let di = |c: &str| format!("{c} in Caches");

    let oggi = prova(0);
    assert_eq!(oggi.len(), 4);
    assert!(oggi.values().all(|c| *c == (Cosa::Tieni, Perche::Usato)), "{oggi:?}");

    let dopo = prova(45);
    assert_eq!(dopo[&di("com.sparita.app")], (Cosa::Togli, Perche::SenzaApp));
    // Il pezzo che aggiorna un'app è di quell'app, e di un nome qualunque non si può dire che l'app manchi.
    for c in ["com.usata.app", "com.usata.app.ShipIt", "Senza nome interno"] {
        assert_eq!(dopo[&di(c)], (Cosa::Tieni, Perche::Usato), "{c}");
    }

    let tardi = prova(120);
    assert_eq!(tardi[&di("com.sparita.app")], (Cosa::Togli, Perche::SenzaApp));
    assert_eq!(tardi[&di("com.usata.app")], (Cosa::Togli, Perche::Fermo));
    assert_eq!(tardi[&di("Senza nome interno")], (Cosa::Togli, Perche::Fermo));
}

#[test]
fn quello_che_si_ricrea_da_solo_si_toglie_se_ne_vale_la_pena() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/x", 3 * MB);
    b.file("{personale}/.npm/_cacache/x", 101 * MB);
    assert_eq!(consigli(&b, 0, &[]), [("Homebrew in Caches".into(), (Cosa::Tieni, Perche::PesaPoco)), ("_cacache in .npm".into(), (Cosa::Togli, Perche::SiRicrea))].into());
    assert!(consigli(&b, 10, &[]).values().all(|c| *c == (Cosa::Togli, Perche::SiRicrea)));
}

#[test]
fn un_progetto_fermo_si_toglie_solo_se_poi_si_rifa_uguale() {
    let b = Banco::nuovo(Sistema::Macos);
    for (progetto, versioni) in [("sito", Some("package-lock.json")), ("negozio", Some("pnpm-lock.yaml")), ("vecchio", None)] {
        b.file(&format!("Progetti/{progetto}/package.json"), 5);
        b.file(&format!("Progetti/{progetto}/node_modules/a/x"), 2 * MB);
        if let Some(f) = versioni {
            b.file(&format!("Progetti/{progetto}/{f}"), 5);
        }
    }
    b.file("Progetti/sito/dist/x", 2 * MB);
    b.file("Progetti/sito/.next/x", 2 * MB);
    let c = consigli(&b, 120, &[]);
    assert_eq!(c["node_modules in sito"], (Cosa::Togli, Perche::Fermo));
    assert_eq!(c["node_modules in negozio"], (Cosa::Togli, Perche::Fermo));
    assert_eq!(c["node_modules in vecchio"], (Cosa::Guarda, Perche::Dubbio), "senza le versioni esatte i pacchetti possono cambiare");
    assert_eq!(c["dist in sito"], (Cosa::Guarda, Perche::Dubbio), "può esserci qualcosa di fatto a mano");
    assert_eq!(c[".next in sito"], (Cosa::Togli, Perche::Fermo));
}

#[test]
fn se_il_sistema_non_dice_quali_app_ci_sono_conta_solo_da_quanto_e_ferma() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/com.una.app/x", 2 * MB);
    for (tra, atteso) in [(45, (Cosa::Tieni, Perche::Usato)), (120, (Cosa::Togli, Perche::Fermo))] {
        let v = vista(&b, tra);
        let c = consiglia(&v, &v.candidati()[0], &|_| None);
        assert_eq!((c.cosa, c.perche), atteso, "{tra}");
        assert_eq!(v.candidati()[0].fermo, Some(tra as u32));
    }
}
