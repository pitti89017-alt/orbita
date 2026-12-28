//! Misura la scansione e il salvataggio. Le cartelle indicate le legge soltanto; `genera` scrive solo in una cartella vuota.
//!
//!   banco genera <cartella vuota> <quanti file>
//!   banco misura <cartella> [thread]

use orbita_bench::{Ricetta, genera};
use orbita_core::{
    Analisi, Controllo, Dettagli, Guasto, IdNodo, Indice, Luoghi, Progresso, Vista, analizza, conto, disco_di_sistema, lavoratori, lettore_del_sistema, prepara,
};
use orbita_platform::{Lettore, LettoreNormale};
use std::{path::Path, process::ExitCode, time::Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

fn main() -> ExitCode {
    let argomenti: Vec<String> = std::env::args().skip(1).collect();
    let fatto = match argomenti.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["genera", dove, quanti] => quanti
            .parse()
            .map_err(|_| "il numero di file non è valido".to_string())
            .and_then(|file| genera(Path::new(dove), Ricetta { file, seme: 42 }).map_err(|e| e.to_string()))
            .map(|a| println!("creati {} file in {} cartelle, {} hard link", a.file, a.cartelle, a.nomi_in_piu)),
        ["misura", dove] => misura(Path::new(dove), lavoratori()),
        ["misura", dove, thread] => thread.parse().map_err(|_| "il numero di thread non è valido".into()).and_then(|t| misura(Path::new(dove), t)),
        _ => Err("uso: banco genera <cartella vuota> <quanti file> | banco misura <cartella> [thread]".into()),
    };
    match fatto {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn misura(dove: &Path, thread: usize) -> Result<(), String> {
    prepara().map_err(|e| e.to_string())?;
    let veloce = lettore_del_sistema();
    let prova = |l: &dyn Lettore, giro: &str| -> Result<(), String> {
        let e = analizza(dove, l, thread, &Controllo::default(), &Progresso::default()).map_err(|e| e.to_string())?;
        let (s, t) = (e.durata.as_secs_f64(), &e.totale);
        println!(
            "{:<36} {giro:<8} {s:>7.3} s  {:>9.0} voci/s  {:>9} file  {:>8} cartelle  {:>9.2} GB occupati  {} illeggibili ({} protette)  {} nodi  {:.0} MB di memoria",
            l.nome(),
            (t.file + t.cartelle) as f64 / s,
            t.file,
            t.cartelle,
            t.occupata as f64 / 1e9,
            e.illeggibili,
            e.riservate,
            e.albero.nodi(),
            memoria_mb(),
        );
        Ok(())
    };
    println!("{} thread, {}", thread, std::env::consts::OS);
    prova(veloce, "primo")?;
    prova(veloce, "secondo")?;
    prova(&LettoreNormale, "terzo")?;
    prova(veloce, "quarto")?;
    salva_e_rileggi(dove, thread).map_err(|e| format!("{e:?}"))
}

/// Quanto costa tenere l'ultima analisi: archivio in una cartella temporanea, tolto subito dopo.
fn salva_e_rileggi(dove: &Path, thread: usize) -> Result<(), Guasto> {
    let e = analizza(dove, lettore_del_sistema(), thread, &Controllo::default(), &Progresso::default())?;
    let disco = disco_di_sistema()?;
    let conto = conto(&disco, &disco, &e.totale, Dettagli::default());
    let analisi = Analisi { quando: 0, disco, conto, albero: e.albero };
    let d = tempfile::tempdir()?;
    let archivio = d.path().join("analisi.db");
    let mut indice = Indice::apri(&archivio)?;
    let inizio = Instant::now();
    indice.salva(&analisi, &[])?;
    let salvata = inizio.elapsed();
    let inizio = Instant::now();
    indice.salva(&analisi, &[])?;
    let sostituita = inizio.elapsed();
    drop(indice);
    let inizio = Instant::now();
    let uguale = Indice::apri(&archivio)?.ultima()?.as_ref() == Some(&analisi);
    println!(
        "analisi salvata in {:.0} ms, sostituita in {:.0} ms, riletta in {:.0} ms{}, {:.1} MB, {} cartelle",
        salvata.as_secs_f64() * 1e3,
        sostituita.as_secs_f64() * 1e3,
        inizio.elapsed().as_secs_f64() * 1e3,
        if uguale { "" } else { " MA DIVERSA" },
        archivio.metadata()?.len() as f64 / 1e6,
        e.totale.cartelle,
    );
    apri_la_piu_piena(analisi);
    Ok(())
}

/// Quanto aspetta la finestra quando si apre la cartella con più voci.
fn apri_la_piu_piena(analisi: Analisi) {
    let a = &analisi.albero;
    let Some(piena) = (0..a.nodi() as u32).max_by_key(|i| a.figli(IdNodo(*i)).len()) else { return };
    let voci = a.figli(IdNodo(piena)).len();
    let inizio = Instant::now();
    let vista = Vista::nuova(analisi, &Luoghi::default());
    let pronta = inizio.elapsed();
    let inizio = Instant::now();
    let ramo = vista.ramo(piena, 1);
    println!(
        "vista pronta in {:.0} ms, cartella con {voci} voci aperta in {:.1} ms{}",
        pronta.as_secs_f64() * 1e3,
        inizio.elapsed().as_secs_f64() * 1e3,
        if ramo.is_some() { "" } else { " MA VUOTA" },
    );
}

fn memoria_mb() -> f64 {
    let (Ok(pid), Ok(mut s)) = (get_current_pid(), System::new()) else { return f64::NAN };
    s.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing().with_memory());
    s.process(pid).map_or(f64::NAN, |p| p.memory() as f64 / 1e6)
}
