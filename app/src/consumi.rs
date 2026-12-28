//! Quanta memoria e quanto processore usa l'app, compresi i processi che il sistema apre per disegnare la finestra.

use serde::Serialize;
use std::{collections::HashSet, thread, time::Duration};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

struct Processo {
    pid: u32,
    padre: Option<u32>,
    nome: String,
    /// Secondi dal 1970.
    nato: u64,
    memoria: u64,
    /// Millisecondi di processore usati finora.
    cpu: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Consumi {
    /// Byte del solo programma.
    pub programma: u64,
    /// Byte del programma più i processi della finestra.
    pub totale: u64,
    pub processi: usize,
    /// Percentuale di un nucleo, media nel periodo misurato.
    pub cpu: f64,
    /// Su macOS i processi della finestra non dichiarano a chi appartengono: si riconoscono da nome e ora di nascita.
    pub stima: bool,
}

/// I processi dell'app: il programma, i suoi discendenti e, su macOS, quelli di WebKit nati dopo di lui.
fn nostri(tutti: &[Processo], io: u32) -> Vec<&Processo> {
    let nato = tutti.iter().find(|p| p.pid == io).map_or(u64::MAX, |p| p.nato);
    let webkit_nuovo = |p: &Processo| p.nome.starts_with("com.apple.WebKit.") && p.nato >= nato;
    let mut presi: HashSet<u32> = tutti.iter().filter(|p| p.pid == io || webkit_nuovo(p)).map(|p| p.pid).collect();
    // Si ripete finché si trovano altri figli: l'elenco può essere in qualunque ordine.
    loop {
        let prima = presi.len();
        presi.extend(tutti.iter().filter(|p| p.padre.is_some_and(|q| presi.contains(&q))).map(|p| p.pid).collect::<Vec<_>>());
        if presi.len() == prima {
            return tutti.iter().filter(|p| presi.contains(&p.pid)).collect();
        }
    }
}

/// Guarda i processi, aspetta `quanto`, li riguarda: la differenza dice quanto processore hanno usato.
pub fn misura(quanto: Duration) -> Result<Consumi, String> {
    let io = get_current_pid().map_err(|e| e.to_string())?.as_u32();
    let mut s = System::new().map_err(|e| e.to_string())?;
    let prima = guarda(&mut s);
    thread::sleep(quanto);
    let dopo = guarda(&mut s);
    let miei = nostri(&dopo, io);
    let usati: u64 = miei
        .iter()
        .map(|p| p.cpu.saturating_sub(prima.iter().find(|q| q.pid == p.pid).map_or(0, |q| q.cpu)))
        .sum();
    Ok(Consumi {
        programma: miei.iter().find(|p| p.pid == io).ok_or("processo non trovato")?.memoria,
        totale: miei.iter().map(|p| p.memoria).sum(),
        processi: miei.len(),
        cpu: usati as f64 / quanto.as_millis().max(1) as f64 * 100.0,
        stima: cfg!(target_os = "macos"),
    })
}

fn guarda(s: &mut System) -> Vec<Processo> {
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_memory().with_cpu());
    s.processes()
        .iter()
        .filter(|(_, p)| p.thread_kind().is_none())
        .map(|(pid, p)| Processo {
            pid: pid.as_u32(),
            padre: p.parent().map(|q| q.as_u32()),
            nome: p.name().to_string_lossy().into_owned(),
            nato: p.start_time(),
            memoria: p.memory(),
            cpu: p.accumulated_cpu_time(),
        })
        .collect()
}

#[cfg(test)]
mod prove {
    use super::*;

    fn p(pid: u32, padre: u32, nome: &str, nato: u64) -> Processo {
        Processo { pid, padre: Some(padre), nome: nome.into(), nato, memoria: 1, cpu: 0 }
    }
    fn pid(tutti: &[Processo], io: u32) -> Vec<u32> {
        let mut v: Vec<u32> = nostri(tutti, io).iter().map(|p| p.pid).collect();
        v.sort();
        v
    }

    #[test]
    fn conta_figli_e_nipoti_in_qualunque_ordine() {
        let tutti = [p(30, 20, "msedgewebview2.exe", 9), p(20, 10, "msedgewebview2.exe", 9), p(10, 1, "orbita", 8), p(40, 1, "altro", 9)];
        assert_eq!(pid(&tutti, 10), [10, 20, 30]);
    }

    #[test]
    fn su_mac_prende_solo_i_webkit_nati_dopo_l_app() {
        let tutti = [
            p(5, 1, "com.apple.WebKit.WebContent", 3),
            p(10, 1, "Orbita Prove", 8),
            p(11, 1, "com.apple.WebKit.WebContent", 8),
            p(12, 1, "com.apple.WebKit.GPU", 9),
        ];
        assert_eq!(pid(&tutti, 10), [10, 11, 12]);
    }

    #[test]
    fn un_padre_circolare_non_blocca_il_conto() {
        assert_eq!(pid(&[p(10, 11, "orbita", 1), p(11, 10, "figlio", 1)], 10), [10, 11]);
    }

    #[test]
    fn misura_davvero_questo_processo() {
        let c = misura(Duration::from_millis(50)).unwrap();
        assert!(c.programma > 100_000 && c.totale >= c.programma && c.processi >= 1 && c.cpu >= 0.0, "{c:?}");
    }

    /// Diagnosi: in un programma che non fa niente, tutto il processore letto è della misura stessa.
    #[test]
    #[ignore = "dura dieci secondi"]
    fn quanto_costa_misurare() {
        let c = misura(Duration::from_secs(10)).unwrap();
        println!("COSTO DELLA MISURA: {:.2}% ({} processi nostri)", c.cpu, c.processi);
    }
}
