# Eliminare dalla pagina Disco (0.4.0)

**Richiesta:** «vorrei la possibilità di eliminare la roba anche quando guardo le cartelle o i file del disco». E poi: solo eliminare, nient'altro. Finisce nel Cestino, come nel Finder.

**Specifica:** §11.1 anteprima e conferma, §11.2 «Di base si va nel cestino», §11.4 percorsi protetti controllati nel motore, §11.5 ricontrollare subito prima, §11.9 registro e Annulla.

## Come funziona

Nella pagina Disco c'è un tasto **«Elimina…»** sulla cartella aperta e sul file scelto. Poi è tutto come nella pulizia: anteprima, conferma, Cestino, registro, «Rimetti a posto» ed «Elimina per sempre…». Dopo, il disco si rilegge e si torna nella stessa cartella, o in quella sopra se non c'è più.

Se una cosa non si può eliminare, al posto del tasto c'è scritto perché. Con la Modalità prova accesa si guarda soltanto.

## Cosa si può eliminare

La regola della tappa 2 («vietato tutto quello che non è permesso») si allarga di un passo: oltre a quello che riconosce una regola e ai file scelti in File grandi, si può togliere **un file o una cartella dell'utente scelti a mano, uno alla volta**.

| Cosa | Si può? |
|---|---|
| File e cartelle dell'utente nella sua cartella personale | Sì |
| Documenti fatti a cartella (come quelli di Pages) | Sì, solo interi |
| Sistema, applicazioni, dati delle app, cartelle nascoste, altri utenti | No |
| Documenti, Scrivania, Download e le altre cartelle di serie | No, ma quello che contengono sì |
| Cartelle con dentro chiavi (`.ssh`, `.gnupg`, `.aws`, `.kube`), librerie di foto, musica e video, backup | No: si apre la cartella e si sceglie il resto |
| Cartelle sincronizzate, o che ne contengono una | No: sparirebbe anche dagli altri computer |

Il tasto risponde subito e non legge dentro la cartella. Lo fa l'anteprima, sul disco di adesso: se dentro c'è qualcosa da non toccare si ferma tutta la cartella, e dice perché. Subito prima di spostare si ricontrolla ancora.

## Decisioni

- **Una cosa alla volta.** Niente selezione multipla e niente menu col tasto destro: non sono stati chiesti.
- **Nessun tasto della tastiera per eliminare.** In questa pagina Backspace vuol dire «torna su».
- **Su Windows le cartelle sincronizzate si riconoscono dal sistema** anche quando sono tutte sul computer, non solo quando i file sono nel cloud.

## Limiti

- Su Windows, se Documenti o un'altra cartella di serie è stata spostata dentro una cartella normale, Orbita non la riconosce dal nome. Va comunque nel Cestino, e si può rimettere a posto.
- Un programma di sincronizzazione che non lascia segni, in una cartella con un altro nome, non si può riconoscere: per questo la conferma lo ricorda.
