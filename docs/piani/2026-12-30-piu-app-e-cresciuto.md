# «Cosa è cresciuto» e più app riconosciute (0.6.0)

> Per chi esegue: skill `executing-plans` e `test-driven-development`; per il grafico `dataviz`; alla fine `design-qa`, `requesting-code-review`, `senior-security`. Le caselle segnano l'avanzamento. Un commit per lavoro.

**Obiettivo:** dire quali cartelle sono cresciute dall'ultima volta, mostrare lo spazio libero nel tempo, e riconoscere per nome più cache.

**Specifica:** `docs/SPEC.md` §10 («**Storico:** grafico dello spazio nel tempo e "cosa è cresciuto dall'ultima volta"»), §4.2, §4.3, §11. **Prima:** `docs/piani/2026-12-28-tappa-2.md`.

**Architettura:** lo storico resta in `analisi.db`. A ogni analisi si salvano anche le cartelle di almeno 20 MB; il confronto lo fa il motore e la finestra riceve poche righe già pronte. Le app nuove sono righe in più nei file delle regole.

## Cosa c'è oggi

- `analisi.db` tiene per intero **solo l'ultima** analisi. Di quelle prima salva lo spazio libero e i **sei gruppi** grandi: non le singole cartelle.
- L'ultima analisi però è ancora sul disco quando parte la successiva: il primo confronto si può fare già dalla prima analisi dopo l'aggiornamento. **Cambiato dopo la revisione:** vedi in fondo.
- Il grafico dello spazio libero ha dati fin dalla prima analisi mai fatta.
- Le cartelle di `~/Library/Caches` che nessuna regola conosce compaiono già, in giallo, come «Cache di un'altra app».
- `~/Library/Application Support` è chiusa per intero (`protetti.rs`, elenco `MAI`).

## Scelte proposte, da approvare con il piano

1. **Niente pagina nuova.** Un tasto «Cosa è cambiato» nella pagina Disco apre un foglio con il confronto e il grafico.
2. **Si confronta con l'analisi di almeno 24 ore prima** (se non c'è, con la più vecchia che c'è). Orbita rilegge il disco dopo ogni eliminazione: confrontare con «l'ultima» direbbe quasi sempre niente.
3. **Si tengono al massimo 30 confronti, uno al giorno.**
4. **Safari e Teams restano fuori.** Orbita non tocca le cache delle app di Apple. Per Teams Microsoft indica di cancellare tutti i dati dell'app, non solo una cache.
5. **Slack, Discord e VS Code tengono la cache dentro Application Support.** Si aprono solo se sul tuo Mac pesano almeno 1 GB (lavoro 0), solo tre o cinque cartelle con il nome fisso, in giallo, con l'app chiusa. Altrimenti resta tutto chiuso.
6. **Questa è la 0.6.0.** La consegna Windows della 2c prende il numero dopo, quando c'è un PC.

## Regole valide per tutto

- «Tutto in locale, nessuna telemetria.» I nomi delle cartelle restano in `analisi.db`, leggibile dal solo utente.
- **Vietato tutto quello che non è permesso.** Regola verde solo con una fonte di chi fa il programma; senza, è gialla.
- Lo storico non elimina e non sposta niente. Si guarda soltanto.
- Nessuna dipendenza nuova. Niente `cargo fmt`. Testi in italiano, apostrofo ’.

## Verificato, e da provare

| Cosa | Fonte |
|---|---|
| Cache di Yarn: Mac `~/Library/Caches/Yarn`, Windows `%LOCALAPPDATA%\Yarn\Cache` | codice di Yarn, [user-dirs.js](https://github.com/yarnpkg/yarn/blob/master/src/util/user-dirs.js) |
| Cache di Go: cartella `go-build` nella cartella delle cache dell'utente; `go clean -cache` la svuota tranne la cartella `fuzz` | [Go](https://github.com/golang/go/blob/master/src/cmd/go/internal/help/helpdoc.go), [default.go](https://github.com/golang/go/blob/master/src/cmd/go/internal/cache/default.go) |
| Cache di Bun: `~/.bun/install/cache` | [Bun](https://github.com/oven-sh/bun/blob/main/docs/pm/global-cache.mdx) |
| Cache di CocoaPods: `~/Library/Caches/CocoaPods` | codice, [config.rb](https://github.com/CocoaPods/CocoaPods/blob/master/lib/cocoapods/config.rb) |
| Browser di Playwright: `~/Library/Caches/ms-playwright`, si riscaricano con `npx playwright install` | [Playwright](https://github.com/microsoft/playwright/blob/main/docs/src/browsers.md) |
| Chromium sul Mac: la cache sta in `Library/Caches` più lo stesso percorso che il profilo ha in Application Support | [Chromium](https://github.com/chromium/chromium/blob/main/docs/user_data_dir.md) |
| **uv non entra:** «it's *never* safe to modify the cache directly». Servirebbe il suo comando, come per Docker: in un'altra consegna | [uv](https://github.com/astral-sh/uv/blob/main/docs/concepts/cache.md) |
| **Da provare (Mac dell'utente):** il nome della cartella di Edge e di Brave. Le pagine di Microsoft e di Brave lette non lo dicono | lavoro 0 |
| **Da provare:** tutto il resto su Windows. Le regole si provano sulle macchine di GitHub, non su un PC vero | |

## Cosa può andare storto

Casi che una persona può incontrare, con il test che li ferma.

1. Si dà o si toglie l'Accesso completo al disco fra due analisi: **niente deve risultare cresciuto per questo** (lavoro 2).
2. Una cartella spostata o rinominata: si vede calare da una parte e crescere dall'altra (lavoro 2).
3. L'ora del computer è stata cambiata e un'analisi risulta «nel futuro»: nessun errore, si confronta con la più vecchia (lavoro 1).
4. La cartella della cache è un collegamento a un disco esterno: non si tocca (lavoro 5).
5. Slack preso dall'App Store sta altrove: non si trova niente, e nessun errore (lavoro 6).

## Lavoro 0. Cosa c'è sul tuo Mac

Due comandi che leggono soltanto, da lanciare nel Terminale. Dicono quanto pesano le cache, in kilobyte.

```bash
du -sk ~/Library/Caches/* 2>/dev/null | sort -nr | head -20
```

```bash
find ~/Library/Application\ Support -maxdepth 3 -type d \( -name Cache -o -name "Code Cache" -o -name CachedData \) -exec du -sk {} + 2>/dev/null | sort -nr | head -15
```

- [ ] Con l'esito: scegliere le app del lavoro 5 e decidere il lavoro 6.

## Lavoro 1. Salvare le cartelle

**File:** `crates/core/src/indice.rs`, test in `crates/core/tests/indice.rs`.

**Produce:**
```rust
pub struct Cartella { pub su: Option<u32>, pub nome: OsString, pub peso: u64, /** Cartelle non lette per intero, lei compresa. */ pub chiuse: u32, /** Falso se è lei a non essersi lasciata leggere. */ pub letta: bool }
impl Indice {
    /// Le cartelle del punto da confrontare con l'ultimo, e quando è stato fatto.
    pub fn di_prima(&self) -> Result<Option<(i64, Vec<Cartella>)>, Guasto>;
    pub fn ultime_cartelle(&self) -> Result<Vec<Cartella>, Guasto>;
}
```
Tabella nuova `storico_cartelle`, creata con `CREATE TABLE IF NOT EXISTS` **senza alzare `VERSIONE`**: così la 0.5.1 continua a leggere l'archivio. Il confronto parte dalla seconda analisi fatta con la 0.6.0.

- [x] Test `salva_tiene_le_cartelle_di_almeno_20_mb`: con i loro pesi e `chiuse`; niente file.
- [x] Test `con_l_analisi_di_una_versione_di_prima_non_si_confronta`: archivio con un'analisi e senza la tabella.
- [x] Test `resta_un_punto_al_giorno_e_al_massimo_30`.
- [x] Test `si_confronta_con_almeno_24_ore_prima`: se no con il più vecchio; un punto nel futuro non dà errore.
- [x] Test `un_archivio_di_prima_si_apre_e_non_perde_niente`.
- [x] Misura: 100.000 cartelle salvate in meno di 1 secondo (235 ms su Linux).

Deciso scrivendo: restano anche le cartelle non lette, pure se pesano zero, e ognuna dice se è stata letta lei. Senza, dare l’Accesso completo avrebbe fatto risultare «cresciute» le cartelle che si aprono.

## Lavoro 2. Il confronto

**File:** `crates/core/src/storia.rs` (nuovo), test in `crates/core/tests/storia.rs`.

**Consuma:** `Cartella`. **Produce:**
```rust
pub struct Cambio { pub via: Vec<OsString>, pub delta: i64, pub peso: u64, pub resto: bool }
pub const SOGLIA: u64 = 200_000_000;
pub fn cambiamenti(prima: &[Cartella], dopo: &[Cartella]) -> Vec<Cambio>; // dal più grande, in valore assoluto
```
Si parte dal fondo: di ogni cartella conta il cambiamento **non già detto** da quelle che contiene. Si riporta se supera la soglia. Se `chiuse` è diverso fra prima e dopo, quella cartella non si confronta.

- [x] Test `vince_la_cartella_piu_in_fondo`: `Download/Film` +12 GB si dice una volta, non anche `Download`.
- [x] Test `la_crescita_sparsa_si_attribuisce_a_chi_la_contiene`: 300 cartelle da +5 MB.
- [x] Test `uno_spostamento_si_vede_da_tutte_e_due_le_parti`.
- [x] Test `se_cambia_quello_che_si_puo_leggere_non_si_confronta`.
- [x] Test `sotto_i_200_mb_non_si_dice`.
- [x] Test `una_cartella_nuova_o_sparita_conta_per_intero`.

Deciso scrivendo: di una cartella con altre righe dentro si scrive **il resto** (così le righe non si sommano due volte), e una cartella nuova si conta solo se dall’altra parte chi la contiene si era letta.

## Lavoro 3. Il comando

**File:** `app/src/analisi.rs`, `app/src/main.rs`, `ui/src/motore.ts`.

**Produce:** `cambiamenti(analisi: i64) -> Option<Cambiamenti>`, con `{ da: i64, righe: Vec<{ id: Option<u32>, via: String, delta: i64, peso: u64 }>, liberi: Vec<(i64, u64)> }`. Al massimo 10 cresciute e 5 calate. `id` manca se la cartella non c'è più.

- [x] Test `i_cambiamenti_di_un_altra_analisi_non_ci_sono`.
- [x] Test `senza_un_punto_di_prima_non_c_e_confronto`.

## Lavoro 4. La finestra

**File:** `ui/src/disco/Cambiamenti.tsx` (nuovo), `Disco.tsx`, test in `componenti.test.tsx`.

- [x] Test `senza_confronto_il_tasto_non_c_e`.
- [x] Test `una_riga_apre_la_sua_cartella`: il foglio si chiude e la mappa va lì.
- [x] Test `dice_da_quando`: «Rispetto a 3 giorni fa».
- [x] Grafico dello spazio libero nel tempo con `dataviz`; leggibile anche senza il grafico (la tabella dei numeri).
- [x] Guardare il risultato con Playwright, computer e finestra minima 720×560, tema chiaro e scuro.

Deciso guardandola: il tasto sta **in alto**, accanto ad «Analizza di nuovo» (sotto, con la finestra piccola, andava a capo), e c’è solo quando si guarda il disco intero.

## Lavoro 5. Le regole nuove

**File:** `regole/comune.toml`, `macos.toml`, `windows.toml`, `crates/core/src/pulizia/protetti.rs` (`INTERE`), test in `crates/core/tests/regole.rs` e `protetti.rs`.

| App | Livello |
|---|---|
| Yarn, Go, CocoaPods, Bun | verde |
| Browser di Playwright | giallo |
| Edge e Brave, solo se ci sono sul tuo Mac | verde se la cartella è confermata |

- [x] Estendere `ogni_regola_ha_la_sua_prova`: per ciascuna, cosa trova e cosa accanto non deve toccare.
- [x] Test `le_cartelle_nuove_nascoste_si_aprono_solo_fin_li`: di `~/.bun` si tocca `install/cache` e nient'altro.
- [x] Test `un_collegamento_al_posto_della_cache_non_si_tocca`.

Deciso scrivendo:
- **Playwright:** si prendono solo le cartelle dei browser. Lì accanto possono esserci profili con gli accessi salvati (`mcp-…`) e sessioni. Per la stessa ragione `ms-playwright-mcp` non si propone più come «cache di un’altra app».
- **Bun:** se la cache contiene il deposito condiviso (`links`, spento di suo) non si propone: i progetti puntano lì dentro.
- **Edge e Brave:** aspettano l’esito del lavoro 0.

## Lavoro 6. Slack, Discord, VS Code (solo se approvato dopo il lavoro 0)

**File:** `regole/macos.toml`, `protetti.rs`, test in `crates/core/tests/protetti.rs`.

Cartelle ammesse, per nome intero, sotto `Library/Application Support/{Slack,discord,Code}`: `Cache`, `Code Cache`, `GPUCache`; per `Code` anche `CachedData` e `CachedExtensionVSIXs`. Il resto di Application Support resta chiuso, anche per identità.

- [ ] Test `si_apre_solo_la_cache_e_niente_altro`: `Cookies`, `Local Storage`, `IndexedDB`, `Code/User` e le altre app restano vietati.
- [ ] Test `a_mano_non_si_elimina_niente_li_dentro`.
- [ ] Test `con_l_app_aperta_si_salta`.
- [ ] `senior-security` e un revisore separato su questo lavoro.

## Lavoro 7. Consegna

- [x] Versione 0.6.0 in `app/Cargo.toml`, `Cargo.lock`, `README.md`.
- [x] `cargo test --workspace --locked`, `cargo clippy`, `npx tsc --noEmit`, `npx vitest run`, `npx vite build`.
- [ ] Revisione di tutto il ramo, poi pull request. **Si unisce solo con l'ok dell'utente.**
- [ ] Da provare sul Mac: il confronto dopo due giorni, le cache nuove.

## Dopo la revisione

Sei problemi importanti, corretti ognuno con un test che prima falliva:

- Un file con più nomi (hard link, copie del Mac) pesava in una cartella a caso, e il confronto si inventava cambiamenti. Ora nel confronto pesa in ogni cartella in cui ha un nome. **Limite:** una copia fatta dal Mac conta come crescita anche se non occupa altro spazio; la scheda della cartella lo dice.
- Per la stessa ragione non si confronta più con l'analisi fatta da una versione di prima: il primo confronto arriva alla seconda analisi.
- Un guasto alla tabella nuova (disco pieno, pagine rovinate) poteva impedire di aprire o salvare l'analisi. Ora le cartelle si scrivono a parte, e se non ci si riesce si perde solo il confronto.
- La cache di Go non si propone se contiene le prove del fuzzing (`fuzz`), che `go clean -cache` lascia ([clean.go](https://github.com/golang/go/blob/master/src/cmd/go/internal/clean/clean.go)).
- «Non c'è più» si scrive solo per le cartelle che non ci sono davvero.

Con loro: il tasto si nasconde dopo un'eliminazione, il fuoco della tastiera va sulla cartella aperta, l'eccezione ai percorsi protetti per Playwright vale solo per i browser, e una cartella che non si riesce a guardare non si propone.

Lasciati per dopo: «nessuna cartella è cambiata» anche quando sono cambiati solo i permessi; il grafico raggruppa i giorni col fuso di Greenwich; i numeri delle righe vengono dall'ultima analisi, non da quella che la mappa sta mostrando.

## Finita quando

Sul tuo Mac Orbita dice quali cartelle sono cresciute, le cache scelte compaiono con il loro nome, e nessun test sui percorsi protetti è cambiato per farlo passare.
