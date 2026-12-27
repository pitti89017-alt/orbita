# Misure della tappa 0b

Solo numeri misurati davvero. Quello che manca resta vuoto.

## Computer dell'utente

| Misura | Limite | Mac | Windows |
|---|---|---|---|
| Avvio | 1 s | | |
| Mappa 3D, fotogrammi al secondo | 60 | | |
| Prima scansione della cartella personale | nessuno | | |
| Seconda scansione | nessuno | | |
| Memoria a finestra aperta | nessuno | | |
| Memoria a finestra chiusa | 150 MB | | |
| Processore a finestra chiusa | 1% | | |
| Cartelle non leggibili senza Accesso completo al disco | nessuno | | non esiste |
| Cartelle non leggibili con Accesso completo al disco | nessuno | | non esiste |

## Come si misura

- **Avvio**: dal lancio del programma al secondo fotogramma della pagina. Non comprende il tempo che il sistema impiega a lanciare il programma.
- **Memoria**: il programma più i processi che il sistema apre per la finestra. Su macOS quei processi non dicono a chi appartengono: si contano quelli di WebKit nati dopo Orbita, quindi è una stima, e un altro programma aperto nello stesso momento la falsa. Su Windows la memoria condivisa tra processi viene contata più volte, quindi il numero è per eccesso.
- **Mappa**: otto zoom su un disco inventato, sempre uguale. Conta anche il fotogramma in cui si costruiscono i blocchi. La finestra di macOS può essere limitata a 60 fotogrammi anche su schermi da 120.
- **Scansioni**: due di seguito. La prima comprende il tempo delle eventuali domande di macOS sui permessi.

## Macchina di prova (Linux, 4 nuclei)

Non dice niente su Mac e Windows: serve a controllare che i conti tornino.

- 200.000 file generati: stessi file, byte e spazio occupato degli strumenti di sistema (`find`), 0,1 s alla seconda lettura.
- `/usr`: 76.026 file e 5,61 GB, uguali a `find`. Prima lettura 0,31 s, seconda 0,04 s.
- App completa su schermo virtuale, senza scheda grafica: parte, fa due scansioni della cartella personale, chiude la finestra, resta viva, si riapre dopo 15 secondi con i risultati.
- Nella stessa prova la memoria era 725 MB a finestra aperta e 215 MB a finestra chiusa. Il motore delle finestre di Linux è diverso da quelli di Mac e Windows, quindi il numero non si trasferisce, ma è un avviso: se anche lì si superano i 150 MB, a riposo servirà un programma separato senza finestra.
