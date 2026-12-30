# Misure della consegna 2c-1

Solo numeri misurati davvero, il 30 dicembre 2026. Quello che manca resta vuoto.

## Docker vero

Docker 29.10.2 su Linux, dentro la macchina di sviluppo, con lo stesso codice che usa la finestra. Cose fatte apposta per la prova.

| Cosa si toglie | Quello che dice Orbita prima | Liberati davvero |
|---|---|---|
| Immagine scaricata (`alpine:3.20`) | 12,2 MB | 12,2 MB |
| Immagine costruita qui | 60,0 MB | 30,0 MB |
| Cache delle compilazioni, subito dopo | 62,1 MB | 62,1 MB |

La seconda riga ha fatto trovare un errore: Orbita diceva «almeno 60 MB». L'altra metà la teneva la cache, e Docker non dice quanto è in comune. Ora in quel caso dice «fino a». La cache, prima di togliere l'immagine, ne dichiarava 2: anche quella dice solo il minimo.

- Leggere tutto: 0,3 s. Togliere un'immagine: meno di 0,1 s.
- I volumi e i contenitori c'erano ancora tutti.
- Un'immagine usata da un contenitore, anche fermo: Docker la rifiuta, e Orbita lo riporta.

## Sulle macchine di GitHub

| Prova | Esito |
|---|---|
| Docker vero su Linux: toglie un'immagine libera, si vede rifiutare quella usata, il volume resta identico | sì |
| Xcode vero su macOS 15: crea un simulatore, lo toglie, gli altri restano | sì |

## Computer dell'utente

MacBook con Apple M2, 8 GB di memoria, macOS 27.2.1, con Xcode e Docker Desktop.

| Prova | Esito |
|---|---|
| Istantanee di Time Machine presenti | nessuna |
| Docker Desktop: si vedono immagini, cache, volumi e contenitori | |
| Docker Desktop: tolta un'immagine, spazio tornato subito e dopo qualche minuto | |
| Un simulatore che non serve più | |
| Backup di iPhone e iPad con e senza «Accesso completo al disco» | |

## L'app vera, usata dall'inizio alla fine

Compilata per Linux, con il Docker di prova e una casa di prova. I clic e i tasti li dà un programma al posto di una persona.

| Passo | Esito |
|---|---|
| Analisi, poi la sezione in fondo a Pulizia: immagini, cache, contenitori e volumi veri | sì |
| Nella conferma, Invio subito: il tasto scelto è «Annulla» e non si toglie niente | sì |
| «Togli l'immagine»: sparisce quella e basta, contenitori e volumi identici | sì |
| «Fino a 24 MB», liberati 12: li dice la finestra, e li ricorda il Registro | sì |
| Immagine rinominata da Docker mentre la conferma è aperta: «È cambiata», a Docker non arriva nessuna richiesta di toglierla | sì |
| Docker che ci mette 26 secondi: dopo 20 si può chiudere, il Registro si apre intanto e dice «Da controllare», poi «Tolta per sempre» | sì |
| Finestra chiusa 4 secondi dopo aver confermato, con lo stesso Docker lento: l'app esce quando ha finito, 22 secondi dopo, e nel diario c'è «tolta» con 9 MB | sì |

Docker su Windows non è ancora stato provato con un Docker vero.
