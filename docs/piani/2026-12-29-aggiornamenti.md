# Aggiornamenti automatici

**Richiesta:** «fai in modo che l'app si aggiorni in automatico quando faccio nuovi aggiornamenti così non la devo installare ogni volta».

**Specifica:** §2 «Rete solo per aggiornamenti e definizioni antivirus, dichiarata», §9 «Nessun file inviato a servizi online senza mio consenso esplicito», §11.7 niente amministratore se non serve. Era previsto nella tappa 7: si anticipa solo questa parte.

## Come funziona

1. Una modifica con un numero di versione nuovo in `app/Cargo.toml` arriva su `main`, e i controlli sono verdi.
2. `.github/workflows/rilascio.yml` compila, firma e pubblica la versione su GitHub, nella pagina Releases.
3. Orbita, 15 secondi dopo l'avvio e poi ogni 6 ore, chiede a GitHub se c'è una versione nuova. Se c'è la scarica e ne controlla la firma.
4. Si installa quando si chiude Orbita, oppure subito con «Riavvia e aggiorna». Mai mentre lavora sui file, e mai se c'è un'altra Orbita aperta: su Windows l'installatore chiuderebbe anche quella.
5. Se non riesce lo dice, anche nella barra. Dopo due volte smette di riprovare da sola e indica dove scaricarla.

Su Windows non si installa nemmeno mentre il computer si sta spegnendo, perché lì i file si riscrivono uno alla volta. Su Mac non serve: la cartella vecchia e quella nuova si scambiano in un colpo solo.

**La prima volta si fa a mano:** le copie installate fin qui non sanno aggiornarsi, e non hanno la firma nuova. Va scaricata la prima versione da Releases, e su Mac va ridato una volta l'«Accesso completo al disco».

In fondo alla barra c'è sempre il numero di versione. Aprendolo si vede com'è andata, e si può spegnere tutto: da spenta controlla solo se glielo si chiede, e scarica solo se glielo si dice.

## Decisioni

| Cosa | Scelta | Perché |
|---|---|---|
| Chi fa l'aggiornamento | `tauri-plugin-updater`, quello ufficiale | Firma obbligatoria, e non va scritto a mano |
| Dove stanno le versioni | Releases di GitHub | Il repository è già pubblico, non costa niente e non serve un server |
| Firma su Mac | Un certificato fatto in casa, sempre lo stesso | Senza, a ogni versione macOS vedrebbe un'app diversa e richiederebbe «Accesso completo al disco». Quello di Apple costa 99 $ l'anno: toglierebbe solo l'avviso della prima installazione |
| Password di amministratore | Orbita non la vuole | Se non può scrivere nella sua cartella lo dice, prima di scaricare e di nuovo prima di installare. Su Mac resta un caso che non dipende da lei: vedi «Non provato» |
| Copia di prova dell'app nuova prima di sostituire la vecchia | No | Se l'app nuova non partisse, si reinstalla a mano. Prima di pubblicarlo, il programma si avvia davvero sui due sistemi |
| Copie compilate in casa o dalle pull request | Non si aggiornano e non usano la rete | Non hanno la chiave dentro |

## Chi potrebbe approfittarne

Chi riesce a far installare un aggiornamento falso comanda il computer. Per questo:

| Rischio | Difesa |
|---|---|
| Qualcuno cambia il pacchetto sul server o per strada | La firma non torna e non si installa. Provato: chiave di un altro, un byte cambiato, firma che non è una firma |
| Si rifila una versione vecchia, con un difetto noto, dicendo che è nuova | La firma contiene il numero di versione (`requireSignedVersion`). Provato |
| Un pacchetto usato per compilare ruba la chiave | La chiave non c'è dove si compila: solo in un passaggio dopo, che impacchetta senza far partire script di altri |
| Una pull request di un estraneo legge la chiave | Sta nell'ambiente `rilascio`, che si apre solo da `main`. Il flusso parte solo per quello che è stato inviato a questo repository |
| Un'azione di GitHub di altri viene manomessa | Tutte fissate a un commit preciso |
| La firma non è ancora stata creata, e GitHub apre l'ambiente `rilascio` a tutti i rami | Prima di nominarlo il flusso guarda che esista e sia riservato a `main`; se no si ferma |
| Si crea per sbaglio una firma nuova, e le copie installate restano tagliate fuori | Lo script si ferma se c'è già una versione pubblicata. Il flusso confronta la chiave con quella dell'ultima (`chiave.pub`), e se è diversa non pubblica |
| Si pubblica qualcosa che le Orbita installate rifiuterebbero | Prima di pubblicare ogni file si controlla con un altro programma (`minisign`): chiave e numero di versione |
| Si rilancia un flusso vecchio, e una versione vecchia diventa «l'ultima» | Si guarda quali sono già pubblicate, all'inizio e di nuovo subito prima |
| La pagina dell'app viene ingannata | Può solo chiedere di cercare o di riavviare: non sceglie né l'indirizzo né il file |
| Un pacchetto usato per compilare mette codice cattivo **dentro l'app** | **Resta scoperto**: verrebbe firmato come il resto. Le versioni dei pacchetti sono fissate, e cambiano solo con una modifica che si vede |
| Qualcuno entra nell'account GitHub di chi pubblica, o ruba un accesso che può scrivere su `main` | **Resta scoperto**: potrebbe pubblicare una versione firmata. Servono la verifica in due passaggi e una regola su `main` che accetti solo pull request. Chi vuole di più può chiedere la propria approvazione a ogni versione, nell'ambiente `rilascio` |
| La chiave si perde | Le copie installate non si aggiornano più: se ne crea una nuova e si reinstalla a mano una volta |

## Cosa è stato provato davvero

Con firme usa e getta, sulle macchine di GitHub (macOS 15 e Windows Server 2025), l'app vera installata da un pacchetto vero:

- una versione nuova firmata da un altro si rifiuta, e resta quella di prima;
- quella firmata da noi si scarica, si installa chiudendo e non riapre l'app;
- «Riavvia e aggiorna» installa e riapre la versione nuova;
- su Mac la nuova versione ha la firma intera e per macOS è la stessa app; se la cartella non si può scrivere lo si dice prima di scaricare, senza chiedere la password;
- tutto il flusso di pubblicazione, fino a un passo dal pubblicare.

**Non provato:**

- **La «Gestione app» di macOS.** Se macOS impedisse lo scambio pur lasciando scrivere nella cartella, il programma di Tauri chiederebbe la password di amministratore, e non c'è modo di spegnerlo. Non dovrebbe succedere, perché la versione nuova ha la stessa firma di quella vecchia, ma le macchine di GitHub hanno le protezioni di macOS abbassate (SIP spento) e lì non si vede. Se al primo aggiornamento comparisse, si può annullare: Orbita resta com'era.
- **Se su Windows l'installatore si ferma a metà** dopo «Riavvia e aggiorna»: Orbita non si riapre da sola. Riaprendola a mano, lo dice.
- Che su Mac l'«Accesso completo al disco» resti dopo l'aggiornamento. Le macchine di GitHub lasciano leggere il Cestino a ogni app, anche con il permesso negato apposta: lì non si può distinguere. Dovrebbe restare, perché macOS lega il permesso alla firma e la firma è la stessa; si vedrà al primo aggiornamento sul Mac dell'utente. Se non restasse, l'app lo direbbe come alla prima installazione, e andrebbe ridato.

## Cosa esce dal computer

Una richiesta a `github.com` per leggere `latest.json`, e una per scaricare la versione. Non c'è dentro niente su chi usa Orbita o sui suoi file. Come per ogni sito, GitHub vede l'indirizzo di rete.

## Da fare una volta sola

**Prima di unire questa modifica** serve la firma: senza, il flusso si ferma e non pubblica niente, e dopo averla creata va rilanciato. La crea chi possiede il repository, sul suo computer, con `strumenti/crea-firma.sh`: la mette da sé tra i segreti di GitHub, e non passa da nessun'altra parte.
