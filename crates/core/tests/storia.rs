//! Cosa è cresciuto: il confronto fra le cartelle di due analisi.

use orbita_core::{Cambio, Cartella, SOGLIA, cambiamenti};

const MB: u64 = 1_000_000;
const GB: u64 = 1_000 * MB;

/// Le cartelle di un'analisi da un elenco di percorsi e pesi, in MB. La radice è "". Quelle in `chiuse` non si sono lette.
fn analisi(cartelle: &[(&str, u64)], chiuse: &[&str]) -> Vec<Cartella> {
    let dentro = |dove: &str, x: &str| dove.is_empty() || x == dove || x.starts_with(&format!("{dove}/"));
    cartelle
        .iter()
        .map(|(via, peso)| {
            let (sopra, nome) = via.rsplit_once('/').unwrap_or(("", via));
            let su = (!via.is_empty()).then(|| cartelle.iter().position(|c| c.0 == sopra).expect("la cartella sopra viene prima") as u32);
            Cartella { su, nome: nome.into(), peso: peso * MB, chiuse: chiuse.iter().filter(|c| dentro(via, c)).count() as u32, letta: !chiuse.contains(via) }
        })
        .collect()
}

/// «via +MB», con «…» davanti al resto di una cartella che ha già altre righe dentro.
fn detto(c: &[Cambio]) -> Vec<String> {
    c.iter()
        .map(|c| {
            let via: Vec<_> = c.via.iter().map(|n| n.to_string_lossy()).collect();
            format!("{}{} {:+}", if c.resto { "…" } else { "" }, via.join("/"), c.delta / MB as i64)
        })
        .collect()
}

fn fra(prima: &[(&str, u64)], dopo: &[(&str, u64)]) -> Vec<String> {
    detto(&cambiamenti(&analisi(prima, &[]), &analisi(dopo, &[])))
}

#[test]
fn vince_la_cartella_piu_in_fondo() {
    let prima = [("", 20_000), ("Download", 5_000), ("Download/Film", 3_000)];
    let dopo = [("", 32_000), ("Download", 17_000), ("Download/Film", 15_000)];
    assert_eq!(fra(&prima, &dopo), ["Download/Film +12000"]);
    let tutto = cambiamenti(&analisi(&prima, &[]), &analisi(&dopo, &[]));
    assert_eq!((tutto[0].peso, tutto[0].resto), (15 * GB, false));
}

#[test]
fn di_chi_contiene_si_dice_solo_il_resto() {
    let prima = [("", 20_000), ("Download", 5_000), ("Download/Film", 3_000)];
    let dopo = [("", 40_000), ("Download", 25_000), ("Download/Film", 15_000)];
    assert_eq!(fra(&prima, &dopo), ["Download/Film +12000", "…Download +8000"]);
}

#[test]
fn la_crescita_sparsa_si_attribuisce_a_chi_la_contiene() {
    let nomi: Vec<String> = (0..300).map(|i| format!("Progetti/p{i}")).collect();
    let fatta = |ognuna: u64| {
        let mut v = vec![("", 300 * ognuna), ("Progetti", 300 * ognuna)];
        v.extend(nomi.iter().map(|n| (n.as_str(), ognuna)));
        v
    };
    assert_eq!(fra(&fatta(30), &fatta(35)), ["Progetti +1500"]);
}

#[test]
fn uno_spostamento_si_vede_da_tutte_e_due_le_parti() {
    let prima = [("", 14_000), ("A", 13_000), ("A/Film", 12_000), ("B", 1_000)];
    let dopo = [("", 14_000), ("A", 1_000), ("B", 13_000), ("B/Film", 12_000)];
    assert_eq!(fra(&prima, &dopo), ["A/Film -12000", "B/Film +12000"]);
}

#[test]
fn sotto_i_200_mb_non_si_dice() {
    assert_eq!(SOGLIA, 200 * MB);
    assert_eq!(fra(&[("", 1_000), ("A", 500)], &[("", 1_199), ("A", 699)]), Vec::<String>::new());
    assert_eq!(fra(&[("", 1_000), ("A", 500)], &[("", 1_200), ("A", 700)]), ["A +200"]);
    assert_eq!(fra(&[("", 1_000), ("A", 500)], &[("", 800), ("A", 300)]), ["A -200"]);
}

#[test]
fn una_cartella_nuova_o_sparita_conta_per_intero() {
    let prima = [("", 6_000), ("Vecchio", 5_000)];
    let dopo = [("", 11_000), ("Film", 10_000), ("Film/Marvel", 9_000)];
    assert_eq!(fra(&prima, &dopo), ["Film +10000", "Vecchio -5000"]);
}

#[test]
fn se_cambia_quello_che_si_puo_leggere_non_si_confronta() {
    // Si dà l’Accesso completo al disco fra un’analisi e l’altra: Mail si apre, ma sul disco non è cambiato niente.
    let chiusa = [("", 2_000), ("Library", 1_000), ("Library/Mail", 0), ("Download", 1_000)];
    let aperta = [("", 22_000), ("Library", 9_000), ("Library/Mail", 8_000), ("Library/Mail/V10", 8_000), ("Download", 13_000)];
    let dato = cambiamenti(&analisi(&chiusa, &["Library/Mail"]), &analisi(&aperta, &[]));
    assert_eq!(detto(&dato), ["Download +12000"], "il resto del disco si confronta lo stesso");
    // E quando si toglie.
    let tolto = cambiamenti(&analisi(&aperta, &[]), &analisi(&chiusa, &["Library/Mail"]));
    assert_eq!(detto(&tolto), ["Download -12000"]);
    // Se resta chiusa in tutte e due, sopra di lei si confronta come sempre.
    let piu = [("", 7_000), ("Library", 6_000), ("Library/Mail", 0), ("Download", 1_000)];
    let ferma = cambiamenti(&analisi(&chiusa, &["Library/Mail"]), &analisi(&piu, &["Library/Mail"]));
    assert_eq!(detto(&ferma), ["Library +5000"]);
    // Una si apre e un'altra si chiude: il conto delle chiuse resta uguale, ma nessuna delle due è cresciuta.
    let una = [("", 5_000), ("X", 5_000), ("X/a", 0), ("X/b", 5_000)];
    let altra = [("", 5_000), ("X", 5_000), ("X/a", 5_000), ("X/b", 0)];
    assert_eq!(detto(&cambiamenti(&analisi(&una, &["X/a"]), &analisi(&altra, &["X/b"]))), Vec::<String>::new());
}

#[test]
fn senza_cartelle_non_c_e_niente_da_dire() {
    let a = analisi(&[("", 5_000)], &[]);
    assert_eq!((cambiamenti(&[], &a), cambiamenti(&a, &[])), (Vec::new(), Vec::new()));
}
