# Misure della tappa 2

Solo numeri misurati davvero. Quello che manca resta vuoto. La consegna 2a è misurata in [misure-1.md](misure-1.md), insieme alla 0.2.0.

## Il Cestino, sulle macchine di GitHub

Il Cestino vero, con cartelle generate apposta. Una cartella con 20.000 file, 29 dicembre 2026:

| Sistema | Spostarla nel Cestino | Eliminarla per sempre |
|---|---|---|
| macOS 15.8.3 | 0,01 s | 0,87 s |
| Windows, macchina di GitHub | 4,9 s | 2,7 s |

Su Mac la cartella si sposta in un colpo solo. Windows guarda tutto quello che c'è dentro.

Dopo il ritorno contenuto, date e identità sono uguali a prima, su tutti e due i sistemi: lo controlla il test `va_e_torna_uguale`.

## L'app vera, usata dall'inizio alla fine

@@GIRO@@

## Computer dell'utente

MacBook con Apple M2, 8 GB di memoria, macOS 27.2.1. Orbita 0.3.0.

| Prova | Esito |
|---|---|
| Una sola voce piccola nel Cestino, poi «Rimetti a posto» | |
| Le voci verdi nel Cestino, poi «Elimina per sempre» | |
| Spazio liberato, quello che dice Orbita e quello che dice macOS | |
| Senza «Accesso completo al disco»: Orbita non sposta niente e lo dice | |
| Avvio alla seconda apertura (obiettivo 1 s) | |
