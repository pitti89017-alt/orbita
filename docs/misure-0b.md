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
| Processore a finestra chiusa | 1% | 0,9% | |
| Cartelle non leggibili senza Accesso completo al disco | nessuno | 507 | non esiste |
| Cartelle non leggibili con Accesso completo al disco | nessuno | | non esiste |

224,3 GB occupati e 138 file solo nel cloud, non scaricati. Il permesso Accesso completo al disco non è stato riconosciuto: la prova usata, aprire `TCC.db`, non funziona più su macOS 27 ([forum Apple](https://developer.apple.com/forums/thread/841091)).

## Come si misura

- **Avvio**: dal lancio del programma al secondo fotogramma della pagina. Nella prima versione comprendeva anche la costruzione della mappa. Non comprende il tempo che il sistema impiega a lanciare il programma.
- **Mappa, comparsa**: dal lancio alla prima immagine 3D. Si costruisce dopo che la pagina è visibile.
- **Cartelle protette da macOS**: quelle che rispondono con l'errore EPERM. Apple non offre una domanda ufficiale sul permesso Accesso completo al disco e consiglia di guardare se le letture riescono. Quelle chiuse da permessi normali rispondono EACCES e si contano solo tra le non leggibili.
- **Memoria**: il programma più i processi che il sistema apre per la finestra. Su macOS quei processi non dicono a chi appartengono: si contano quelli di WebKit nati dopo Orbita, quindi è una stima, e un altro programma aperto nello stesso momento la falsa. Su Windows la memoria condivisa tra processi viene contata più volte, quindi il numero è per eccesso.
- **Mappa**: otto zoom su un disco inventato, sempre uguale. Conta anche il fotogramma in cui si costruiscono i blocchi. La finestra di macOS può essere limitata a 60 fotogrammi anche su schermi da 120.
- **Scansioni**: due di seguito. La prima comprende il tempo delle eventuali domande di macOS sui permessi.

## Macchina di prova (Linux, 4 nuclei)

Non dice niente su Mac e Windows: serve a controllare che i conti tornino.

- 200.000 file generati: stessi file, byte e spazio occupato degli strumenti di sistema (`find`), 0,1 s alla seconda lettura.
- `/usr`: 76.026 file e 5,61 GB, uguali a `find`. Prima lettura 0,31 s, seconda 0,04 s.
- App completa su schermo virtuale, senza scheda grafica: parte, fa due scansioni della cartella personale, chiude la finestra, resta viva, si riapre dopo 15 secondi con i risultati.
- Nella stessa prova la memoria era 725 MB a finestra aperta e 215 MB a finestra chiusa. Il motore delle finestre di Linux è diverso da quelli di Mac e Windows, quindi il numero non si trasferisce, ma è un avviso: se anche lì si superano i 150 MB, a riposo servirà un programma separato senza finestra.
