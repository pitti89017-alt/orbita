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

Sulle macchine di GitHub, con l'app compilata come quella da consegnare più un pilota che preme i pulsanti al posto di una persona. Il pilota sta solo su un ramo di prova. Cose di prova: un progetto fermo dal 2024 (`node_modules`, 301 file) e un filmato da 130 MB.

| Passo | macOS 15.8.3 | macOS 26.7.3 | Windows Server 2025 | Windows 11 ARM |
|---|---|---|---|---|
| Analisi, elenco e anteprima | sì | sì | sì | sì |
| `node_modules` nel Cestino, poi «Rimetti a posto»: identico, e il progetto ha la data di prima | sì | sì | sì | sì |
| Il filmato nel Cestino, poi «Elimina per sempre» dal Registro | liberati 130 MB | liberati 130 MB | liberati 130 MB | liberati 130 MB |
| Alla fine il progetto è identico | sì | sì | sì | sì |
| Prima analisi del disco, attese del pilota comprese | circa 1 min | circa 1 min | 5 min la prima volta, 6 e mezzo la seconda | circa 6 min |

macOS 26 è del primo giro, gli altri del secondo: nel secondo GitHub non ha dato una macchina con macOS 26.

Il primo giro ha fatto trovare due difetti di impaginazione, poi corretti e rivisti su Windows Server: su uno schermo di 1024×768 la finestra finiva sotto la barra di Windows, e a finestra stretta il nome delle voci non si leggeva. Su Windows 11 una schermata iniziale del sistema copriva l'app, quindi lì l'aspetto non è stato visto.

**Windows è lento alla prima lettura.** Circa 3.000 file al secondo su Windows Server, su macchine virtuali appena accese. Rifatta subito dopo, la stessa analisi ha preso meno di mezzo minuto. Su un computer Windows vero non c'è ancora una misura.

## Computer dell'utente

MacBook con Apple M2, 8 GB di memoria, macOS 27.2.1. Orbita 0.3.0.

| Prova | Esito |
|---|---|
| Una sola voce piccola nel Cestino, poi «Rimetti a posto» | |
| Le voci verdi nel Cestino, poi «Elimina per sempre» | |
| Spazio liberato, quello che dice Orbita e quello che dice macOS | |
| Senza «Accesso completo al disco»: Orbita non sposta niente e lo dice | |
| Avvio alla seconda apertura (obiettivo 1 s) | |
