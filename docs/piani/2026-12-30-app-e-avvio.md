# Le app e l'avvio (0.7.0 e 0.8.0)

> Per chi esegue: skill `executing-plans` e `test-driven-development`; per la pagina `frontend-design`; sui lavori 3, 4, 5 e 9 `senior-security`; alla fine di ogni consegna `design-qa` e `requesting-code-review`. Le caselle segnano l'avanzamento. Un commit per lavoro.

**Obiettivo:** vedere quanto pesa ogni app, disinstallarla senza lasciare avanzi e senza perdere dati, e spegnere quello che parte da solo, potendolo riaccendere.

**Specifica:** `docs/SPEC.md` §7, §8, §11. È la **tappa 4**, fatta prima della 3 (Download e doppioni).

**Architettura:** una voce nuova, «App», con due parti: «Installate» (0.7.0) e «All'avvio» (0.8.0). Sul Mac si riusano il Cestino e il Registro della pulizia: quello che si toglie si può rimettere a posto. Su Windows disinstalla il programma ufficiale di ogni app.

## Scelte proposte, da approvare con il piano

1. **Due consegne.** Prima la 0.7.0 con le app, poi la 0.8.0 con l'avvio.
2. **Orbita sposta solo quello che porta il nome interno dell'app** (per esempio `com.tinyspeck.slackmacgap`). Le cartelle col solo nome visibile («Slack», «Code») si vedono con il loro peso, ma c'è «Mostra nel Finder»: indovinare dal nome può portare via i dati di un'altra app.
3. **Di un'app si propongono già spuntati:** l'app, le cache, i registri e le finestre salvate. **Dati e impostazioni no:** lì possono esserci account e progetti, e si spuntano a mano.
4. **Si va sempre nel Cestino.** Niente eliminazione diretta.
5. **Le app di Apple non si toccano** e non compaiono nell'elenco.
6. **All'avvio si spegne, non si cancella.** Sul Mac solo le voci tue; quelle di sistema e gli «Elementi login» si aprono nelle Impostazioni. Su Windows Orbita mostra le voci e apre le Impostazioni, perché Windows non dice come spegnerle da fuori.
7. **Dopo, non qui:** consumo di processore e memoria per programma, aggiornamenti con Homebrew e winget, app preinstallate di Windows, app del Microsoft Store, servizi e attività pianificate di Windows.

## Regole valide per tutto

- «Tutto in locale, nessuna telemetria.»
- **Vietato tutto quello che non è permesso.** Il permesso nuovo vale solo per l'app scelta e i posti elencati nel lavoro 3.
- Sequenza della SPEC: analisi, selezione, anteprima, conferma, esecuzione, riepilogo.
- Niente si forza: app aperta o permesso negato vuol dire saltare e dirlo.
- Nessuna dipendenza nuova. Niente `cargo fmt`. Testi in italiano, apostrofo ’.

## Verificato, e da provare

| Cosa | Fonte |
|---|---|
| Se l'app ha un suo programma di rimozione è la via migliore; se no si trascina nel Cestino. Le app di macOS non si possono togliere | [Apple](https://support.apple.com/en-us/102610) |
| Cache in una cartella col nome interno dell'app; dati in Application Support; contenitori in Containers | [Apple, guida al file system](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html) |
| macOS ha un permesso, «Gestione app», per aggiornare o eliminare le altre app | [Apple](https://support.apple.com/en-afri/guide/platform-support/supae21a43c8/26/web/26) |
| Ultimo utilizzo: `kMDItemLastUsedDate`, che macOS aggiorna da sé | [Apple](https://developer.apple.com/documentation/coreservices/kmditemlastuseddate) |
| `launchctl disable` spegne una voce anche dopo il riavvio, `enable` la riaccende. L'uscita di `launchctl print` non va letta dai programmi | [manuale di launchctl](https://keith.github.io/xcode-man-pages/launchctl.1.html) (copia del manuale di Apple) |
| Le Impostazioni degli «Elementi login» si aprono con `openSystemSettingsLoginItems` | [Apple](https://developer.apple.com/documentation/servicemanagement/smappservice/opensystemsettingsloginitems()) |
| Windows: le app installate sono sotto le chiavi `Uninstall`; quelle con `SystemComponent` a 1 non si mostrano | [Microsoft](https://learn.microsoft.com/en-us/windows/win32/msi/uninstall-registry-key), [ARPSYSTEMCOMPONENT](https://learn.microsoft.com/en-us/windows/win32/msi/arpsystemcomponent) |
| Windows: cosa parte all'avvio sta nelle chiavi `Run`; la pagina delle Impostazioni è `ms-settings:startupapps` | [chiavi Run](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys), [ms-settings](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings) |
| **Da provare:** se macOS lascia spostare a Orbita un'altra app e il suo contenitore, e con quale messaggio | lavoro 4, sul Mac dell'utente |
| **Da provare:** le cartelle `Saved Application State`, `HTTPStorages`, `WebKit`, e la forma di `launchctl print-disabled`. Non sono in una guida di Apple | lavoro 0 |
| **Da provare:** tutto Windows su un PC vero. Si prova solo sulle macchine di GitHub | |

## Cosa può andare storto

1. Un'app dichiara il nome interno di un'app di Apple o di un'altra: **nessun suo residuo** (lavoro 3).
2. Due copie della stessa app: toglierne una non porta via i dati (lavoro 3).
3. L'app è un collegamento, o sta su un disco esterno: non si tocca (lavoro 3).
4. L'app è aperta: «Chiudila prima», e non si tocca niente (lavoro 4).
5. macOS rifiuta (permesso «Gestione app», o app installata con la password): **niente a metà**, e c'è «Mostra nel Finder» (lavoro 4).
6. Una voce spenta che l'app rimette da sola: Orbita mostra lo stato riletto, non quello che ricorda (lavoro 8).

## Lavoro 0. Cosa c'è sul tuo Mac

Comandi che leggono soltanto. Non bloccano l'inizio dei lavori 1-3.

```bash
ls ~/Library/LaunchAgents /Library/LaunchAgents /Library/LaunchDaemons
```

```bash
launchctl print-disabled gui/$(id -u) | head -15
```

```bash
ls ~/Library/HTTPStorages ~/Library/Saved\ Application\ State ~/Library/WebKit | head -30
```

- [ ] Con l'esito: confermare i posti del lavoro 3 e come leggere lo stato nel lavoro 8.

## Consegna A: le app (0.7.0)

### Lavoro 1. L'elenco

**File:** `crates/platform-macos/src/installate.rs`, `crates/platform-windows/src/installate.rs`, `crates/platform/src/lib.rs`.

Ogni app: nome, nome interno, editore, versione, dove sta, ultimo utilizzo (solo Mac; su Windows «non disponibile»). Mac: `/Applications` e `~/Applications`, anche nelle sottocartelle di un livello. Editore dalla firma; se non si legge, dal copyright dichiarato.

- [x] Test `trova_le_app_anche_in_una_sottocartella`, su cartelle finte.
- [x] Test `le_app_di_apple_e_orbita_non_ci_sono`.
- [x] Test `un_info_plist_rotto_non_ferma_l_elenco`.
- [x] Windows: test `le_voci_nascoste_non_si_mostrano`, con chiavi scritte apposta.

### Lavoro 2. Quanto pesa

**File:** `crates/core/src/app/residui.rs`.

Peso = app più le cartelle del lavoro 3 che esistono. L'elenco compare subito; i pesi arrivano dopo, con il motore di scansione di sempre.

- [x] Test `il_peso_conta_app_e_residui_una_volta_sola`.
- [x] Test `si_puo_annullare_mentre_misura`.

### Lavoro 3. Il permesso stretto

**File:** `crates/core/src/pulizia/protetti.rs` (motivo nuovo), test in `crates/core/tests/disinstalla.rs`.

Si apre solo l'app scelta, e per il suo nome interno `<id>` solo: `Application Support/<id>`, `Caches/<id>`, `Preferences/<id>.plist`, `Containers/<id>`, `Saved Application State/<id>.savedState`, `HTTPStorages/<id>`, `WebKit/<id>`, `Logs/<id>`, e in `LaunchAgents` i file che avviano un programma dentro quell'app. **Group Containers mai:** li dividono più app dello stesso editore.

`<id>` vale solo se: ha la forma `a.b.c`, non comincia con `com.apple.`, non è quello di Orbita, e lo ha **una sola** app installata.

- [x] Test `si_apre_solo_quello_dell_app_scelta`: il resto di Library resta vietato come prima.
- [x] Test `un_nome_interno_strano_non_apre_niente`: vuoto, `..`, con `/`, di Apple, di Orbita, con `*`.
- [x] Test `due_app_con_lo_stesso_nome_interno_niente_residui`.
- [x] Test `un_collegamento_non_si_segue`.
- [x] I test dei percorsi protetti che ci sono già **non cambiano**.
- [ ] `senior-security` e un revisore separato su questo lavoro. *(Il revisore separato è stato quello di tutto il ramo, non uno solo per questo lavoro.)*

### Lavoro 4. Disinstallare sul Mac

**File:** `crates/core/src/app/disinstalla.rs`, `app/src/app.rs`.

Anteprima, conferma, poi **prima l'app**: se non si sposta, i residui restano dove sono. Ogni voce nel Registro, con «Rimetti a posto». Se accanto o dentro c'è un programma di rimozione, si propone quello.

- [x] Test `se_l_app_non_si_sposta_i_residui_restano`.
- [x] Test `con_l_app_aperta_non_si_tocca_niente`.
- [x] Test `quello_che_ho_tolto_si_rimette_a_posto`.
- [x] Prova col Cestino vero sulla macchina Mac di GitHub, con un'app finta.
- [x] Sul tuo Mac, con la 0.7.0 pubblicata: un'app che non ti serve, per vedere cosa chiede macOS. Si vede solo lì; se rifiuta in un modo non previsto, si corregge subito dopo. Provata: «va tutto».

### Lavoro 5. Disinstallare su Windows

**File:** `crates/platform-windows/src/installate.rs`, `app/src/app.rs`.

Orbita avvia il programma di rimozione dell'app: per i pacchetti MSI `msiexec /x {codice}`, per gli altri il comando scritto da chi l'ha installata, **senza passare da una shell** e dopo avertelo mostrato. I permessi li chiede Windows. Dopo, se la cartella di installazione c'è ancora ed è nella tua cartella, si propone per il Cestino; le altre si aprono in Esplora file.

- [x] Test `il_comando_si_divide_come_fa_windows`: percorsi con spazi e virgolette.
- [x] Test `un_codice_msi_strano_non_si_lancia`.
- [x] Prova sulla macchina Windows di GitHub con un programma di rimozione finto.

### Lavoro 6. La pagina

**File:** `ui/src/app/`, `ui/src/App.tsx`, `ui/src/motore.ts`.

Elenco dal più pesante, con icona (Mac; su Windows una uguale per tutte), editore, ultimo utilizzo e peso. Scegliendone una: cosa si toglie, spuntato o no, con il perché. Stati di caricamento, vuoto, errore e permesso mancante. Stessa identità delle altre pagine; prima di disegnarla guardo tre o quattro programmi veri che fanno la stessa cosa.

- [x] Test sui componenti, poi schermate a 1120×760 e 720×560, chiaro e scuro, con axe e tastiera.

### Lavoro 7. Consegna 0.7.0

- [x] Versione, `README.md`, `docs/design.md`; tutti i controlli; revisione del ramo; pull request. **Si unisce solo con il tuo ok.**

## Consegna B: all'avvio (0.8.0)

### Lavoro 8. Cosa parte da solo sul Mac

**File:** `crates/platform-macos/src/avvio.rs`.

Voci di `~/Library/LaunchAgents`, `/Library/LaunchAgents`, `/Library/LaunchDaemons`: nome, di quale app è, accesa o spenta. Se lo stato non si legge: «stato non noto», e il tasto non c'è.

- [x] Test `di_quale_app_e_una_voce`, dal programma che avvia.
- [x] Test `uno_stato_che_non_capisco_resta_non_noto`.

### Lavoro 9. Spegnere e riaccendere

**File:** `crates/platform-macos/src/avvio.rs`, `crates/core/src/pulizia/registro.rs`.

Solo le voci dell'utente, con `launchctl disable` ed `enable`. Vale dal prossimo accesso: quello che è acceso adesso non si ferma. Nessun file si modifica o si cancella. Ogni cambio va nel Registro, con «Riaccendi».

- [x] Test `le_voci_di_sistema_non_si_spengono_da_qui`.
- [x] Test `il_nome_di_una_voce_non_diventa_un_comando`.
- [x] Sulla macchina Mac di GitHub: spegnere una voce finta, rileggere, riaccendere.

### Lavoro 10. Windows

- [x] Elenco da `Run` e dalle cartelle di esecuzione automatica, e il tasto «Apri Avvio nelle Impostazioni». Nessuno stato e nessun interruttore.

### Lavoro 11. La parte «All'avvio» e consegna 0.8.0

- [x] Elenco con interruttori, «Apri Elementi login», schermate come nel lavoro 6, poi come il lavoro 7.

## Finita quando

Sul tuo Mac disinstalli un'app, la rimetti a posto dal Registro, spegni una voce all'avvio e la riaccendi.
