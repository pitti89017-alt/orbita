# Misure della tappa 0b

Solo numeri misurati davvero. Quello che manca resta vuoto.

## Computer dell'utente

MacBook con Apple M2, 8 nuclei, 8 GB di memoria, macOS 27.2.1. Misure del 28 dicembre 2026, prima versione delle prove.

| Misura | Limite | Mac | Windows |
|---|---|---|---|
| Avvio | 1 s | **3,3 s, oltre** | |
| Mappa 3D, fotogrammi al secondo | 60 | 60, il più lento 20 ms | |
| Prima scansione della cartella personale | nessuno | 9,1 s per 498.377 file e 69.663 cartelle | |
| Seconda scansione | nessuno | 3,0 s, 191.970 voci al secondo | |
| Memoria a finestra aperta | nessuno | 210 MB, stima | |
| Memoria a finestra chiusa | 150 MB | 106 MB, stima | |
| Processore a finestra chiusa | 1% | 0,9%, con un errore di misura | |
| Cartelle non leggibili | nessuno | 507, con o senza permesso non si sa | |

224,3 GB occupati e 138 file solo nel cloud, non scaricati.

Cosa non andava, e cosa è cambiato nella versione 0.0.2:

- **Avvio**: la pagina aspettava la mappa 3D. Ora si mostra prima lei, e la mappa si costruisce dopo. Da rimisurare su questo computer.
- **Processore**: Orbita contava anche il lavoro fatto per misurarsi, cioè leggere tutti i processi del computer. Su un Mac di GitHub quel costo era 0,22% ed è sceso a 0,01%. Da rimisurare su questo computer.
- **Accesso completo al disco**: la prova usata, aprire `TCC.db`, su macOS 27 non dà più una risposta utilizzabile, e lo segnalano [anche altri sviluppatori](https://developer.apple.com/forums/thread/841091). Ora la scansione conta a parte le cartelle protette da macOS.
- **Voci che non si leggono**: una sola poteva far perdere il resto della cartella, o passare sotto silenzio. Ora le altre si contano e la cartella risulta non letta.

## Come si misura

- **Avvio**: dal lancio del programma al secondo fotogramma della pagina. Nella prima versione comprendeva anche la costruzione della mappa. Non comprende il tempo che il sistema impiega a lanciare il programma.
- **Mappa, comparsa**: dal lancio alla prima immagine 3D. Si costruisce dopo che la pagina è visibile.
- **Cartelle protette da macOS**: quelle che rispondono con l'errore EPERM. Apple non offre una domanda ufficiale sul permesso Accesso completo al disco e consiglia di guardare se le letture riescono. Quelle chiuse da permessi normali rispondono EACCES e si contano solo tra le non leggibili.
- **Memoria**: il programma più i processi che il sistema apre per la finestra. Su macOS quei processi non dicono a chi appartengono: si contano quelli di WebKit nati dopo Orbita, quindi è una stima, e un altro programma aperto nello stesso momento la falsa. Su Windows la memoria condivisa tra processi viene contata più volte, quindi il numero è per eccesso.
- **Mappa**: otto zoom su un disco inventato, sempre uguale. Conta anche il fotogramma in cui si costruiscono i blocchi. La finestra di macOS può essere limitata a 60 fotogrammi anche su schermi da 120.
- **Scansioni**: due di seguito. La prima comprende il tempo delle eventuali domande di macOS sui permessi.

## Mac di GitHub (macchina virtuale, macOS 15)

Versione 0.0.2, tre lanci di fila. È più lenta di un Mac vero e varia molto da un lancio all'altro.

| Lancio | Pagina visibile | Mappa visibile |
|---|---|---|
| Primo | 2,9 s | 6,0 s |
| Secondo | 1,8 s | 3,0 s |
| Terzo | 0,8 s | 1,8 s |

La parte che varia di più è quella tra la creazione della finestra e l'apertura della pagina: da 0,3 a 1,8 s.

## Macchina di prova (Linux, 4 nuclei)

Non dice niente su Mac e Windows: serve a controllare che i conti tornino.

- 200.000 file generati: stessi file, byte e spazio occupato degli strumenti di sistema (`find`), 0,1 s alla seconda lettura.
- `/usr`: 76.026 file e 5,61 GB, uguali a `find`. Prima lettura 0,31 s, seconda 0,04 s.
- App completa su schermo virtuale, senza scheda grafica: parte, fa due scansioni della cartella personale, chiude la finestra, resta viva, si riapre dopo 15 secondi con i risultati.
- Nella stessa prova la memoria era 725 MB a finestra aperta e 215 MB a finestra chiusa. Il motore delle finestre di Linux è diverso da quelli di Mac e Windows, quindi il numero non si trasferisce, ma è un avviso: se anche lì si superano i 150 MB, a riposo servirà un programma separato senza finestra.
