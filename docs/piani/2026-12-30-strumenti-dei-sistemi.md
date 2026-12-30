# Tappa 2c: gli strumenti dei sistemi

> Per chi esegue: skill `executing-plans` e `test-driven-development`. Le caselle segnano l'avanzamento. Un commit per lavoro.

**Obiettivo:** liberare lo spazio che non sta in file da spostare: istantanee di Time Machine, Docker, simulatori di Xcode, vecchi aggiornamenti di Windows, ibernazione. Si usano solo i comandi di chi ha fatto quelle cose. **Niente passa dal Cestino e niente si può rimettere a posto**: per questo ogni azione ha la sua conferma.

**Specifica:** `docs/SPEC.md`, §4.2, §4.3, §4.4, §10 (modalità prova), §11, soprattutto §11.3 «Azioni irreversibili: conferma separata», §11.7 «Privilegi di amministratore solo per la singola operazione, in un processo separato con comandi limitati», §11.8. **Prima:** `docs/piani/2026-12-28-tappa-2.md`. **Grafica approvata:** `design/tappa-0-v3`, che ha già queste voci e i loro colori.

**Architettura:** un elenco chiuso di azioni, scritto nel motore. La finestra manda il numero di una riga, mai un comando o un nome. Il motore rilegge la situazione, scrive nel diario cosa sta per fare, lancia il programma del sistema con argomenti fissi, poi rilegge e misura lo spazio tornato davvero.

**Due consegne**, ognuna provata dall'utente prima di andare avanti:
- **2c-1, Mac e Docker (0.5.0).** Istantanee, simulatori, Docker. Senza amministratore.
- **2c-2, Windows (0.6.0).** Archivio dei componenti e ibernazione con l'amministratore; per il resto Orbita mostra quanto pesa e apre la pagina giusta di Windows.

## Scelte proposte, da approvare con il piano

1. **Prima il Mac e Docker, poi Windows.** La parte Windows aspetta un PC vero: sulle macchine di GitHub mancano l'ibernazione e la finestra del permesso.
2. **I volumi di Docker si vedono e basta.** Restano rossi e senza tasto: dentro può esserci l'unica copia di un database. Si tolgono da Docker.
3. **Orbita non gira mai come amministratore.** Su Windows chiede il permesso per il programma di Microsoft, non per sé. Orbita sta nella cartella dell'utente: se girasse con quei poteri, un programma che ne sostituisse il file li avrebbe anche lui.
4. **Windows.old e gli altri avanzi degli aggiornamenti li toglie Windows.** Microsoft indica solo la pagina delle Impostazioni: Orbita dice quanto pesano, cosa si perde, e la apre.
5. **I dischi esterni passano a una consegna loro.** Il piano della tappa 2 li metteva qui, ma riguardano l'analisi e l'indice, non gli strumenti dei sistemi.

## Regole valide per tutto

- «I nomi dei file non diventano mai pezzi di comandi di shell.» Nessuna shell. Programmi con il percorso assoluto, argomenti fissi. L'unica parte che cambia è un identificativo riletto dal sistema e controllato lettera per lettera: una data, un UUID, un `sha256:`.
- **Niente diario, niente azione.** Come per il registro: se non si riesce a scrivere, non si fa.
- **Mai forzare.** Se il sistema rifiuta, Orbita riporta il motivo e si ferma. Mai `force`, `/ResetBase`, `prune` generici o `sudo`.
- **Non si interrompe un comando a metà.** Si può smettere di guardare, ma il programma finisce da solo.
- Prima si mostra solo quello che il sistema sa davvero. Un peso che non si conosce si dice che non si conosce. Dopo si mostra lo spazio misurato, non quello promesso.
- Una cosa per volta: niente voci di questa pagina insieme a quelle che vanno nel Cestino.
- La Modalità prova vale anche qui: mostra tutto e non lancia niente.
- «Test solo in cartelle di prova o macchine virtuali.» I test con i comandi veri partono solo sulle macchine di GitHub (`ORBITA_STRUMENTI_VERI=1`).
- Nessuna dipendenza nuova da scaricare.

## Verificato, e da provare

Le prove sono del 30 dicembre 2026, su macchine usa e getta di GitHub: macOS 15.8.3 e 26.7.3, Windows Server 2025, Windows 11 (26200) e Ubuntu 24.04. Le istruzioni di `tmutil`, `diskutil`, `simctl`, `dism` e `powercfg` sono quelle che stanno dentro il sistema.

| Cosa | Fonte |
|---|---|
| Mac: "deletelocalsnapshots {mount_point \| date}: If a date is specified, delete all local Time Machine snapshots on all mounted disks for the specified date". Le voci che vogliono l'amministratore lo dicono, e questa no | `man tmutil` su macOS 26.7.3 |
| Mac: le istantanee durano 24 ore, più quella dell'ultimo backup riuscito, che resta finché non serve spazio | [Apple](https://support.apple.com/en-us/102154) |
| Mac: a volte macOS non le toglie anche se lo spazio serve | racconto con prove su macOS 26.6.2, [Eclectic Light](https://eclecticlight.co/2026/08/27/why-can-purging-snapshots-fail/); non è una fonte di Apple |
| Mac: quanto pesa un'istantanea non lo dice nessun comando ufficiale. Utility Disco mostra una «dimensione privata» e sa eliminarle | [Apple](https://support.apple.com/guide/disk-utility/view-apfs-snapshots-dskuf82354dc/mac) |
| Mac: con una data che non esiste `tmutil` dà l'errore 70, con un testo a caso il 22. Senza istantanee l'elenco ha solo l'intestazione, e l'esito è 0 | misurato |
| **Da provare (Mac dell'utente), prima di scrivere il codice:** togliere un'istantanea vera da utente normale. Sulle macchine di GitHub non se ne può creare nessuna, nemmeno con l'amministratore: errore 73, probabilmente perché Time Machine non ha un disco | Lavoro 0 |
| Mac: `simctl runtime delete UUID` funziona da utente normale. Un sistema dichiarato da 4,9 GB ne ha liberati 7,3, perché se ne va anche la sua cache | misurato |
| Mac: dopo aver tolto un sistema, i suoi simulatori restano sul disco ma non sono più disponibili | misurato |
| Mac: "If runtime is a disk image any booted simulators are shutdown" | `simctl help runtime` |
| Mac: con i soli strumenti da riga di comando `simctl` non c'è (errore 72). Apple documenta solo il tasto in Xcode, Impostazioni, Components | misurato, [Apple](https://developer.apple.com/documentation/xcode/downloading-and-installing-additional-xcode-components) |
| **Da provare:** un Mac senza nessuno strumento di Xcode. `xcode-select -p` deve rispondere con un errore e non aprire finestre | le macchine di GitHub ce li hanno tutti |
| Docker: il motore risponde su un socket del computer. Una richiesta `HTTP/1.0` riceve la risposta intera, senza librerie. `GET /system/df` dà pesi in byte e quanti contenitori usano ogni immagine | misurato con Docker 28.0.4, [API di Docker](https://github.com/moby/moby/blob/master/api/docs/v1.51.yaml) |
| Docker: `DELETE /images/{id}` senza `force` rifiuta un'immagine usata, anche da un contenitore fermo: errore 409, con il motivo | misurato |
| Docker: il programma `docker` può essere collegato a un altro computer (`DOCKER_HOST`). Con il socket locale non può succedere: Orbita non pulisce per sbaglio un server | misurato: con la variabile impostata, `docker context inspect` dà l'indirizzo remoto |
| Docker: con il deposito vecchio un'immagine costruita qui non ha `RepoDigests`. **Con quello nuovo ce l'ha anche lei**, e quel segno non vale più: l'origine la dice `Identity`, dalla versione 1.53 dell'API | misurato con Docker 29.10.2. Corretto mentre si scriveva il codice |
| Docker: il peso di un'immagine (`Size - SharedSize`) comprende i pezzi che ha in comune con la cache delle compilazioni. Una da 60 MB ne ha liberati 30 | misurato: se c'è cache in comune si dice «fino a» |
| Docker: i volumi "are never removed automatically, because to do so could destroy data" | [Docker](https://github.com/docker/docs/blob/main/content/manuals/engine/manage-resources/pruning.md) |
| Docker su Mac: "It might take a few minutes to reclaim space on the host" | [Docker](https://github.com/docker/docs/blob/main/content/manuals/desktop/troubleshoot-and-support/faqs/macfaqs.md) |
| Docker su Windows ascolta su `\\.\pipe\docker_engine`; Docker Desktop su Mac su `~/.docker/run/docker.sock` | [Docker](https://github.com/moby/moby/blob/master/client/client_windows.go), [permessi su Mac](https://github.com/docker/docs/blob/main/content/manuals/desktop/setup/install/mac-permission-requirements.md) |
| **Da provare:** Docker Desktop vero, su Mac e su Windows. Su Windows il disco virtuale di solito cresce e non si restringe: lo spazio torna a Docker, non al computer | racconti nei forum e in Microsoft Q&A, nessuna pagina ufficiale letta |
| Windows: `StartComponentCleanup` toglie subito le versioni vecchie dei componenti, senza i 30 giorni di attesa del sistema. Con `/ResetBase` gli aggiornamenti non si possono più disinstallare | [Microsoft](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder?view=windows-11) e la guida di `dism /?` |
| Windows: anche solo per sapere quanto pesa, DISM vuole l'amministratore: senza dà l'errore 740 | misurato |
| Windows: la pulizia può liberare quasi niente, perché il sistema la fa già da solo: 143 MB su Windows Server 2025, 6 MB su Windows 11. Dopo, DISM diceva ancora «Cleanup Recommended: Yes»: quell'avviso non si riporta | misurato |
| Windows: per dire quanto pesa l'archivio DISM ci ha messo 68 secondi, e 287 su Windows 11 | misurato |
| Windows: Windows.old si toglie da Impostazioni, Sistema, Archiviazione, File temporanei. Windows lo elimina comunque dopo dieci giorni, e dopo non si torna più alla versione di prima | [Microsoft](https://support.microsoft.com/en-us/windows/deployment/install-upgrade/delete-your-previous-version-of-windows) |
| Windows: le pagine si aprono con `ms-settings:storagerecommendations`, `ms-settings:storagesense`, `ms-settings:delivery-optimization` | [Microsoft](https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/develop/launch/launch-settings.md) |
| Windows: `powercfg /hibernate off` toglie `hiberfil.sys`, `on` lo rimette. "You may lose data if you make hibernation unavailable and a power loss occurs while the hybrid sleep setting is turned on" | [Microsoft](https://github.com/MicrosoftDocs/SupportArticles-docs/blob/main/support/windows-client/setup-upgrade-and-drivers/disable-and-re-enable-hibernation.md) |
| Windows: `ShellExecuteExW` con `runas` fa chiedere il permesso al sistema. Se l'utente dice no risponde `ERROR_CANCELLED`. Il codice 3010 vuol dire «riavvia per finire» | [Microsoft](https://github.com/MicrosoftDocs/sdk-api/blob/docs/sdk-api-src/content/shellapi/nf-shellapi-shellexecuteexw.md), [codici](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/Debug/system-error-codes--1700-3999-.md) |
| **Da provare (PC vero):** l'ibernazione, che sulle macchine di GitHub non esiste, e la finestra con cui Windows chiede il permesso | serve un PC |

Le pagine di learn.microsoft.com, support.microsoft.com, support.apple.com ed eclecticlight.co da qui non si aprono: quelle citate le ho lette solo nei risultati di ricerca. Vanno rilette per intero prima di scrivere i testi dell'app.

## Cosa si vede, e cosa si può togliere

| Voce | Livello | Quanto pesa | Cosa perdi | Consiglio |
|---|---|---|---|---|
| Mac, istantanee di Time Machine | Giallo | non si sa prima | Le versioni di quel momento dei tuoi file, comprese quelle cancellate dopo. I backup sul disco esterno restano | Di solito macOS le toglie da solo dopo 24 ore: utile se ti serve spazio adesso, o se sono più vecchie |
| Mac, simulatori che Xcode non può più avviare | Giallo | esatto | Le app e i dati di prova che contengono | Togli |
| Mac, altri simulatori | Giallo | esatto | Lo stesso | Guarda tu: da quanto è fermo si sa solo se Xcode lo dice |
| Mac, sistemi simulati (iOS, tvOS, watchOS, visionOS) | Giallo | almeno | I suoi simulatori non si avviano finché non lo riscarichi da Xcode | Guarda tu |
| Mac, backup di iPhone e iPad | Rosso, senza tasto | quello letto dall'analisi | Il backup: se il telefono si rompe non puoi ripristinarlo da qui | Si tolgono dal Finder |
| Docker, cache delle compilazioni | Verde | esatto | La prossima compilazione riparte da zero | Togli, se pesa |
| Docker, immagini non usate | Giallo | almeno (la parte non divisa con altre) | Si riscaricano quando servono, se ci sono ancora dove le hai prese | Togli, se pesano. Docker non dice da quanto sono ferme |
| Docker, immagini non usate **costruite qui** | Giallo | almeno | Va rifatta: non c'è un posto da cui riscaricarla | Guarda tu |
| Docker, contenitori fermi e volumi | Rosso, senza tasto | esatto | Dati che possono non esistere altrove | Si tolgono da Docker |
| Windows, archivio dei componenti | Giallo | non si sa prima | Le versioni vecchie dei componenti che Windows terrebbe ancora per 30 giorni | Lascia fare a Windows: spesso libera poco |
| Windows, file di ibernazione | Giallo | esatto | L'ibernazione e l'avvio rapido. Si può riattivare | Tieni, sui portatili |
| Windows.old, aggiornamenti, Ottimizzazione recapito | Giallo, si apre Windows | quello letto dall'analisi | Non torni alla versione di prima | Windows li toglie da solo |
| Windows, punti di ripristino | Rosso, si apre Windows | non si sa | Non torni indietro dopo un problema | Tieni |

## Punti da guardare nella revisione

1. Lo strumento non c'è, è spento o è rotto: la riga sparisce o dice cosa fare. Orbita non accende Docker, non installa Xcode e non fa comparire finestre di altri.
2. La situazione cambia tra l'anteprima e la conferma: l'immagine adesso è in uso, l'istantanea non c'è più. Non si fa, e si dice.
3. Lo spazio non torna: è normale per le istantanee vicine tra loro e per Docker. Il riepilogo dice il numero vero, anche se è zero.
4. L'utente dice no all'amministratore: non è un errore. Non è cambiato niente.
5. Orbita si chiude a metà: alla riapertura il diario dice se il comando è arrivato in fondo.

---

## Consegna 2c-1: Mac e Docker (0.5.0)

### Lavoro 0. Una prova sul Mac dell'utente
Tre comandi nel Terminale, incollati dall'utente. I primi due leggono soltanto. Il terzo toglie una sola istantanea, con la sua data, dopo il suo ok.
```bash
tmutil listlocalsnapshotdates /
diskutil apfs listSnapshots /System/Volumes/Data
tmutil deletelocalsnapshots AAAA-MM-GG-HHMMSS
```
Si guarda se basta l'utente normale, quanto spazio torna e dopo quanto.
- [ ] Se basta: si fa il lavoro 5 com'è scritto.
- [ ] Se serve l'amministratore, o macOS rifiuta: nel lavoro 5 Orbita le mostra e apre Utility Disco, senza tasto «Togli…».
- [ ] Se non ce n'è nessuna perché Time Machine è spento: si decide con l'utente se vale la pena.

### Lavoro 1. Lanciare un programma del sistema
**File:** `crates/platform/src/comando.rs`; `crates/platform-macos/src/dettagli.rs` passa a usarlo.

**Produce:** `pub fn lancia(programma: &Path, argomenti: &[&str], pazienza: Duration) -> Result<Uscita, Guasto>`, con `Uscita { codice: i32, testo: Vec<u8>, errori: Vec<u8> }` e `Guasto { NonCe, Lento, Altro(io::Error) }`. Ambiente vuoto tranne `HOME`, `TMPDIR` e `LANG=C`, ingresso chiuso, al massimo 16 MB di risposta. Finita la pazienza, una lettura si ferma; un'azione no: si smette di aspettarla e il diario resta su `Previsto`.
- [ ] Test `il_percorso_deve_essere_assoluto`, `una_risposta_piu_grande_del_tubo_non_blocca`, `una_lettura_lenta_si_ferma`, `un_azione_lenta_arriva_in_fondo`.
- [ ] Test `un_argomento_con_spazi_e_virgolette_resta_uno`: arriva identico, perché non c'è una shell.

### Lavoro 2. Le azioni e le loro regole
**File:** `crates/platform/src/strumento.rs`, `crates/core/src/strumenti/mod.rs`, `regole/strumenti.toml`.

**Produce:**
```rust
pub enum Azione { Istantanea(Data), Simulatore(Uuid), SistemaSimulato(Uuid), ImmagineDocker(Sha256), CacheDocker, Componenti, IbernazioneSpenta, IbernazioneAccesa }
pub enum Peso { Esatto(u64), Almeno(u64), NonSiSa }
pub struct Trovata { pub azione: Option<Azione>, pub regola: &'static str, pub nome: String, pub peso: Peso, pub quando: Option<i64> }
pub trait Strumento: Send + Sync { fn guarda(&self) -> Lettura; fn fai(&self, a: &Azione) -> Result<(), Rifiutata>; }
```
`Data`, `Uuid` e `Sha256` si creano solo da un testo che ha esattamente quella forma. `azione: None` vuol dire che si vede e basta. In `strumenti.toml` ogni voce ha `id`, `livello`, `nome`, `chi`, `se_tolgo`, `fonte`, come le altre regole.
- [ ] Test `un_identificativo_strano_non_diventa_un_azione`: opzioni (`--all`), spazi, barre, a capo, testo troppo lungo.
- [ ] Test `il_rosso_non_ha_azione` e `ogni_azione_ha_la_sua_regola_e_la_sua_fonte`.

### Lavoro 3. Il diario
**File:** `crates/core/src/strumenti/diario.rs`, nella cartella dei dati, `strumenti.db`.

Un archivio **nuovo**, non una tabella in più nel registro: `registro.db` sa dove sono le cose nel Cestino, e cambiarne la versione impedirebbe a una Orbita più vecchia di rimetterle a posto.

**Produce:** `Diario { apri(&Path) -> Result<Diario, Guasto>; annota(&mut self, &Trovata, liberi: u64) -> Result<u64, Guasto>; segna(&mut self, u64, Esito, liberi: u64) -> Result<(), Guasto>; voci(&self) -> Result<Vec<Fatta>, Guasto>; riconcilia(&mut self, &dyn Fn(&Azione) -> Option<bool>) -> Result<(), Guasto> }`, con `Esito { Previsto, Fatta, Rifiutata, NonSo }`.
- [ ] Test `interrotto_a_meta_si_guarda_se_c_e_ancora`: se la cosa non c'è più è `Fatta`, se c'è è `Rifiutata`, se non si può guardare è `NonSo`.
- [ ] Test `diario_bloccato_non_si_lancia_nulla`.

### Lavoro 4. L'esecuzione
**File:** `crates/core/src/strumenti/esecuzione.rs`.

**Produce:** `pub fn usa(scelte: &[Trovata], strumento: &dyn Strumento, diario: &mut Diario, liberi: &dyn Fn() -> io::Result<u64>, avanza: &dyn Fn(usize)) -> Riepilogo`. Per ogni voce: rilegge, confronta, annota, fa, rilegge, segna. Lo spazio si misura prima e dopo, fino a 30 secondi dopo la fine.
- [ ] Test `se_e_cambiata_dopo_l_anteprima_non_si_tocca`, `una_rifiutata_non_ferma_le_altre`, `fatta_vuol_dire_che_non_c_e_piu`: conta la rilettura, non il codice di uscita.
- [ ] Test `lo_spazio_e_quello_misurato`, anche quando è zero.

### Lavoro 5. Le istantanee di Time Machine
**File:** `crates/platform-macos/src/istantanee.rs`.

- Elenco: `/usr/bin/tmutil listlocalsnapshotdates /`. La prima riga è un'intestazione, e c'è anche quando non ce n'è nessuna.
- Togliere: `/usr/bin/tmutil deletelocalsnapshots AAAA-MM-GG-HHMMSS`, una data alla volta. **Lo stesso comando con il nome di un disco le toglie tutte**: per questo l'argomento può essere solo una `Data`.
- Se macOS rifiuta, Orbita non chiede la password: spiega e apre Utility Disco, che Apple indica per farlo.
- Mai mentre Time Machine sta facendo un backup (`tmutil status` risponde `Running = 1`): potrebbe usarne una.
- [ ] Test `si_leggono_solo_le_date`: intestazione, righe vuote, nomi di altri programmi, testo a caso.
- [ ] Test `durante_un_backup_non_si_tocca`.
- [ ] Test `tolta_vuol_dire_che_non_e_piu_in_elenco`, con un `tmutil` finto. Quello vero si prova solo sul Mac dell'utente.

### Lavoro 6. I simulatori di Xcode
**File:** `crates/platform-macos/src/simulatori.rs`.

- Prima `/usr/bin/xcode-select -p`. Se non risponde, o se lì dentro non c'è `usr/bin/simctl`, la sezione non c'è: così macOS non propone di installare gli strumenti.
- Elenco: `simctl list -j devices` e `simctl runtime list -j`. Togliere: `simctl delete UUID` e `simctl runtime delete UUID`. Mai `all`, `unavailable` o `--notUsedSinceDays`: sceglierebbero loro.
- Con un simulatore acceso (`state` diverso da `Shutdown`) non si toglie né lui né il suo sistema: il comando lo spegnerebbe.
- Un sistema si propone solo se `deletable` è vero.
- [ ] Test su risposte vere salvate: `acceso_non_si_propone`, `senza_xcode_la_sezione_non_c_e`, `un_campo_che_manca_non_rompe`.
- [ ] Test con Xcode vero sulle macchine di GitHub: crea un simulatore, lo toglie, gli altri restano.

### Lavoro 7. Docker
**File:** `crates/platform/src/docker.rs`.

Parla con il socket del computer: su Mac `~/.docker/run/docker.sock` e `/var/run/docker.sock`, su Windows `\\.\pipe\docker_engine`. Non legge `DOCKER_HOST` e non lancia il programma `docker`. Se il socket non risponde in 2 secondi, Docker è spento: «Apri Docker per vedere cosa occupa». `GET /system/df` parte solo quando si apre la pagina, perché Docker avvisa che può essere pesante.
- Non usata vuol dire `Containers == 0`. Il peso è `Size - SharedSize`.
- [ ] Test su risposte vere salvate: `immagine_costruita_qui_lo_dice`, `usata_da_un_contenitore_fermo_non_si_propone`, `risposta_a_meta_o_non_json_non_rompe`.
- [ ] Test con il Docker delle macchine di GitHub: toglie un'immagine libera, si vede rifiutare quella usata, il volume resta identico byte per byte.
- [ ] Prova con Docker Desktop, se l'utente lo ha.

### Lavoro 8. La finestra
**File:** `app/src/strumenti.rs`, `ui/src/strumenti/{Strumenti,Riga,Conferma,Riepilogo,testi}`, `ui/src/pulizia/Registro.tsx`.

**Produce, per la finestra:** `strumenti()`, `usa_strumento(lettura, righe, canale)`, `storia_strumenti()`. Una `lettura` vale una volta sola: dopo, si rilegge.
- I backup di iPhone e iPad sono una riga rossa con il peso preso dall'analisi e «Apri il Finder». Se la cartella non si può leggere, lo si dice.
- Una sezione in fondo a Pulizia, **«Con gli strumenti del sistema»**, con «Non passano dal Cestino». Un tasto per riga, «Togli…». Il totale «Conviene togliere» in cima non le conta.
- La conferma è separata, con il fuoco su «Annulla», e dice in una riga cosa si perde. Il tasto dice cosa fa, per esempio «Togli l'istantanea».
- Il Registro mostra anche queste, senza «Rimetti a posto» e con il motivo.
- Dopo «Elimina per sempre…», se lo spazio non torna e ci sono istantanee, la frase che c'è già porta a questa sezione.
- [ ] Test `il_tasto_non_c_e_sul_rosso`, `con_la_modalita_prova_non_parte_niente`, `ogni_rifiuto_ha_la_sua_frase`, `un_peso_che_non_si_sa_si_dice`.
- [ ] `design-qa`, axe, tastiera, «riduci movimento».

### Lavoro 9. Consegna
- [ ] `requesting-code-review`, `senior-security`, `sharp-edges`.
- [ ] App vera sulle macchine di GitHub: simulatori su Mac, Docker su Linux e, se c'è, su Windows Server.
- [ ] Prova sul Mac dell'utente: prima una sola istantanea, guardando lo spazio prima e dopo.
- [ ] README, `docs/misure-2c.md`, pull request.

### Com'è andata davvero

Le istantanee (lavoro 5) restano fuori dalla 0.5.0: sul Mac dell'utente adesso non ce n'è nessuna su cui provare, e codice che elimina senza una prova vera non si consegna. Il resto è fatto, con queste differenze dal piano:

- Si toglie **una cosa per volta**: `usa` prende una voce sola, e il comando è `usa_strumento(lettura, riga)`. La finestra ha un tasto per riga, un elenco non serviva a nessuno.
- Il tasto «Togli…» sta nella scheda della voce, come «Elimina» nella pagina Disco: prima si legge cosa si perde.
- Un simulatore acceso e un'immagine con più nomi si vedono, con il motivo e senza tasto. Per l'immagine Docker chiederebbe di forzare.
- Un peso può essere anche un massimo: «fino a».
- Nel diario non c'è lo stato «non so»: la voce resta «prevista» e si chiarisce la volta dopo. Se la cosa c'è ancora dopo 15 minuti, si dice che è stata interrotta: prima lo strumento potrebbe ancora lavorarci.
- Dopo aver tolto qualcosa il disco non si rianalizza: si rileggono gli strumenti e lo spazio libero.

La revisione finale ha trovato sei punti da correggere, corretti prima di pubblicare:

- Prima di togliere si guarda che la cosa sia ancora **quella vista**, non solo che ci sia: i nomi per un'immagine, il nome e l'ultima accensione per un simulatore. Se è cambiata, non si tocca.
- Ogni voce di Docker ricorda da **quale Docker** viene (il suo `ID`, da `/info`). Se quello si chiude e ne risponde un altro, non gli si chiede niente.
- Due cose con lo stesso nome si distinguono: la versione esatta per i sistemi, le prime cifre dell'identificativo per i simulatori e per le immagini senza nome.
- Se è tornato molto meno spazio di quanto pesava, non si dice «Hai liberato», ma perché manca.
- Il diario si tiene solo per il tempo di scriverci. Così il Registro si apre anche mentre lo strumento lavora, e chiede dopo com'è finito quello rimasto a metà. Dopo 20 secondi si può smettere di guardare; uscendo dall'app si aspetta lo strumento fino a un minuto.
- Il Registro non dice «Ancora niente» finché non lo sa.

## Consegna 2c-2: Windows (0.6.0)

Parte solo quando c'è un PC vero su cui provarla. Dalle misure rende poco: il grosso, Windows.old e gli aggiornamenti, lo toglie già Windows.

### Lavoro 10. Chiedere l'amministratore
**File:** `crates/platform-windows/src/amministratore.rs`.

**Produce:** `pub fn con_permesso(p: Programma) -> Result<u32, Negato>`, con `enum Programma { PuliziaComponenti, IbernazioneSpenta, IbernazioneAccesa }`. Usa `ShellExecuteExW` con `runas` e aspetta la fine del processo. La cartella viene da `GetSystemDirectoryW`, non dalle variabili d'ambiente. I tre comandi sono costanti:
- `Dism.exe /Online /Cleanup-Image /StartComponentCleanup /NoRestart /Quiet`
- `powercfg.exe /hibernate off` e `powercfg.exe /hibernate on`
- [ ] Test `i_comandi_sono_solo_tre`, `la_cartella_non_viene_dall_ambiente`, `il_no_dell_utente_non_e_un_errore` (`ERROR_CANCELLED`).
- [ ] Test sulla macchina di GitHub: DISM parte come processo a parte e il codice di uscita arriva. 3010 vuol dire «riavvia per finire».

### Lavoro 11. Componenti, ibernazione, pagine di Windows
**File:** `crates/platform-windows/src/{componenti,ibernazione,impostazioni}.rs`.
- L'ibernazione si propone solo se `C:\hiberfil.sys` c'è. Con una batteria il consiglio è «Tieni».
- `impostazioni.rs` apre solo indirizzi `ms-settings:` da un elenco fisso.
- [ ] Test `senza_ibernazione_non_si_propone`, `con_la_batteria_si_consiglia_di_tenere`, `si_aprono_solo_le_pagine_dell_elenco`.

### Lavoro 12. Consegna
- [ ] Stesse revisioni della 2c-1. App vera su Windows di GitHub.
- [ ] **Prova su un PC vero:** la finestra del permesso, il «no», l'ibernazione spenta e riaccesa. Senza questa prova la 0.6.0 non è finita.

---

## Cosa resta fuori, e perché

| Cosa | Quando | Motivo |
|---|---|---|
| Togliere volumi e contenitori di Docker | no, si vedono in rosso | Possono contenere l'unica copia di un dato |
| Togliere i backup di iPhone e iPad | no, si vedono in rosso | "After you delete a backup, you can't recover it": si tolgono dal Finder ([Apple](https://support.apple.com/en-us/108809)) |
| Aggiornamenti di macOS già scaricati | no | Stanno in cartelle protette dal sistema, e non ho trovato un comando ufficiale per toglierli. "Non aggirare la protezione di sistema" |
| `/ResetBase` di DISM | no | Gli aggiornamenti non si possono più disinstallare |
| Emulatori di Android | dopo | Erano nella grafica: serve la fonte di Google e un computer con Android Studio |
| Restringere il disco virtuale di Docker su Windows | no | Si fa a Docker spento e con l'amministratore: se va male si perde tutto quello che contiene |
| Dischi esterni, in sola lettura | consegna a parte | Riguardano l'analisi e l'indice |
| Residui delle app in Library | tappa 4 | Vanno insieme alla disinstallazione |

## Finita quando

1. Nessun comando parte senza conferma, senza diario o con la Modalità prova accesa: provato sui tre sistemi.
2. Un identificativo falso, scritto a mano nella risposta di uno strumento, non arriva mai a un comando.
3. Simulatori e Docker sono provati con i comandi veri sulle macchine di GitHub, le istantanee sul Mac dell'utente.
4. La 2c-2 è provata su un PC vero, o l'utente ha deciso di rimandarla.
