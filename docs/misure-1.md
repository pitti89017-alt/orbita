# Misure della tappa 1

Solo numeri misurati davvero. Quello che manca resta vuoto.

## Computer dell'utente

MacBook con Apple M2, 8 nuclei, 8 GB di memoria, macOS 27.2.1. Orbita 0.1.0 con l'Accesso completo al disco, 28 dicembre 2026. Senza permesso non ci sono numeri di questa versione.

| Misura | Obiettivo | Senza permesso | Con il permesso |
|---|---|---|---|
| Spazio non spiegato | con il permesso, sotto il 5% dello spazio usato | | 13,6 GB su 322,4, **4,2%** |
| Cartelle protette da macOS | nessuno | | 57, nessuna nella cartella personale |
| Durata dell'analisi di tutto il disco | nessuno | | |
| Avvio | 1 s | | **805 ms** (era 3,3 s) |
| Comparsa della mappa | nessuno | | 186 ms |
| Mappa 3D | 60 al secondo | | 60, il più lento 18 ms |
| Cartella personale: 704.127 file e 87.849 cartelle | nessuno | | 4,4 s, la seconda volta 4,3 s |
| Memoria a finestra aperta | nessuno | | 240 MB |
| Memoria a finestra chiusa | 150 MB | | **166 MB, oltre** |
| Processore a finestra chiusa | 1% di un nucleo | | **1,6%, oltre**; 1,5% è di Orbita |

Le 57 cartelle restano chiuse anche con il permesso: dentro la cartella personale non ce n'è nessuna, quindi il permesso c'è. Sono posti che macOS tiene per sé.

### I due numeri oltre il limite

**Memoria.** La 0.1.0 leggeva la memoria residente, che conta anche le librerie di sistema divise tra tutte le app. Dalla 0.1.1 si legge l'impronta fisica (`ri_phys_footprint`), la stessa dei comandi `footprint` e `vmmap` di Apple. In più, a finestra chiusa l'analisi salvata esce dalla memoria.

Mac di GitHub, programma più processi della finestra. Le misure durano 10 secondi e la prima comincia 5 secondi dopo la chiusura:

| Caso | Da 5 a 15 s | Da 15 a 25 s | Da 35 a 45 s |
|---|---|---|---|
| macOS 27.0.1, 478.000 voci, analisi tenuta in memoria | 166 MB | 166 MB | 95 MB |
| macOS 27.0.1, 478.000 voci, analisi lasciata sul disco | **164 MB** | 45 MB | **45 MB** |
| macOS 15, 699.000 voci, analisi tenuta in memoria | 124 MB | 124 MB | 124 MB |
| macOS 15, 699.000 voci, analisi lasciata sul disco | 48 MB | 47 MB | **47 MB** |

Su macOS 27 la memoria appena liberata resta contata. Un programma di prova che libera 128 MB e poi non fa niente li ha ancora in conto dopo 25 secondi; su macOS 15 spariscono subito. Dal codice pubblico di Apple (`vm_reclaim.c`), il sistema se la riprende se gli serve, o quando il programma torna a lavorare. La misura fa lavorare il programma, quindi può essere lei a farla calare: quando Orbita resterà aperta senza finestra andrà ricontrollato. `malloc_zone_pressure_relief`, che dovrebbe restituirla subito, su macOS 27 risponde zero e non cambia niente: non si usa.

Per questo dalla 0.1.1 la finestra resta chiusa 45 secondi, vale l'ultima misura e i risultati dicono anche la prima.

**Processore.** La causa non è stata trovata: su quei Mac e su Linux Orbita a finestra chiusa usa tra lo 0 e lo 0,12%, anche appena chiusa. Dalla 0.1.1 i risultati da copiare dicono quante volte si sveglia e quali sue parti lavorano, così la prossima prova sul computer dell'utente lo mostra. Una volta, a finestra già chiusa, sono comparsi altri tre processi di WebKit e il conto è salito al 5,6%, di cui 0,01% di Orbita: macOS non dice di chi sono, forse erano di un altro programma.

I due valori sono rientrati nel limite con la 0.2.0: vedi sotto. Cosa lavorasse nella 0.1.0 non si sa.

### Rimisurati con la 0.2.0, 29 dicembre 2026

Stesso computer, stesso disco, permesso dato.

| Misura | Obiettivo | 0.1.0 | 0.2.0 |
|---|---|---|---|
| Memoria a finestra chiusa | 150 MB | 166 MB, contata in un altro modo | **52 MB** |
| Processore a finestra chiusa | 1% di un nucleo | 1,6% | **0%**, appena chiusa 0,1% |
| Risvegli a finestra chiusa | nessuno | | 0,2 al secondo |
| Mappa 3D, con il disco vero | 60 al secondo | 60, il più lento 18 ms (disco inventato) | **60**, il più lento 25 ms |
| Comparsa della mappa | nessuno | 186 ms | 146 ms |
| Avvio | 1 s | 805 ms | **1.015 ms, oltre di 15** |
| Memoria a finestra aperta | nessuno | 240 MB | 309 MB, è una stima |
| Cartella personale | nessuno | 4,4 s | 4,4 s, 0 cartelle non leggibili |

**Avvio, passo per passo.** I 212 ms in più stanno quasi tutti prima della prima riga di Orbita:

| Passo | 0.1.0 | 0.2.0 |
|---|---|---|
| Dal lancio al programma partito | 260 ms | 476 ms |
| Da lì al primo disegno, la parte di Orbita | 543 ms | 539 ms |

Può essere il controllo che macOS fa su un'app appena installata e senza firma ufficiale, ma non è dimostrato. Va rimisurato chiudendo e riaprendo la stessa versione.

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

## La mappa, versione 0.1.2

App vera su Linux, con un'analisi di 241.000 file. La macchina non ha una scheda grafica: il 3D lo disegna il processore, quindi i fotogrammi al secondo e la memoria a finestra aperta non dicono niente di un computer vero.

| Prova, su Linux | 0.1.1 | 0.1.2 |
|---|---|---|
| Avvio con un'analisi salvata | 0,9 s | da 0,79 a 0,81 s |
| Memoria a finestra chiusa, dopo 45 s | 230 MB | 222 MB |
| Processore a finestra chiusa | 0% | 0% |

Su Linux la memoria conta anche le librerie di sistema, quindi non si confronta con il limite di 150 MB. Il confronto serve a una cosa sola: la mappa non lascia niente in memoria quando la finestra si chiude.

- Entrare in una cartella chiede il ramo al motore una volta sola.
- axe: nessun problema in 42 prove della pagina, con tema chiaro e scuro, da 320 a 1600 pixel di larghezza.
- Sul computer dell'utente, con il suo disco vero: 60 fotogrammi al secondo. L'avvio va rimisurato: vedi sopra.

## Come si misura

- **Non spiegato**: spazio usato secondo il sistema, meno i file contati, meno i volumi di sistema.
- **Memoria**: su macOS l'impronta fisica, sugli altri sistemi la memoria residente. I numeri di prima della 0.1.1 non si confrontano con quelli dopo.
- **Velocità su file generati e archivio**: `banco genera` e `banco misura`, anche nei controlli automatici.
- **Avvio**: dal lancio del programma al secondo fotogramma della pagina.
