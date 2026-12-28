# Orbita

App per capire cosa occupa spazio sul computer e fare pulizia senza rischi. Mac con Apple Silicon e Windows 10 e 11. Il nome è provvisorio.

Ora siamo alla **tappa 1, consegna 1b**: l'app legge nomi e dimensioni dei file di tutto il disco di sistema, mostra dove va lo spazio in una mappa ad anelli o a rettangoli, dice quanto non si riesce a spiegare e ricorda l'ultima analisi. Non modifica e non cancella niente. La pulizia arriva con la tappa 2.

## Cartelle

| Dove | Cosa |
|---|---|
| `crates/platform` | Cosa vuol dire «leggere una cartella», e la lettura normale che funziona ovunque |
| `crates/platform-macos`, `crates/platform-windows` | La lettura veloce di ciascun sistema, i volumi del disco e le cartelle note |
| `crates/core` | L'analisi: lettura in parallelo, albero delle cartelle, conto dello spazio, archivio dell'ultima analisi |
| `crates/bench` | Cartelle di prova e programma `banco` per misurare velocità, memoria e salvataggio |
| `app` | L'app (Tauri 2) |
| `ui` | L'interfaccia (React, TypeScript, Tailwind) |
| `design` | Le proposte grafiche; quella approvata è `tappa-0-v3` |
| `docs` | Specifica, piani e misure |

## Cosa scrive sul computer

Solo la sua cartella dati, leggibile dal solo utente. Dentro c'è `analisi.db`: nomi, dimensioni e date dell'ultima analisi e una riga di storico per ogni analisi fatta. Non esce mai dal computer.

| Sistema | Cartella |
|---|---|
| Mac | `~/Library/Application Support/com.orbita.desktop` |
| Windows | `%LOCALAPPDATA%\com.orbita.desktop` |

## Comandi

```bash
cd ui && npm ci && npm test
```

```bash
cargo test --workspace
```

```bash
ui/node_modules/.bin/tauri dev
```

```bash
cargo run --release -p orbita-bench -- misura ~
```
