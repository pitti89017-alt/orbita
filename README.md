# Orbita

App per capire cosa occupa spazio sul computer e fare pulizia senza rischi. Mac con Apple Silicon e Windows 10 e 11. Il nome è provvisorio.

Ora siamo alle **prove tecniche** (tappa 0b): l'app legge nomi e dimensioni dei file e misura velocità, memoria e fluidità. Non modifica e non cancella niente.

## Cartelle

| Dove | Cosa |
|---|---|
| `crates/platform` | Cosa vuol dire «leggere una cartella», e la lettura normale che funziona ovunque |
| `crates/platform-macos`, `crates/platform-windows` | La lettura veloce di ciascun sistema |
| `crates/core` | La scansione: in parallelo, con pausa e annulla |
| `crates/bench` | Cartelle di prova e programma `banco` per misurare la velocità |
| `app` | L'app (Tauri 2) |
| `ui` | L'interfaccia (React, TypeScript, Tailwind) |
| `design` | Le proposte grafiche; quella approvata è `tappa-0-v3` |
| `docs` | Specifica, piani e misure |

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
