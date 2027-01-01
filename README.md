# Orbita

App per capire cosa occupa spazio sul computer e fare pulizia senza rischi. Mac con Apple Silicon e Windows 10 e 11. Il nome è provvisorio.

Ora siamo alla **tappa 3**, Download e doppioni, dopo la 4 (la 0.7.0 ha portato le app, la 0.8.0 quello che parte all’avvio): la 0.9.0 ha portato la pagina **Download**, la 0.10.0 i **Doppioni**. Orbita legge il disco, mostra dove va lo spazio e dice cosa si potrebbe togliere: chi l'ha creato, quanto pesa, cosa succede se lo togli e un consiglio con il motivo. A scegliere resta chi usa il computer.

Dalla seconda analisi in poi, nella pagina **Disco**, «Cosa è cambiato» dice quali cartelle sono cresciute o calate di almeno 200 MB dall’analisi di almeno un giorno prima (se non c’è ancora, dalla più vecchia) e come è andato lo spazio libero.

## Come toglie le cose

1. Si sceglie, e un'anteprima riguarda il disco e dice cosa succederebbe. Con la **modalità prova** accesa ci si ferma qui.
2. Dopo la conferma le cose vanno **nel Cestino**, una per una. Prima di ognuna Orbita ricontrolla che sia ancora lei, che non sia tra i posti protetti, che dentro non ci sia un altro disco collegato e che nessuno la stia usando.
3. Lo spazio si libera solo eliminando per sempre. Finché non succede, dal **Registro** si può rimettere tutto a posto.
4. Orbita elimina per sempre solo quello che ha messo lei nel Cestino, con una conferma a parte. Il resto del Cestino non lo tocca.

Dalla pagina **Disco** si può eliminare la cartella aperta o il file scelto, una cosa alla volta e con gli stessi passaggi. Se una cosa deve restare, al posto del tasto c'è scritto perché: cosa si può e cosa no è in [docs/piani/2026-12-29-elimina-dal-disco.md](docs/piani/2026-12-29-elimina-dal-disco.md).

### Quello che non passa dal Cestino

Le immagini e la cache di **Docker**, i simulatori e i sistemi simulati di **Xcode** non sono file da spostare: li toglie il programma che li ha fatti. In fondo alla pagina Pulizia, «Con gli strumenti del sistema», Orbita li mostra e glielo chiede, una cosa per volta e con una conferma a parte che dice cosa si perde. Non si può annullare.

- Non forza mai: quello che è in uso resta, e si dice perché.
- Se intanto è cambiato qualcosa non lo tocca: un'immagine a cui hai dato un altro nome, un simulatore che hai usato, un altro Docker acceso al posto di quello.
- Volumi e contenitori di Docker e backup di iPhone e iPad si vedono e basta.
- Parla solo con il Docker di questo computer. Non lo accende e non accende Xcode.
- Lo spazio che dice di aver liberato è misurato. Sul Mac Docker lo restituisce dopo qualche minuto.

Cosa si può e cosa no, con le fonti, è in [docs/piani/2026-12-30-strumenti-dei-sistemi.md](docs/piani/2026-12-30-strumenti-dei-sistemi.md).

## I download

Nella pagina **Download** c’è quello che sta al primo livello della cartella Download, dal più pesante, con tipo, data (la più recente che si conosce) e, quando il sistema lo sa, il sito da cui viene (del sito e basta: non l’indirizzo intero). Si filtra per tipo e per «più vecchi di 30 giorni». Se un installer ha il nome di un’app che hai già, c’è scritto; è un indizio dal nome, non una certezza.

Orbita non spunta niente da sola: sono file tuoi. Quello che scegli passa dagli stessi passaggi di sopra (anteprima, conferma, Cestino, Registro). Le cartelle sincronizzate e i file solo nel cloud si vedono ma non si spuntano, e non vengono scaricati. Orbita non dice se un file è mai stato aperto: non lo può sapere con certezza.

Un file che ha un doppione è segnato, dopo averli cercati. Anche scegliendo qui tutte le copie, una resta.

Non c’è ancora il riordino in sottocartelle.

## I doppioni

Nella pagina **Doppioni** si cercano, quando lo si chiede, i file **identici byte per byte** in Download, Documenti, Scrivania, Immagini, Musica e Filmati (Video su Windows). Serve un’analisi del disco: i file da 1 MB in su vengono dall’ultima, e poi si rileggono. La ricerca si può mettere in pausa e annullare.

- Non si guarda dentro i progetti (di programmazione, e quelli di video, musica e grafica che usano i file accanto), le raccolte (Foto, Musica, Lightroom), i programmi e le cartelle nascoste. Un progetto si riconosce da file come `package.json` o `requirements.txt`: uno che non ne ha può passare, quindi conviene guardare la cartella prima di togliere. I file rimasti solo nel cloud non si leggono, così non vengono scaricati.
- Se Orbita non riesce a guardare una cartella o a leggere un file, la pagina lo dice.
- Niente è già spuntato. «Scegli le copie in più» usa la regola che si sceglie: tieni la più vecchia (a pari data, quella che nel nome non ha «copia» o «(1)»), quelle fuori da Download, o quelle in una cartella.
- Di ogni file resta sempre almeno una copia: l’ultima non si può spuntare, e il motore rifiuta comunque di toglierle tutte. Un attimo prima di spostare rilegge il file e la copia che resta: se non sono più identici, non sposta.
- Le copie sincronizzate si vedono ma non si tolgono. Se rimane solo una di quelle, l’anteprima lo dice: cancellandola da un altro dispositivo sparirebbe anche da qui.
- Si passa dal Cestino, con il Registro e «Rimetti a posto».

Dove non cerca o non toglie: se Documenti, Scrivania o Immagini sono sincronizzate (iCloud sul Mac, OneDrive su Windows), lì le copie si vedono ma restano. Su Windows, una di quelle cartelle spostata fuori dalla cartella personale non viene guardata. Non ci sono ancora le foto simili.

## Le app

Nella pagina **App** ci sono le app installate, dalla più pesante, con l’editore e, sul Mac, quando è stata aperta l’ultima volta. Sul Mac il peso è misurato e somma l’app e i suoi file; su Windows è quello che l’app stessa dichiara, e può mancare.

**Sul Mac** si vedono quelle nelle cartelle Applicazioni, anche dentro una sottocartella; quelle di Apple non compaiono. Scegliendone una si vede cosa si toglie, con il perché:

- l’app, e i file della Libreria che portano il suo nome interno (per esempio `com.ditta.nome`);
- cache, registri e finestre salvate sono già spuntati; dati, impostazioni, contenitori, dati dei siti e voci di avvio no, perché lì possono esserci account e lavori;
- una cartella con il solo nome visibile dell’app non si tocca: potrebbe essere di un’altra;
- se c’è un’altra copia dell’app, i file restano: servono a lei.

Poi vale tutto quello che è scritto sopra: anteprima, conferma, Cestino, Registro. Prima va l’app: se non si sposta, per esempio perché è aperta, restano anche i suoi file. Se l’app ha un suo programma di rimozione, Orbita propone quello e dopo toglie quello che resta.

**Su Windows** ogni app si toglie con il suo programma di rimozione. Il comando si vede prima di avviarlo, e i permessi li chiede Windows. Dopo, se è rimasta la sua cartella in `AppData\Local\Programs`, si può spostare nel Cestino. Le app preinstallate e quelle del Microsoft Store per ora non ci sono.

### Quando non fa niente

Se non riesce a scrivere il registro, o a guardare nel Cestino, non sposta niente. Non chiede mai i poteri di amministratore: su Windows, se serve, li chiede Windows per il programma di rimozione dell’app.

I file sincronizzati con un cloud non li tocca, quando li riconosce: da quello che dice il sistema (iCloud, OneDrive e gli altri programmi che usano le sue funzioni), dal nome che la cartella ha di solito, o dai segni che lasciano dentro Dropbox, Google Drive, Nextcloud, ownCloud, Syncthing, Resilio e Synology Drive. Un programma che non lascia segni, in una cartella con un altro nome, non si può riconoscere: per questo prima di spostare un file o una cartella scelti a mano Orbita lo ricorda.

Sul Mac un file in uso si riconosce se un programma dello stesso utente lo tiene aperto. Se lo ha letto e poi chiuso, macOS non lo dice.

## All’avvio

Nella pagina **App**, accanto a «Installate», c’è **All’avvio**: quello che parte da solo.

**Sul Mac** sono le voci delle cartelle di avvio: le tue (`~/Library/LaunchAgents`), quelle di tutti gli utenti (`/Library/LaunchAgents`) e i servizi di sistema (`/Library/LaunchDaemons`). Ognuna dice di quale app è, quando si capisce, e se è accesa o spenta.

- Da qui si spengono e si riaccendono solo le tue. Per le altre c’è «Apri Elementi login».
- Spegnere vale dal prossimo accesso: quello che è acceso non si ferma. Nessun file si modifica o si cancella: Orbita chiede a macOS di non avviarla (`launchctl disable`), e per riaccenderla il contrario.
- Ogni cambio va nel Registro, con «Riaccendi».
- Se lo stato non si riesce a leggere c’è scritto «Stato non noto», e l’interruttore non c’è. Non c’è neanche per le voci con un nome insolito, o che compaiono in più di una cartella.
- L’elenco non è completo: alcune app si aggiungono in altri modi, e si vedono solo nelle Impostazioni di sistema.
- «Accesa» e «Spenta» vengono da `launchctl` e dal file della voce. Quello che spegni nelle Impostazioni di sistema, in Elementi login, macOS lo segna altrove: qui può risultare ancora acceso.

**Su Windows** ci sono le voci delle chiavi `Run` e delle cartelle di esecuzione automatica. Orbita le mostra e basta, senza dire se sono accese (in elenco ci sono anche quelle che hai già spento): per cambiarle c’è «Apri Avvio nelle Impostazioni». Le attività pianificate, i servizi e le app del Microsoft Store non ci sono.

## Aggiornamenti

Orbita si aggiorna da sola: cerca una versione nuova su GitHub, la scarica, controlla che sia firmata e la installa quando si chiude. Si può spegnere aprendo il numero di versione in fondo alla barra: da spenta controlla e scarica solo quando glielo si chiede. **È l'unica cosa per cui usa la rete**, e non manda niente di quello che c'è sul computer. Le copie compilate in casa non si aggiornano e non usano la rete.

Per pubblicare una versione si alza il numero in `app/Cargo.toml`: quando arriva su `main` con i controlli verdi, `.github/workflows/rilascio.yml` fa il resto. Prima della prima volta chi possiede il repository deve creare la firma, sul suo computer, con `strumenti/crea-firma.sh`: senza, il flusso si ferma e lo dice. Il perché delle scelte è in [docs/piani/2026-12-29-aggiornamenti.md](docs/piani/2026-12-29-aggiornamenti.md).

## Cartelle

| Dove | Cosa |
|---|---|
| `crates/platform` | Cosa vuol dire «leggere una cartella», la lettura normale che funziona ovunque, e Docker |
| `crates/platform-macos`, `crates/platform-windows` | La lettura veloce di ciascun sistema, i volumi del disco, le cartelle note, il Cestino e i simulatori di Xcode |
| `crates/core` | L'analisi (lettura in parallelo, albero delle cartelle, conto dello spazio, archivio) e la pulizia (percorsi protetti, anteprima, spostamento, ritorno, registro) |
| `regole` | Le regole della pulizia, in file leggibili: percorsi, fonte, cosa succede se si toglie, quando va guardato prima |
| `crates/bench` | Cartelle di prova e programma `banco` per misurare velocità, memoria e salvataggio |
| `app` | L'app (Tauri 2) |
| `ui` | L'interfaccia (React, TypeScript, Tailwind) |
| `design` | Le proposte grafiche; quella approvata è `tappa-0-v3` |
| `sito` | Il sito da cui si scarica l'app |
| `docs` | Specifica, piani e misure |

## Cosa scrive sul computer

Solo la sua cartella dati, leggibile dal solo utente. Dentro c'è `analisi.db`, con nomi, dimensioni e date dell'ultima analisi, una riga di storico per ogni analisi fatta e, per le ultime (una al giorno, al massimo 30), i nomi e i pesi delle cartelle di almeno 20 MB, `registro.db`, con quello che Orbita ha spostato, dov'era e dov'è adesso, e le voci all’avvio spente o riaccese, e `strumenti.db`, con quello che ha fatto togliere a Docker e Xcode. Non escono mai dal computer. Per spegnere una voce all’avvio non modifica nessun file: è macOS a segnarlo nel suo elenco. Un file vuoto, `aggiornamenti-spenti`, ricorda se non si vogliono gli aggiornamenti; `aggiornamento-tentato` c'è solo finché una versione nuova non è installata, con il numero di tentativi. `aperta`, vuoto, serve a sapere se ci sono due Orbita aperte.

| Sistema | Cartella |
|---|---|
| Mac | `~/Library/Application Support/com.orbita.desktop` |
| Windows | `%LOCALAPPDATA%\com.orbita.desktop` |

## Comandi

```bash
cd ui && npm ci && npm test
```

```bash
cargo test --workspace
```

Le prove che usano il Cestino vero partono solo con `ORBITA_CESTINO_VERO=1`, quelle con Docker e Xcode veri con `ORBITA_STRUMENTI_VERI=1`: lo fanno le macchine di GitHub. Sul proprio computer no: tolgono cose vere.

```bash
ui/node_modules/.bin/tauri dev
```

```bash
cargo run --release -p orbita-bench -- misura ~
```
