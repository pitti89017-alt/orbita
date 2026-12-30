# Il sito di Orbita

Next.js, TypeScript, Tailwind e three.js. Le scelte di grafica sono in [DESIGN.md](DESIGN.md).

```bash
cd sito && npm ci --ignore-scripts && npm run dev
```

| Comando | Cosa fa |
|---|---|
| `npm test`, `npm run tipi`, `npm run build` | I controlli, gli stessi di GitHub |
| `npm run mappa` | Riprende da `ui/` la mappa dell'app. Va rifatto quando la mappa cambia |
| `node strumenti/foto.mjs http://localhost:3000` | Rifà le immagini di riserva del disco. Va rifatto quando cambia l'aspetto della scena |

## Il download

I pulsanti portano a `/scarica/mac` e `/scarica/windows`. Il server del sito legge `latest.json`, lo stesso file da cui l'app sa se c'è un aggiornamento, controlla che il file ci sia e ci manda il browser. La risposta vale 5 minuti: una versione nuova compare da sola. Se qualcosa non torna si finisce sulla pagina delle versioni di GitHub. Prima del clic il browser di chi visita non contatta GitHub.

## Prima di pubblicare

- `ORBITA_NOME` e `ORBITA_CONTATTO`, nelle impostazioni di Vercel, dicono chi risponde del sito: finiscono nella pagina sulla privacy e non nel repository. Finché mancano, la pubblicazione vera si ferma con un errore.
- Su Vercel la cartella del progetto è `sito`.
- Quando l'app sarà certificata da Apple o firmata per Windows vanno cambiati gli avvisi in `src/app/page.tsx`.
