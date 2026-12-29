# Orbita

App per capire cosa occupa spazio sul computer e fare pulizia senza rischi. Mac con Apple Silicon e Windows 10 e 11. Il nome è provvisorio.

Ora siamo alla **tappa 2, consegna 2a**: oltre a leggere il disco e mostrare dove va lo spazio, l'app dice cosa si potrebbe togliere. Ogni voce ha chi l'ha creata, quanto pesa, cosa succede se la togli e se si recupera. Dalla 0.2.1 Orbita dà anche un consiglio, «Toglilo», «Tienilo» o «Guardaci prima», con il motivo; a scegliere resta chi usa il computer. L'anteprima riguarda il disco e mostra cosa andrebbe nel Cestino. È una **modalità prova**: in questa versione non c'è codice che sposta o cancella file. Lo spostamento nel Cestino arriva con la consegna 2b.

## Cartelle

| Dove | Cosa |
|---|---|
| `crates/platform` | Cosa vuol dire «leggere una cartella», e la lettura normale che funziona ovunque |
| `crates/platform-macos`, `crates/platform-windows` | La lettura veloce di ciascun sistema, i volumi del disco e le cartelle note |
| `crates/core` | L'analisi: lettura in parallelo, albero delle cartelle, conto dello spazio, archivio dell'ultima analisi |
| `regole` | Le regole della pulizia, in file leggibili: percorsi, fonte, cosa succede se si toglie, quando va guardato prima |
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
