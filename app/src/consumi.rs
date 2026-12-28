//! Quanta memoria e quanto processore usa l'app, compresi i processi che il sistema apre per disegnare la finestra.

use orbita_core::{Filo, fili, uso};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    thread,
    time::Duration,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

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

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Consumi {
    /// Byte del solo programma.
    pub programma: u64,
    /// Byte del programma più i processi della finestra.
    pub totale: u64,
    pub processi: usize,
    /// Percentuale di un nucleo, media nel periodo misurato.
    pub cpu: f64,
    /// La parte del solo programma.
    pub cpu_programma: f64,
    /// Su macOS i processi della finestra non dichiarano a chi appartengono: si riconoscono da nome e ora di nascita.
    pub stima: bool,
    /// Quante volte al secondo il programma si è svegliato, dove il sistema lo dice.
    pub risvegli: Option<f64>,
    /// Le parti del programma che hanno lavorato, dalla più occupata, in percentuale di un nucleo.
    pub fili: Vec<(String, f64)>,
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
    let foto = || (uso(io).map(|u| u.risvegli), fili());
    let (mut prima, mut dopo) = Default::default();
    let mut c = misura_con(io, quanto, |quali| guarda(&mut s, quali), || {
        prima = foto();
        thread::sleep(quanto);
        dopo = foto();
    })?;
    c.risvegli = prima.0.zip(dopo.0).map(|(p, d)| d.saturating_sub(p) as f64 / quanto.as_secs_f64());
    c.fili = chi_lavora(&prima.1, &dopo.1, quanto);
    Ok(c)
}

/// Le quattro parti del programma più occupate tra `prima` e `dopo`. Quelle con lo stesso nome si sommano.
fn chi_lavora(prima: &[Filo], dopo: &[Filo], quanto: Duration) -> Vec<(String, f64)> {
    let mut per_nome: HashMap<&str, Duration> = HashMap::new();
    for f in dopo {
        let gia = prima.iter().find(|p| p.id == f.id).map_or(Duration::ZERO, |p| p.usato);
        *per_nome.entry(&f.nome).or_default() += f.usato.saturating_sub(gia);
    }
    let percento = |t: Duration| t.as_secs_f64() / quanto.as_secs_f64() * 100.0;
    let mut chi: Vec<_> = per_nome.into_iter().map(|(nome, t)| (nome.to_string(), percento(t))).filter(|(_, p)| *p >= 0.05).collect();
    chi.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    chi.truncate(4);
    chi
}

/// La differenza tra prima e dopo l'attesa dice quanto processore è stato usato.
///
/// `guarda` legge tutti i processi, oppure solo quelli indicati.
fn misura_con(io: u32, quanto: Duration, mut guarda: impl FnMut(Option<&[u32]>) -> Vec<Processo>, aspetta: impl FnOnce()) -> Result<Consumi, String> {
    // Leggere tutti i processi del computer lo fa Orbita stessa, e costa: resta fuori dal periodo misurato.
    let noti: Vec<u32> = nostri(&guarda(None), io).iter().map(|p| p.pid).collect();
    let prima = guarda(Some(&noti));
    aspetta();
    let dopo = guarda(Some(&noti));
    let tutti = guarda(None);
    let miei = nostri(&tutti, io);
    let cpu = |elenco: &[Processo], pid: u32| elenco.iter().find(|p| p.pid == pid).map(|p| p.cpu);
    // Un processo nato nel frattempo non è tra quelli noti: tutto quello che ha usato è del periodo.
    let usati = |p: &Processo| cpu(&dopo, p.pid).unwrap_or(p.cpu).saturating_sub(cpu(&prima, p.pid).unwrap_or(0));
    let percento = |ms: u64| ms as f64 / quanto.as_millis().max(1) as f64 * 100.0;
    let programma = miei.iter().find(|p| p.pid == io).ok_or("processo non trovato")?;
    Ok(Consumi {
        programma: programma.memoria,
        totale: miei.iter().map(|p| p.memoria).sum(),
        processi: miei.len(),
        cpu: percento(miei.iter().map(|p| usati(p)).sum()),
        cpu_programma: percento(usati(programma)),
        stima: cfg!(target_os = "macos"),
        risvegli: None,
        fili: Vec::new(),
    })
}

fn guarda(s: &mut System, quali: Option<&[u32]>) -> Vec<Processo> {
    let pid: Vec<Pid> = quali.unwrap_or_default().iter().map(|p| Pid::from_u32(*p)).collect();
    let da_leggere = if quali.is_some() { ProcessesToUpdate::Some(&pid) } else { ProcessesToUpdate::All };
    s.refresh_processes_specifics(da_leggere, true, ProcessRefreshKind::nothing().with_memory().with_cpu());
    s.processes()
        .iter()
        .filter(|(pid, p)| p.thread_kind().is_none() && quali.is_none_or(|q| q.contains(&pid.as_u32())))
        .map(|(pid, p)| Processo {
            pid: pid.as_u32(),
            padre: p.parent().map(|q| q.as_u32()),
            nome: p.name().to_string_lossy().into_owned(),
            nato: p.start_time(),
            memoria: uso(pid.as_u32()).map_or_else(|| p.memory(), |u| u.memoria),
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
            p(10, 1, "Orbita", 8),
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
    fn il_costo_di_misurare_non_si_conta() {
        use std::cell::Cell;
        // Il programma (10) usa 7 ms e un figlio (20), nato nel frattempo, 3 ms: 1% di un secondo.
        // Leggere tutti i processi costa al programma altri 50 ms, a metà dei quali legge sé stesso.
        let (cpu, figlio) = (Cell::new(1000), Cell::new(false));
        let guarda = |quali: Option<&[u32]>| {
            let costo = if quali.is_none() { 25 } else { 0 };
            cpu.set(cpu.get() + costo);
            let mut tutti = vec![Processo { cpu: cpu.get(), ..p(10, 1, "orbita", 8) }];
            if figlio.get() {
                tutti.push(Processo { cpu: 3, ..p(20, 10, "figlio", 9) });
            }
            cpu.set(cpu.get() + costo);
            tutti.retain(|p| quali.is_none_or(|q| q.contains(&p.pid)));
            tutti
        };
        let c = misura_con(10, Duration::from_secs(1), guarda, || {
            cpu.set(cpu.get() + 7);
            figlio.set(true);
        })
        .unwrap();
        assert!((c.cpu - 1.0).abs() < 1e-9 && (c.cpu_programma - 0.7).abs() < 1e-9, "{c:?}");
        assert_eq!((c.processi, c.totale), (2, 2));
    }

    #[test]
    fn dice_quali_parti_del_programma_lavorano() {
        let filo = |id, nome: &str, ms| Filo { id, nome: nome.into(), usato: Duration::from_millis(ms) };
        let prima = [filo(1, "principale", 500), filo(2, "tokio", 90), filo(3, "fermo", 40), filo(9, "finito", 70)];
        // Il 4 è nato nel frattempo, e il 9 non c'è più. Due con lo stesso nome si sommano.
        let dopo = [filo(1, "principale", 512), filo(2, "tokio", 110), filo(3, "fermo", 40), filo(4, "tokio", 5)];
        assert_eq!(chi_lavora(&prima, &dopo, Duration::from_secs(1)), [("tokio".to_string(), 2.5), ("principale".to_string(), 1.2)]);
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
