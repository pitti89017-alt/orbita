# Misure della tappa 1

Solo numeri misurati davvero. Quello che manca resta vuoto.

## Computer dell'utente

MacBook con Apple M2, 8 nuclei, 8 GB di memoria. Da fare con la consegna 1a, prima senza e poi con l'Accesso completo al disco.

| Misura | Obiettivo | Senza permesso | Con il permesso |
|---|---|---|---|
| Spazio non spiegato | con il permesso, sotto il 5% dello spazio usato | | |
| Cartelle protette da macOS | nessuno | | |
| Durata dell'analisi di tutto il disco | nessuno | | |
| Avvio con l'analisi salvata | 1 s | | |

## Quanto spazio resta senza spiegazione

Macchine virtuali di GitHub, disco di sistema intero.

| Sistema | File e cartelle | Spazio usato | Non spiegato |
|---|---|---|---|
| Windows Server 2025, primo giro | 1.177.779 e 217.337 | 131,7 GB | 1,41 GB, **1,1%** |
| Windows Server 2025, secondo giro | 1.178.074 e 217.429 | 131,7 GB | 1,24 GB, **0,9%** |
| macOS 15.8 | 1.852.450 e 407.924 | 297,8 GB | 4,56 GB, **1,5%** |
| macOS 26.7 | 1.601.164 e 349.049 | 242,3 GB | 4,25 GB, **1,8%** |

Sul Mac di GitHub tutte le cartelle protette si leggono, quindi vale come misura «con il permesso». Restano chiuse circa 160 cartelle del sistema.

Su Windows era il **14%**, 18,95 GB. I file compressi dal sistema (CompactOS) nell'elenco della cartella dicono di occupare zero byte: ora il loro peso si chiede uno per uno. Quello che resta è quasi tutto la tabella dei file del disco, che da sola pesa 1,35 GB.

## Velocità

| Prova | Windows Server 2025 | macOS 15.8 | macOS 26.7 |
|---|---|---|---|
| Disco intero, primo giro | **429 s** | 65 s | 46 s |
| Disco intero, subito dopo | 11,2 s | 56 s | 42 s |
| 200.000 file generati | da 0,3 a 1,4 s | da 1,3 a 1,4 s | da 1,0 a 1,7 s |

Riconoscere le copie che dividono lo spazio non rallenta il Mac: nove letture prima e nove dopo, valore di mezzo 1,37 e 1,33 s su macOS 15, 1,30 e 1,13 s su macOS 26.

I 429 secondi sono di una macchina virtuale con il disco in rete, e lì ogni cartella mai letta è un viaggio. Quanto ci mette un PC vero con il suo disco non lo sappiamo ancora.

## Memoria e archivio

Obiettivi del piano: albero sotto 100 MB con 1.000.000 di file, salvataggio di 100.000 cartelle sotto 1 secondo, una cartella che si apre in meno di 50 ms.

| Prova, su Linux | Risultato |
|---|---|
| Albero di 1.000.000 di file | 176.605 voci, 26 MB |
| 100.000 cartelle | salvate in 66 ms, rilette in 61 ms, 2,9 MB |
| Aprire una cartella con 100.000 voci | 34 ms |

Su Windows 16.667 cartelle si salvano in circa 90 ms. In una prova su otto ce ne sono voluti 4.526: non si è più ripetuto e la causa non è stata trovata. Intanto la finestra resta viva, perché il salvataggio è fuori dal suo lavoro.

## Finestra

- Avvio con un'analisi salvata, macchina di prova Linux senza scheda grafica: 0,9 s.
- Primo avvio in assoluto sulle macchine di GitHub: 3,8 s sul Mac e 6,5 s su Windows. Quasi tutto è il sistema che prepara la finestra per la prima volta: 0,8 e 6,3 s per crearla, poi 1,6 s sul Mac per aprire la pagina. L'obiettivo di 1 s va misurato su un computer vero.
- Elenco con 505 righe, in Chromium: il fotogramma più lento scorrendo dura 16,8 ms.
- axe: nessun problema in 17 stati, con tema chiaro e scuro, finestra larga e stretta.

## Come si misura

- **Non spiegato**: spazio usato secondo il sistema, meno i file contati, meno i volumi di sistema.
- **Velocità su file generati e archivio**: `banco genera` e `banco misura`, anche nei controlli automatici.
- **Avvio**: dal lancio del programma al secondo fotogramma della pagina.
