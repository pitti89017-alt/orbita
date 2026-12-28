use orbita_core::{Conto, Dettagli, Disco, Riga, Ruolo, Totali, Volume, conto};

const GB: u64 = 1_000_000_000;

fn disco(capienza: u64, liberi: u64, sistema: u64, servizio: [u64; 2]) -> Disco {
    let v = |nome: &str, usati, ruolo| Volume { nome: nome.into(), punto: "/".into(), usati, ruolo };
    Disco::nuovo(
        capienza,
        liberi,
        v("Data", 0, Ruolo::Dati),
        vec![v("macOS", sistema, Ruolo::Sistema), v("VM", servizio[0], Ruolo::Servizio), v("Preboot", servizio[1], Ruolo::Servizio)],
    )
}

fn letti(occupata: u64) -> Totali {
    Totali { occupata, ..Totali::default() }
}

fn somma(c: &Conto) -> i64 {
    c.righe.iter().map(|r| r.1 as i64).sum::<i64>() + c.scarto
}

#[test]
fn la_somma_torna_sempre() {
    let mut n = 9_u64;
    let mut caso = |fino: u64| {
        n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (n >> 11) % (fino + 1)
    };
    for _ in 0..1000 {
        let capienza = caso(4000 * GB);
        let d = disco(capienza, caso(capienza), caso(20 * GB), [caso(8 * GB), caso(8 * GB)]);
        let c = conto(&d, &d, &letti(caso(capienza)), Dettagli::default());
        assert_eq!(somma(&c), d.usati() as i64);
        assert_eq!(c.usati, d.usati());
    }
}

#[test]
fn ogni_volume_sta_nella_sua_riga() {
    let d = disco(500 * GB, 200 * GB, 15 * GB, [4 * GB, 6 * GB]);
    let c = conto(&d, &d, &letti(250 * GB), Dettagli::default());
    assert_eq!(c.righe, [(Riga::File, 250 * GB), (Riga::Sistema, 15 * GB), (Riga::Servizio, 10 * GB)]);
    assert_eq!((c.scarto, c.non_spiegato(), c.di_troppo()), (25 * GB as i64, 25 * GB, 0));
}

#[test]
fn senza_altri_volumi_c_e_solo_la_riga_dei_file() {
    let solo = Volume { nome: "C:\\".into(), punto: "C:\\".into(), usati: 60 * GB, ruolo: Ruolo::Dati };
    let d = Disco::nuovo(100 * GB, 40 * GB, solo, vec![]);
    assert_eq!(conto(&d, &d, &letti(50 * GB), Dettagli::default()).righe, [(Riga::File, 50 * GB)]);
}

#[test]
fn uno_scarto_negativo_non_diventa_una_barra() {
    let d = disco(500 * GB, 300 * GB, 15 * GB, [0, 0]);
    let c = conto(&d, &d, &letti(195 * GB), Dettagli::default());
    assert_eq!((c.scarto, c.non_spiegato(), c.di_troppo()), (-10 * GB as i64, 0, 10 * GB));
}

#[test]
fn il_disco_cambiato_si_dice() {
    let (prima, dopo) = (disco(500 * GB, 300 * GB, 0, [0, 0]), disco(500 * GB, 297 * GB, 0, [0, 0]));
    let c = conto(&prima, &dopo, &letti(200 * GB), Dettagli { istantanee: Some(3), liberabili: Some(12 * GB) });
    assert_eq!((c.usati, c.cambiato), (203 * GB, 3 * GB as i64));
    assert_eq!(conto(&dopo, &prima, &letti(200 * GB), Dettagli::default()).cambiato, -3 * GB as i64);
    assert_eq!((c.dettagli.istantanee, c.dettagli.liberabili), (Some(3), Some(12 * GB)));
}
