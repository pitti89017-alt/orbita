# Come si muove Orbita

La grafica è quella approvata: il disco di pietra e metallo, la luce verde su quello che si ricrea da solo, il font Geist. Qui sono scritte le scelte sul movimento, perché restino le stesse nelle prossime versioni.

## La mappa ad anelli: «Ventaglio»

Scelta il 30 dicembre 2026 fra tre versioni provate dal vivo.

- **Aprire una cartella:** il suo blocco si allarga e diventa il nuovo disco, in 520 ms. La vista resta ferma: si capisce da dove viene quello che si guarda. Tornando su, il disco si richiude nel suo blocco.
- **Eliminare:** la voce si alza, scivola fuori e si dissolve; poi gli altri blocchi chiudono il vuoto. In tutto 620 ms, e il peso al centro scende insieme. Se la cartella eliminata era aperta, prima si torna in quella che la conteneva.
- **Sapere cosa si indica:** nome e peso stanno in un angolo, collegati al blocco da una linea sottile. L'angolo è il più vicino al blocco, e non cambia per piccoli spostamenti.
- Nella mappa a rettangoli non c'è niente di tutto questo: il nome resta accanto al puntatore.

## Regole

- Niente si muove da solo. Quando nessuno tocca niente, la mappa non disegna: il processore resta fermo.
- Con «riduci movimento» acceso ogni cambio è immediato, e non si perde nessuna informazione.
- Un movimento si può sempre interrompere: il successivo parte da dove è arrivato il primo.
- Titolo, elenco e pulsanti si usano anche mentre la mappa si muove o si sta caricando.

## Cosa è cambiato

- Il tasto sta in alto, accanto ad «Analizza di nuovo», solo sul disco intero e solo se c’è un’analisi con cui confrontare.
- È un foglio: prima le cartelle cresciute, poi quelle calate. Una riga apre la sua cartella, e il fuoco della tastiera va sulla prima voce.
- Dopo un’eliminazione il tasto si toglie: il confronto era stato fatto con la voce ancora lì.
- Lo spazio libero è una linea sola, nel colore neutro della pietra: il verde resta per quello che si ricrea da solo. La scala non parte da zero, perciò ai due estremi ci sono i numeri, e sotto la tabella di tutti.

## Dopo un'eliminazione

La mappa mostra subito l'ultima analisi senza la voce eliminata, e intanto Orbita rilegge il disco: in alto c'è scritto «Rileggo il disco…». Quando i pesi nuovi arrivano prendono il posto di quelli calcolati, nella stessa cartella e con la stessa voce scelta. Se si elimina altro prima che la lettura finisca, la lettura si ferma e poi riparte.

## La pagina Download

Stessa forma di File grandi: elenco, scheda a fianco (sotto la riga quando la finestra è stretta), in fondo quanto si è scelto e il tasto.

- Una riga dice la cosa più utile: perché non si può togliere, altrimenti di che app è l’installer, altrimenti da che sito viene, altrimenti che tipo è.
- I filtri per tipo sono solo quelli che servono: compaiono se c’è almeno una voce di quel tipo. «Più vecchi di 30 giorni» è un interruttore a parte, e si somma al tipo e alla ricerca.
- La colonna è «Data», la più recente che si conosce: può essere l’arrivo o l’ultima modifica, perciò non si chiama «Arrivato». Senza data c’è un trattino, e quella voce non conta come vecchia.
- Le caselle sono tutte spente all’inizio. Quelle di ciò che non si può togliere sono sbiadite e non si spuntano, ma le frecce ci passano e il motivo si sente.
- L’elenco si rilegge ogni volta che si apre la pagina, dopo aver tolto qualcosa, quando l’anteprima trova la cartella cambiata e con «Rileggi»: la cartella cambia da fuori. Lasciando la pagina la lettura si ferma.
- La ricerca guarda il nome, il sito e l’app dell’installer, non il percorso.

## La pagina Doppioni

Stessa forma di Download, con i file a gruppi: ogni gruppo ha il suo titolo (nome, quante copie, quanto pesa una), alto come una riga.

- La ricerca parte solo quando la si chiede, perché legge il contenuto dei file. Mostra i byte controllati, quelli veri; si mette in pausa e si annulla; continua se si cambia pagina.
- Le caselle sono spente all’inizio. L’ultima di un gruppo e quelle sincronizzate sono sbiadite e non si spuntano: il motivo sta sotto il nome, corto, e si sente.
- Sopra l’elenco si sceglie quale copia tenere, poi «Scegli le copie in più». Dove la regola non trova una copia da tenere non spunta niente, e lo dice.
- Sotto il nome c’è la cartella, senza la parte fino al nome di chi usa il computer. Il percorso intero e le altre copie stanno nella scheda.
- Il numero in cima è quanto si libera al massimo tenendo una copia per gruppo: i cloni del Mac occupano lo spazio una volta sola e non si contano due volte.
- Nella conferma non c’è l’avviso «è un file tuo», perché un’altra copia c’è. C’è quello per quando resta solo la copia sincronizzata.
- Sopra l’elenco, le stesse avvertenze delle altre pagine (permesso di macOS, analisi di prima) più due sue: le cartelle dove non si può guardare e quante cose non si sono lasciate leggere. Senza doppioni, la frase non promette più di quello che si è guardato.
- Se cercare di nuovo non riesce, l’elenco di prima resta e l’errore gli sta sopra.

## La pagina App

Stessa forma di Pulizia e File grandi: elenco, scheda a fianco, in fondo quanto si è scelto e il tasto.

- L’elenco va per nome mentre si misura, e passa al peso quando ha finito: le righe non saltano a ogni misura.
- Sul Mac le icone sono quelle delle app; su Windows ce n’è una uguale per tutte.
- Il tasto che toglie sta in fondo, come nelle altre pagine. Nella scheda resta quello che non cancella niente: «Mostra nel Finder», e l’avvio del programma di rimozione.
- Il verde è sulle caselle già proposte: quello che si rifà da solo, o che senza l’app non serve.
- Dopo una disinstallazione il disco si rilegge quando si lascia la pagina: intanto se ne può togliere un’altra. L’elenco non si ricarica sotto le dita.
- Prima di disegnarla: Pearcleaner (elenco con il peso, dettaglio a destra), Bulk Crap Uninstaller (tabella con editore e peso), AppCleaner (cosa si toglie, spuntato prima di confermare).

## All’avvio

È la seconda parte della pagina App: la scelta «Installate / All’avvio» sta in alto a destra.

- Un elenco solo, senza scheda: di ogni voce bastano il nome, di chi è e se è accesa.
- L’interruttore c’è solo dove funziona. Dove non si può cambiare c’è lo stato in parole; su Windows, dove lo stato non si sa, non c’è niente.
- Nessuna domanda prima di spegnere: si annulla con lo stesso interruttore. Dopo, una frase dice cosa è successo e da quando vale.
- In fondo c’è scritto quello che l’elenco non sa (sul Mac le voci aggiunte in altri modi e gli interruttori di Elementi login, su Windows se una voce è accesa), con il tasto che porta alle Impostazioni.
- La frase dopo un cambio parla della voce, non dell’app: la stessa app può averne altre.
- In modalità prova l’interruttore dice cosa farebbe, e non cambia niente.
