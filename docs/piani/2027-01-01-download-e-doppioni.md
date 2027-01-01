# Download e doppioni (0.9.0 e 0.10.0)

> Per chi esegue: skill `executing-plans` e `test-driven-development`; per le pagine `frontend-design`; sui lavori 4 e 9 `senior-security`; alla fine di ogni consegna `design-qa` e `requesting-code-review`. Le caselle segnano l’avanzamento. Un commit per lavoro.

**Obiettivo:** capire cosa c’è nella cartella Download e togliere le copie in più, senza che sparisca mai l’ultima copia.

**Specifica:** `docs/SPEC.md` §5, §6, §11. È la **tappa 3**. «Finita quando: nessun caso in cui sparisce l’ultima copia.»

**Architettura:** due voci nuove nella barra, «Download» e «Doppioni». Per togliere si riusa quello che c’è già: anteprima, conferma, Cestino, Registro, «Rimetti a posto». La regola dell’ultima copia sta nel motore Rust, non nella finestra.

## Scelte proposte, da approvare con il piano

1. **Due consegne ora:** 0.9.0 con Download, 0.10.0 con Doppioni. **Dopo, con un piano a parte:** riordino in sottocartelle con «Annulla», foto simili, regole tue.
2. **I doppioni si cercano solo in** Download, Documenti, Scrivania, Immagini, Musica e Video. **Mai** nei progetti di programmazione, nelle raccolte (Foto, Musica, Lightroom), nelle cartelle nascoste, nei programmi e tra i file rimasti solo nel cloud.
3. **Solo file da 1 MB in su.** Sotto sono tantissimi e liberano poco.
4. **Niente è già spuntato.** Un tasto «Scegli le copie in più» applica la regola che scegli: tieni la più vecchia, tieni quella fuori da Download, tieni quella in una certa cartella.
5. **«Uguali» vuol dire identici byte per byte**, ricontrollato un attimo prima di spostare.
6. **Sempre nel Cestino**, mai eliminazione diretta.
7. **Se l’unica copia che resta è in iCloud o OneDrive**, l’anteprima lo dice chiaro: «se la cancelli da un altro dispositivo, sparisce anche qui». Poi decidi tu.
8. **Non scrivo «mai aperto»:** macOS segna l’ultimo uso solo quando un file si apre con un doppio clic o simili, quindi mentirebbe.
9. **Dell’origine di un download si mostra solo il sito** (per esempio «github.com»), mai l’indirizzo intero, che può contenere codici privati.

## Regole valide per tutto

- «Tutto in locale, nessuna telemetria.» Le impronte dei file restano in memoria: non si salvano.
- Per confrontare non si scarica niente dal cloud.
- Sequenza della SPEC: analisi, selezione, anteprima, conferma, esecuzione, riepilogo.
- Nessun pacchetto nuovo. `sha2` diventa una dipendenza diretta (c’è già nel progetto): passa da `supply-chain-risk-auditor`.
- Niente `cargo fmt`. Testi in italiano, apostrofo ’.

## Verificato, e da provare

| Cosa | Fonte |
|---|---|
| Mac: da dove viene un file è scritto in `kMDItemWhereFroms`, un elenco di testi | [Apple](https://developer.apple.com/library/archive/documentation/CoreServices/Reference/MetadataAttributesRef/Reference/CommonAttrs.html) (pagina d’archivio) |
| Mac: l’ultimo uso lo aggiorna LaunchServices, quando si apre col doppio clic o si chiede a lui di aprirlo | stessa pagina |
| Windows: il «segno» di un file scaricato è nel flusso `Zone.Identifier` | [Microsoft](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/6e3f7352-d11c-4d76-8c39-2516a9df36e8) |
| Windows: l’indirizzo (`HostUrl`) **Microsoft non lo documenta**; lo scrivono i browser. Quindi «quando c’è» | [Mozilla](https://firefox-source-docs.mozilla.org/toolkit/components/downloads/index.html) |
| Windows: la cartella Download si chiede al sistema (`FOLDERID_Downloads`), perché si può spostare | `windows-sys` |
| **Da provare:** quanto ci mette il confronto su un Mac vero con molti GB | lavoro 8, sul tuo Mac |
| **Da provare:** tutto Windows su un PC vero. Si prova solo sulle macchine di GitHub | |

## Cosa può andare storto

1. Tutte le copie di un file vengono scelte, anche per strade diverse (collegamenti, junction, maiuscole): **ne deve restare una** (lavoro 9).
2. La copia che doveva restare cambia o sparisce tra l’anteprima e la conferma: **non si sposta niente di quel gruppo** (lavoro 9).
3. Due file uguali dentro un progetto o una raccolta di foto: **non si propongono** (lavoro 7).
4. Un file è solo nel cloud: **non lo si legge**, e non si dice che è un doppione (lavoro 8).
5. Nella cartella Download ci sono decine di migliaia di file: la pagina resta veloce (lavoro 5).

## Consegna A: Download (0.9.0)

### Lavoro 1. Cosa c’è in Download

**File:** `crates/core/src/download.rs`, `crates/platform-windows/src/identita.rs` (la cartella). File e cartelle del primo livello: nome, tipo dall’estensione (installer, archivi, documenti, immagini, video, audio, altro), peso occupato (di una cartella, tutto quello che ha dentro), data.

- [x] Test `elenca_file_e_cartelle_del_primo_livello`, su una cartella finta.
- [x] Test `il_tipo_si_capisce_dall_estensione`.
- [x] Test `i_collegamenti_non_si_seguono`.

### Lavoro 2. Da dove viene

**File:** `crates/platform-macos/src/origine.rs`, `crates/platform-windows/src/origine.rs`. `pub fn sito(via: &Path) -> Option<String>`. Mac: l’attributo `com.apple.metadata:kMDItemWhereFroms`, con le funzioni di sistema. Windows: `file:Zone.Identifier`, riga `HostUrl`.

- [x] Test `di_un_indirizzo_si_mostra_solo_il_sito` (senza utente, percorso o parametri).
- [x] Test `un_origine_che_non_si_capisce_non_si_mostra`.
- [x] Sui Mac e Windows di GitHub: scrivere l’attributo su un file di prova e rileggerlo.

### Lavoro 3. Installer di un’app che hai già

**File:** `crates/core/src/download.rs`. Si confronta il nome del file (`.dmg`, `.pkg`, `.exe`, `.msi`) con le app installate. È **un indizio** («sembra l’installer di Slack, che hai»): non spunta niente.

- [x] Test `riconosce_l_installer_dal_nome`.
- [x] Test `un_nome_generico_non_indovina` (`setup.exe`, `installer.dmg`).

### Lavoro 4. Togliere

Si riusano anteprima, conferma, Cestino e Registro di «Elimina dal disco». **File:** `crates/core/src/pulizia/piano.rs`, `app/src/download.rs`. Come per le app, la finestra manda il numero dell’elenco e della riga, mai percorsi: così valgono anche i file piccoli, che l’analisi del disco somma insieme.

- [x] Test `da_download_si_toglie_solo_quello_che_era_in_elenco`.
- [x] Test `quello_che_e_cambiato_dall_elenco_si_salta`.

### Lavoro 5. La pagina Download

**File:** `ui/src/download/`, `ui/src/App.tsx`, `ui/src/motore.ts`. Elenco dal più pesante, con filtri per tipo e «più vecchi di 30 giorni», spunte, «Anteprima».

- [x] Test dell’elenco, dei filtri, della pagina vuota e di un errore.
- [x] Con 50.000 voci finte: scorre senza blocchi.
- [x] Schermate chiare e scure a 720×560 e 1120×760.

### Lavoro 6. Consegna 0.9.0

- [x] Versione, `README.md`, `docs/design.md`; tutti i controlli; revisione del ramo; pull request. **Si unisce solo con il tuo ok.**

## Consegna B: Doppioni (0.10.0)

### Lavoro 7. Dove cercare

**File:** `crates/core/src/doppioni/candidati.rs`. Parte dai file dell’ultima analisi (quelli da 1 MB in su hanno già il loro nome): senza un’analisi, la pagina chiede di farla. `pub fn candidati(v: &Vista, posti: &Posti) -> Vec<Candidato>`.

- [x] Test `dentro_un_progetto_non_si_cerca` (cartella con `.git`, `package.json`, `Cargo.toml`, `.sln`).
- [x] Test `raccolte_e_programmi_non_si_aprono`.
- [x] Test `sotto_un_megabyte_non_si_guarda`.

### Lavoro 8. Il confronto

**File:** `crates/core/src/doppioni/confronto.rs`. A passi, come dice la specifica: peso, poi impronta di inizio e fine, poi impronta di tutto il file (SHA-256). Si può mettere in pausa e annullare.

- [ ] Test `stesso_peso_ma_ultimo_byte_diverso_non_sono_uguali`.
- [ ] Test `due_nomi_dello_stesso_file_non_sono_doppioni` (hard link).
- [ ] Test `un_file_solo_nel_cloud_non_si_legge`.
- [ ] Test `annullato_a_meta_non_da_gruppi_non_controllati`.
- [ ] Sul Mac: due cloni APFS si vedono, con scritto che toglierne uno non libera spazio.

### Lavoro 9. Togliere senza perdere l’ultima copia

**File:** `crates/core/src/pulizia/piano.rs`, `esecuzione.rs`, `app/src/doppioni.rs`. Ogni voce da togliere porta con sé **la copia che resta**. Prima di spostare si rileggono tutte e due: devono essere due file diversi e identici byte per byte.

- [ ] Test `se_si_scelgono_tutte_le_copie_non_si_prepara_niente`.
- [ ] Test `se_la_copia_che_resta_sparisce_non_si_sposta_niente`.
- [ ] Test `se_la_copia_che_resta_cambia_con_lo_stesso_peso_non_si_sposta_niente`.
- [ ] Test `la_stessa_cartella_vista_da_due_strade_non_fa_due_copie`.
- [ ] Test `se_il_file_da_togliere_e_cambiato_si_salta`.
- [ ] Test `spostata_una_copia_si_puo_rimettere_a_posto`.
- [ ] Test `se_resta_solo_una_copia_nel_cloud_l_anteprima_lo_dice`.

### Lavoro 10. La pagina Doppioni

**File:** `ui/src/doppioni/`. Gruppi dal più pesante; in ognuno le copie con cartella e data; le regole del punto 4; l’avviso del punto 7; nella pagina Download, il segno «ha una copia».

- [ ] Test: niente è spuntato all’inizio; non si può spuntare l’ultima copia di un gruppo.
- [ ] Schermate chiare e scure a 720×560 e 1120×760.

### Lavoro 11. Consegna 0.10.0

- [ ] Come il lavoro 6. **Si unisce solo con il tuo ok.**

## Finita quando

I test dell’ultima copia passano sui tre sistemi, e sul tuo Mac togli un doppione, vedi che l’altra copia è al suo posto e lo rimetti a posto dal Registro.
