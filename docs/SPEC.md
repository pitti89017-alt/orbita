# App di pulizia e cura del PC (Mac e Windows) - Specifiche

Nome provvisorio: **Orbita** (proponimi alternative).

## 0. Istruzioni per Claude Code

- Leggi tutto il documento prima di scrivere codice.
- Prima risposta: architettura, struttura delle cartelle, piano a tappe, rischi e dubbi. Poi aspetta il mio ok.
- Una tappa alla volta. Una tappa è finita solo se i test passano, l'app si avvia e hai detto cosa hai verificato e su quale sistema.
- Non inventare API, comandi o percorsi: controllali nella documentazione ufficiale della versione attuale. Se non puoi verificare, dillo.
- Se una funzione non è fattibile o è rischiosa, spiegalo e proponi un'alternativa. Niente funzioni finte o dati di esempio spacciati per veri.
- Parlami in italiano, in modo semplice.
- Usa le skill adatte: brainstorming, writing-plans, test-driven-development, frontend-design, design-qa, senior-security, verification-before-completion.

## 1. Obiettivo

Un'unica app che mi faccia capire **cosa occupa spazio e perché**, lo liberi **senza rischi**, controlli il malware, tolga il software inutile e mi avvisi prima che il disco si riempia. La uso su più computer, Mac e Windows.

Priorità, in quest'ordine: 1) non perdere mai dati; 2) velocità; 3) chiarezza; 4) estetica.

## 2. Tecnologia

- Tauri 2, motore in Rust, interfaccia React + TypeScript + Tailwind.
- Struttura: `core` (logica comune), `platform/windows`, `platform/macos`, `ui`.
- Indice locale in SQLite.
- Compilazione e test su entrambi i sistemi con GitHub Actions.
- Tutto in locale, nessuna telemetria. Rete solo per aggiornamenti e definizioni antivirus, dichiarata.
- Modalità portatile per Windows, se fattibile.

## 3. Prestazioni (obiettivi da misurare, non da promettere)

- Avvio sotto 1 secondo; a riposo meno di 150 MB di RAM (da verificare con la webview); CPU quasi zero.
- Analisi in parallelo, con risultati parziali subito visibili, pausa e annulla.
- Windows: valuta la lettura diretta della tabella NTFS (richiede amministratore), con scansione normale come ripiego.
- Mac: usa le API di lettura in blocco delle cartelle.
- Scansioni successive incrementali: ricontrolla solo ciò che è cambiato.
- Liste con centinaia di migliaia di file: virtualizzate, mai bloccare l'interfaccia.
- Modalità "delicata" che rallenta la scansione se sto giocando o sono a batteria.
- Un benchmark ripetibile su una cartella di prova generata.

## 4. Gestione dello spazio

### 4.1 Misurare bene
- Distinguere dimensione logica e spazio realmente occupato.
- Non contare due volte hard link; gestire file sparsi, compressi e cloni APFS.
- File solo nel cloud (OneDrive, iCloud, Dropbox): riconoscerli e **non scaricarli** per analizzarli.
- Mostrare anche lo spazio non accessibile o non spiegato, invece di nasconderlo.

### 4.2 Classificare ogni elemento
| Livello | Significato | Comportamento |
|---|---|---|
| Verde | Si ricrea da solo (cache, temporanei) | Selezionabile in blocco |
| Giallo | Probabilmente inutile, da controllare | Si sceglie uno per uno |
| Rosso | Documenti, foto, dati di app | Mai preselezionato |
| Bloccato | Sistema | Non eliminabile |

Ogni voce risponde a: cos'è, chi l'ha creata, quanto pesa, ultima modifica, cosa succede se la tolgo, si può recuperare.

### 4.3 Regole
Le categorie di pulizia stanno in file di regole leggibili e versionati (percorso, sistema, livello, spiegazione, condizioni), non sparse nel codice. Ogni regola ha il suo test.

### 4.4 Cosa analizzare
**Comune:** cache dei browser (senza toccare password, cookie e cronologia se non lo chiedo), cache delle app, file temporanei, log vecchi, rapporti di crash, cestino, installer già usati (.exe, .msi, .dmg, .pkg), archivi già estratti, file grandi e vecchi, cartelle vuote, allegati di chat e posta, registrazioni di schermo e di gioco.

**Sviluppatori:** node_modules di progetti fermi, cartelle di build (target, dist, .next), cache di npm, pnpm, pip, cargo e Gradle, immagini e volumi Docker (volumi in rosso), simulatori e DerivedData di Xcode.

**Giochi:** librerie Steam, Epic e altri, con peso per gioco e ultimo avvio; cache shader; mod e salvataggi sempre in rosso.

**Windows:** pulizia dell'archivio componenti solo con DISM; Windows.old; cache di Windows Update e Ottimizzazione recapito; file di ibernazione (spiegando cosa si perde disattivandolo); punti di ripristino. Non cancellare a mano in WinSxS, non toccare il file di paging.

**Mac:** istantanee locali di Time Machine, backup di iPhone e iPad (in rosso), aggiornamenti scaricati, residui in Library. Non aggirare la protezione di sistema. Se serve "Accesso completo al disco", guidami a concederlo e funziona comunque in modo ridotto senza.

## 5. Download intelligenti

- Divisi per tipo, età, origine (se disponibile) e peso.
- Segnala installer di app già installate, doppioni, file scaricati e mai aperti (solo se il dato è affidabile).
- Riordino in sottocartelle con anteprima e **Annulla**.
- Regole mie facoltative, per esempio: "installer più vecchi di 30 giorni: proponi di eliminarli". Di base propongono soltanto.

## 6. Doppioni e foto

- Confronto a passi: dimensione, poi hash parziale, poi hash completo.
- Scelta del file da tenere, con regole (più vecchio, cartella preferita); almeno una copia resta sempre.
- Foto simili (non identiche) in una sezione separata, con confronto affiancato e nessuna preselezione.
- Librerie Foto e database di altre app: mai toccati dall'interno.

## 7. App e residui

- Elenco con peso totale (app + dati + cache), ultimo utilizzo se disponibile, editore.
- Disinstallazione con il programma ufficiale di rimozione, poi ricerca dei residui con conferma.
- Windows: app preinstallate divise in "sicure da togliere", "dipende da te", "non toccare" (Store, componenti di sistema, WebView2, framework), con ripristino.
- Aggiornamenti delle app tramite winget su Windows; su Mac tramite Homebrew se presente.

## 8. Avvio e processi

- Programmi all'avvio, servizi e attività pianificate: disattivare, mai cancellare, con ripristino.
- Su Mac mostra LaunchAgents e LaunchDaemons; dove il sistema non lo permette, apri le Impostazioni.
- Uso di CPU, RAM, disco e rete per processo, con spiegazione dei processi noti.
- Niente "acceleratori di RAM" né pulitori del registro: non voglio funzioni inutili o rischiose.

## 9. Sicurezza e malware

- Windows: Microsoft Defender (scansione rapida, completa, di una cartella; cronologia delle minacce). Se c'è un altro antivirus, rilevalo e dillo.
- Mac: ClamAV installato a parte, con aggiornamento delle definizioni. Chiarisci che non sostituisce le protezioni di Apple.
- Controllo di: elementi sospetti all'avvio, programmi non firmati, estensioni del browser e relativi permessi, stato di firewall, cifratura del disco e aggiornamenti di sistema.
- Un sospetto non è una certezza: spiega il motivo, metti in quarantena (reversibile), non eliminare subito.
- Nessun file inviato a servizi online senza mio consenso esplicito.

## 10. Migliorie

- **Simulatore:** "se pulisci questo, recuperi X GB".
- **Obiettivo:** "mi servono 30 GB" e l'app propone la combinazione più sicura.
- **Storico:** grafico dello spazio nel tempo e "cosa è cresciuto dall'ultima volta".
- **Previsione:** "di questo passo il disco si riempie tra circa N settimane", solo con dati sufficienti.
- **Avvisi:** sotto una soglia scelta da me, poco frequenti.
- **Pulizia programmata:** solo categorie verdi, disattivata di base.
- **Archiviazione:** sposta file vecchi su disco esterno, verifica la copia con hash, poi libera l'originale.
- **Salute del disco:** dati SMART dove disponibili; batteria e temperature se leggibili in modo affidabile.
- **Report** esportabile prima/dopo.
- **Profili:** Semplice ed Esperto.
- **Ricerca** istantanea tra i file indicizzati e palette comandi (Ctrl/Cmd+K).
- **Modalità prova:** mostra tutto quello che farebbe senza toccare nulla.

## 11. Regole sulle cancellazioni (obbligatorie)

1. Sequenza: analisi, selezione, anteprima, conferma, esecuzione, riepilogo.
2. Di base si va nel cestino. Spiega che lo spazio si libera solo svuotandolo.
3. Azioni irreversibili: conferma separata.
4. Elenco di percorsi protetti controllato nel motore Rust, non solo nell'interfaccia.
5. Non seguire link simbolici o junction; ricontrollare il file subito prima di eliminarlo.
6. Saltare i file in uso, senza forzare.
7. Privilegi di amministratore solo per la singola operazione, in un processo separato con comandi limitati.
8. I nomi dei file non diventano mai pezzi di comandi di shell.
9. Registro di ogni azione e funzione Annulla dove possibile.
10. Test solo in cartelle di prova o macchine virtuali.

## 12. Design

Deve sembrare un prodotto di alto livello con un'identità sua.

- Tema scuro profondo più tema chiaro; un accento luminoso; colori dei livelli coerenti e sempre con testo o icona.
- **Home:** grande "orbita" animata con lo spazio diviso per categoria, GB recuperabili in grande, un pulsante "Analizza".
- **Mappa:** vista a bolle o a rettangoli, zoom fluido dentro le cartelle, percorso sempre visibile.
- **Scansione:** particelle e contatori che salgono con dati veri.
- **Fine pulizia:** animazione breve con lo spazio liberato.
- Barra laterale, vetro e profondità con misura, tipografia forte, icone coerenti.
- 60 fps, "riduci movimento" rispettato, tastiera e lettori di schermo, contrasto WCAG AA.
- Stati di caricamento, vuoto, errore e permesso mancante curati.
- Prima mostra 3 direzioni grafiche navigabili e aspetta la mia scelta.

## 13. Tappe

| Tappa | Contenuto | Finita quando |
|---|---|---|
| 0 | Piano e 3 direzioni grafiche | ho scelto |
| 1 | Analisi disco e mappa (sola lettura) | i totali tornano con quelli del sistema, differenze spiegate |
| 2 | Regole, pulizia sicura, cestino, registro | test sui percorsi protetti superati |
| 3 | Download e doppioni | nessun caso in cui sparisce l'ultima copia |
| 4 | App, residui, avvio | disattivazione e ripristino provati |
| 5 | Sicurezza e malware | provato con il file di test EICAR |
| 6 | Storico, avvisi, obiettivo, archiviazione | dati veri, copia verificata |
| 7 | Rifinitura, installer, aggiornamenti | installata da zero su Mac e Windows |

Nota per la distribuzione: senza firma digitale, Windows e macOS mostrano avvisi all'installazione. Per uso personale valuta se la firma serve, e avvisami di eventuali costi.
