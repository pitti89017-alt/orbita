import { expect, test } from 'vitest';
import { PULIZIA, SITUAZIONE, ANALISI } from '../disco/finti';
import type { Consiglio, Operazione, Resta, Salto, Tornate, VoceAnteprima, VoceRegistro } from '../motore';
import { aGruppi, cerca, inBlocco, quantiScelti, unite } from './elenco';
import { avvisoElenco, chiedoElimina, comeSta, consiglio, eliminati, perche, percheNo, percheResta, riassunto, rimessi, spostati, titoloOperazione } from './testi';

const voci = unite(PULIZIA);
const [chrome, pacchetti, temporaneo] = [11, 12, 13];

test('ogni voce ha la sua regola accanto', () => {
  expect(voci.map(v => [v.id, v.nome, v.cosa, v.chi, v.livello])).toEqual([
    [chrome, 'Cache di Chrome', null, 'Google Chrome', 'verde'],
    [pacchetti, 'negozio/node_modules', 'Pacchetti di un progetto', 'npm', 'giallo'],
    // Un nome non può fingere di essere un altro, nemmeno qui.
    [temporaneo, 'monta[U+202E]ggio.tmp', 'File temporanei', 'macOS e app', 'verde'],
  ]);
  expect(voci[2]!.via).toBe('/private/var/folders/a/T/monta[U+202E]ggio.tmp');
});

test('solo_i_verdi_si_scelgono_in_blocco', () => {
  const niente = new Set<number>();
  // Anche se si chiede per tutto l'elenco, quelli da controllare restano fuori.
  expect([...inBlocco(niente, voci, true)]).toEqual([chrome, temporaneo]);
  // Chi aveva già scelto uno da controllare lo ritrova, sia mettendo sia togliendo gli altri.
  const uno = new Set([pacchetti]);
  expect([...inBlocco(uno, voci, true)].sort()).toEqual([chrome, pacchetti, temporaneo]);
  expect([...inBlocco(new Set([chrome, pacchetti, temporaneo]), voci, false)]).toEqual([pacchetti]);
  expect(uno.size).toBe(1);
});

test('con una ricerca si scelgono in blocco solo quelli che si vedono', () => {
  const viste = cerca(voci, 'chrome');
  expect(viste.map(v => v.id)).toEqual([chrome]);
  expect([...inBlocco(new Set(), viste, true)]).toEqual([chrome]);
});

test('la casella del gruppo sa se sono scelti tutti, alcuni o nessuno', () => {
  const { verdi, gialli } = aGruppi(voci);
  expect([verdi.length, gialli.length]).toEqual([2, 1]);
  expect(quantiScelti(verdi, new Set())).toBe('nessuno');
  expect(quantiScelti(verdi, new Set([chrome, pacchetti]))).toBe('alcuni');
  expect(quantiScelti(verdi, new Set([chrome, temporaneo]))).toBe('tutti');
  expect(quantiScelti([], new Set([chrome]))).toBe('nessuno');
});

test('si cerca per nome, per chi l’ha creata, per cosa è e per dove sta', () => {
  const trova = (q: string) => cerca(voci, q).map(v => v.id);
  expect([trova('NEGOZIO'), trova(' npm '), trova('file temporanei'), trova('caches/google'), trova('zzz'), trova('  ')])
    .toEqual([[pacchetti], [pacchetti], [temporaneo], [chrome], [], [chrome, pacchetti, temporaneo]]);
});

test('dal disco le parole sono quelle di chi elimina una cosa sola', () => {
  const di = (guardata: 'cartella' | 'file', x: Partial<VoceAnteprima> = {}, prova = false) => riassunto([a(1, x)], { prova, tuoi: x.salto ? 0 : 1, guardata });
  const c = di('cartella');
  expect([c.titolo, c.spazio]).toEqual(['Eliminare questa cartella?', 'Va nel Cestino. Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino. Fino ad allora puoi rimetterla a posto.']);
  expect(c.tuoi).toBe('È una cartella tua. Se non hai altrove una copia di quello che contiene, lo perdi quando la elimini per sempre. Se un programma la tiene uguale su più computer, sparisce subito anche dagli altri.');
  expect([di('file').titolo, di('file').spazio]).toEqual(['Eliminare questo file?', 'Va nel Cestino. Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino. Fino ad allora puoi rimetterlo a posto.']);
  // Una cartella vuota non ha spazio da liberare.
  expect(di('cartella', { peso: 0, libera: 0 }).spazio).toBe('Va nel Cestino. Non occupa spazio. Finché resta lì puoi rimetterla a posto.');
  const ferma = { salto: { perche: 'contiene-protetti' } as Salto };
  expect([di('cartella', ferma).titolo, di('cartella', ferma).spazio]).toEqual(['Questa cartella non si può eliminare', '']);
  // In prova si racconta e basta.
  expect([di('cartella', {}, true).titolo, di('file', {}, true).titolo]).toEqual(['Questa cartella andrebbe nel Cestino', 'Questo file andrebbe nel Cestino']);
  expect(di('file', {}, true).spazio).toBe('Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino.');
});

test('chi guarda una voce sa perché non si elimina', () => {
  const no = (perche: string) => percheNo({ perche } as Salto);
  expect(no('vietato')).toBe('È del sistema o di un’app: da qui non si elimina.');
  expect(no('contiene-protetti')).toBe('Questa cartella deve restare. Puoi eliminare quello che contiene.');
  expect(no('sincronizzato')).toBe('È in una cartella sincronizzata: sparirebbe anche dagli altri computer.');
  expect(no('cambiato')).toBe('È cambiato dopo l’analisi. Analizza di nuovo per eliminarlo.');
  expect(no('senza-permesso')).toBe('Orbita non ha il permesso di toccarlo, o di guardarlo tutto.');
});

const a = (id: number, x: Partial<VoceAnteprima> = {}): VoceAnteprima => ({ id, peso: 1e9, libera: 1e9, trattenuti: 0, salto: null, ...x });

test('l’anteprima dice quanto andrebbe nel Cestino e quanto spazio torna', () => {
  const r = riassunto([a(1), a(2, { peso: 2e9, libera: 1.5e9, trattenuti: 0.5e9 }), a(3, { salto: { perche: 'sparito' } })], { prova: true });
  expect(r.titolo).toBe('Andrebbero nel Cestino 2 elementi');
  expect(r.spazio).toBe('Sono 3,0 GB. Lo spazio si libera solo svuotando il Cestino: almeno 2,5 GB. Il resto lo usano anche copie o istantanee del disco.');
  expect([r.vanno.map(v => v.id), r.restano.map(v => v.id)]).toEqual([[1, 2], [3]]);
  expect(r.resto).toBe('Un elemento resterebbe dov’è');
});

test('se torna tutto non si parla di copie, e uno solo è al singolare', () => {
  const r = riassunto([a(1, { libera: 1e9 - 4096, trattenuti: 4096 })], { prova: true });
  expect([r.titolo, r.spazio, r.resto]).toEqual(['Andrebbe nel Cestino un elemento', 'Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino.', '']);
});

test('se non torna niente non si promette niente', () => {
  expect(riassunto([a(1, { libera: 0, trattenuti: 1e9 })], { prova: true }).spazio).toBe('Sono 1,0 GB, ma svuotando il Cestino lo spazio non torna: lo usano anche copie o istantanee del disco.');
});

test('se si salta tutto lo si dice', () => {
  const r = riassunto([a(1, { salto: { perche: 'cambiato' } }), a(2, { salto: { perche: 'app-aperta', app: 'Google Chrome' } })], { prova: true });
  expect([r.titolo, r.spazio, r.resto]).toEqual(['Adesso non si sposterebbe niente', '', '2 elementi resterebbero dove sono']);
});

test('la conferma chiede, e dice che si può tornare indietro', () => {
  const uno = riassunto([a(1)], { prova: false });
  expect([uno.titolo, uno.spazio, uno.tuoi]).toEqual(['Spostare un elemento nel Cestino?', 'Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino. Fino ad allora puoi rimetterlo a posto.', '']);
  const due = riassunto([a(1), a(2), a(3, { salto: { perche: 'sparito' } })], { prova: false });
  expect([due.titolo, due.resto]).toEqual(['Spostare 2 elementi nel Cestino?', 'Un elemento resta dov’è']);
  expect(due.spazio).toMatch(/Fino ad allora puoi rimettere tutto a posto\.$/);
  const niente = riassunto([a(1, { salto: { perche: 'sparito' } }), a(2, { salto: { perche: 'sparito' } })], { prova: false });
  expect([niente.titolo, niente.spazio, niente.resto]).toEqual(['Adesso non si può spostare niente', '', '2 elementi restano dove sono']);
});

test('un doppione che resta solo in una copia sincronizzata va detto chiaro', () => {
  const sole = (n: number, prova = false) => riassunto([...Array.from({ length: n }, (_, i) => a(i, { soloSincronizzata: true })), a(9)], { prova }).sole;
  expect(riassunto([a(1)], { prova: false }).sole).toBe('');
  expect(sole(1)).toBe('Di un file resta solo la copia sincronizzata: se la cancelli da un altro dispositivo, sparisce anche qui.');
  expect(sole(2, true)).toBe('Di 2 file resta solo la copia sincronizzata: se la cancelli da un altro dispositivo, sparisce anche qui.');
});

test('se sono file dell’utente lo si dice prima, anche in prova', () => {
  const dice = (tuoi: number, n: number, prova = false) => riassunto(Array.from({ length: n }, (_, i) => a(i)), { prova, tuoi }).tuoi;
  expect(dice(0, 2)).toBe('');
  expect(dice(1, 1)).toBe('È un file tuo. Se non ne hai una copia altrove, lo perdi quando lo elimini per sempre. Se un programma lo tiene uguale su più computer, sparisce subito anche dagli altri.');
  expect(dice(1, 3)).toMatch(/^Uno è un file tuo\. .+ lo perdi /);
  expect(dice(2, 2)).toBe('Sono file tuoi. Se non ne hai una copia altrove, li perdi quando li elimini per sempre. Se un programma li tiene uguali su più computer, spariscono subito anche dagli altri.');
  expect(dice(2, 5, true)).toMatch(/^2 sono file tuoi\. .+ li perdi /);
});

const SALTI: Record<Exclude<Salto['perche'], 'app-aperta'>, 1> = { 'app-rimasta': 1, cambiato: 1, sparito: 1, sincronizzato: 1, vietato: 1, 'contiene-protetti': 1, 'altro-disco': 1, 'in-uso': 1, 'senza-permesso': 1, occupato: 1, 'non-ci-sta': 1, 'non-riuscito': 1, 'senza-registro': 1, 'senza-cestino': 1, 'copia-cambiata': 1, 'ultima-copia': 1, interrotto: 1, 'non-so': 1 };
const RESTA: Record<Resta, 1> = { 'posto-occupato': 1, 'senza-cartella': 1, svuotato: 1, occupato: 1, 'senza-permesso': 1, 'altro-disco': 1, 'non-riuscito': 1, 'senza-registro': 1, interrotto: 1 };

test('ogni_salto_ha_la_sua_frase', () => {
  expect(perche({ perche: 'app-aperta', app: 'Google Chrome' })).toBe('Google Chrome è aperta: chiudila e riprova.');
  const salti = Object.keys(SALTI) as Exclude<Salto['perche'], 'app-aperta'>[];
  const resta = Object.keys(RESTA) as Resta[];
  for (const frasi of [salti.map(p => perche({ perche: p })), resta.map(percheResta)]) {
    expect(new Set(frasi).size).toBe(frasi.length);
    expect(frasi.every(f => f.endsWith('.') && f.length > 10)).toBe(true);
  }
  // Anche il nome di un'app può provare a ingannare.
  expect(perche({ perche: 'app-aperta', app: 'a\u202eb' })).toContain('a[U+202E]b');
});

test('alla fine si dice cosa è andato, cosa è rimasto, e che lo spazio non è ancora libero', () => {
  const r = spostati([a(1), a(2), a(3, { salto: { perche: 'occupato' } })]);
  expect([r.titolo, r.testo, r.resto]).toEqual(['2,0 GB sono nel Cestino', 'Occupano ancora spazio, finché non li elimini per sempre o svuoti il Cestino.', 'Un elemento è rimasto dov’era']);
  expect([r.fatti.map(v => v.id), r.restano.map(v => v.id)]).toEqual([[1, 2], [3]]);
  const niente = spostati([a(1, { salto: { perche: 'occupato' } }), a(2, { salto: { perche: 'interrotto' } })]);
  expect([niente.titolo, niente.testo, niente.resto]).toEqual(['Nessun elemento spostato', 'È rimasto tutto al suo posto.', '2 elementi sono rimasti dov’erano']);
});

test('se non si sa com’è finita non si promette che sia tutto a posto', () => {
  const r = spostati([a(1, { salto: { perche: 'non-so' } }), a(2, { salto: { perche: 'occupato' } })]);
  expect([r.titolo, r.testo, r.resto]).toEqual(['Nessun elemento spostato', '', '2 elementi da guardare']);
});

const t = (resta: Resta | null, peso = 1e9): Tornate['voci'][number] => ({ id: 1, nome: 'a', peso, resta });

test('rimesso a posto: si dice quanti, e chi non è tornato', () => {
  const dice = (...voci: Tornate['voci']) => { const r = rimessi(voci); return [r.titolo, r.resto]; };
  expect(dice(t(null))).toEqual(['Un elemento è tornato al suo posto', '']);
  expect(dice(t(null), t(null), t('posto-occupato'))).toEqual(['2 elementi sono tornati al loro posto', 'Un elemento non è tornato']);
  expect(dice(t('svuotato'), t('svuotato'))).toEqual(['Nessun elemento rimesso a posto', '2 elementi non sono tornati']);
});

test('eliminato: lo spazio liberato è quello misurato, non quello atteso', () => {
  const dice = (voci: Tornate['voci'], liberati: number | null, liberi: Parameters<typeof eliminati>[1] = { liberi: 190e9, capienza: 494.4e9 }) => { const r = eliminati({ voci, liberati }, liberi); return [r.titolo, r.testo, r.resto]; };
  expect(dice([t(null)], 0.9e9)).toEqual(['Hai liberato 900 MB.', 'Ora hai 190,0 GB liberi su 494,4 GB.', '']);
  expect(dice([t(null)], 0.9e9, null)[1]).toBe('');
  expect(dice([t(null), t(null)], 0)).toEqual(['2 elementi eliminati per sempre', 'Lo spazio non è ancora tornato: possono usarlo copie o istantanee del disco.', '']);
  expect(dice([t(null)], null)).toEqual(['Un elemento eliminato per sempre', 'Orbita non ha potuto misurare quanto spazio è tornato.', '']);
  // Per pochi KB non c'è niente da spiegare.
  expect(dice([t(null, 9000)], 0)).toEqual(['Un elemento eliminato per sempre', '', '']);
  expect(dice([t('occupato')], 0)).toEqual(['Nessun elemento eliminato', '', 'Un elemento non è stato eliminato']);
});

test('prima di eliminare per sempre si dice che non si torna indietro', () => {
  expect(chiedoElimina([{ peso: 1e9 }])).toEqual({ titolo: 'Eliminare per sempre un elemento?', testo: 'Sono 1,0 GB. Dopo non si può più recuperare. Il resto del Cestino non si tocca.' });
  expect(chiedoElimina([{ peso: 1e9 }, { peso: 1e9 }])).toEqual({ titolo: 'Eliminare per sempre 2 elementi?', testo: 'Sono 2,0 GB. Dopo non si possono più recuperare. Il resto del Cestino non si tocca.' });
});

const r = (stato: VoceRegistro['stato'], x: Partial<VoceRegistro> = {}): VoceRegistro => ({ id: 1, nome: 'Cache di Chrome', via: '/a', tua: false, peso: 1e9, stato, salto: null, quando: 1, ...x });
const op = (...voci: VoceRegistro[]): Operazione => ({ numero: 1, quando: 1, voci });

test('ogni operazione del registro dice cosa c’era e come sta adesso', () => {
  expect(titoloOperazione(op(r('nel-cestino')))).toBe('Cache di Chrome');
  expect(titoloOperazione(op(r('nel-cestino'), r('saltato')))).toBe('Cache di Chrome e un altro elemento');
  expect(titoloOperazione(op(r('nel-cestino', { nome: 'a\u202eb' }), r('saltato'), r('saltato')))).toBe('a[U+202E]b e altri 2 elementi');
  // Nel titolo c'è qualcosa che si è mosso davvero, se c'è.
  expect(titoloOperazione(op(r('saltato', { nome: 'Rimasto' }), r('nel-cestino')))).toBe('Cache di Chrome e un altro elemento');
  expect(comeSta(op(r('nel-cestino')))).toBe('Nel Cestino');
  expect(comeSta(op(r('nel-cestino'), r('nel-cestino'), r('rimesso'), r('saltato')))).toBe('2 nel Cestino, 1 rimesso a posto, 1 rimasto dov’era');
  const stati: VoceRegistro['stato'][] = ['nel-cestino', 'saltato', 'rimesso', 'elimino', 'eliminato', 'svuotato', 'non-so'];
  expect(new Set(stati.flatMap(s => [comeSta(op(r(s))), comeSta(op(r(s), r(s)))])).size).toBe(stati.length * 2);
});

test('un’analisi vecchia o incompleta si dice sopra l’elenco', () => {
  const giorno = 86_400;
  const dopo = (giorni: number) => new Date((ANALISI.quando + giorni * giorno) * 1000);
  const con = (giorni: number, incompleta = false) => avvisoElenco({ ...SITUAZIONE.analisi! }, incompleta, dopo(giorni));
  expect(con(1)).toBe(null);
  expect(con(7)).toBe(null);
  expect(con(8)).toMatch(/^L’analisi è del .+: da allora qualcosa può essere cambiato\.$/);
  expect(con(0, true)).toBe('Questa analisi l’ha fatta una Orbita precedente, che non segnava tutte le date: qui può mancare qualcosa.');
});

const con = (id: number, cosa: Consiglio['cosa'], perche: Consiglio['perche'], fermo: number | null = 5) => ({ ...voci.find(v => v.id === id)!, consiglio: { cosa, perche }, fermo });

test('ogni consiglio dice cosa fare e perché, in breve e per intero', () => {
  const dice = (...x: Parameters<typeof con>) => { const c = consiglio(con(...x)); return [c.breve, c.nome, c.perche]; };
  expect(dice(chrome, 'togli', 'si-ricrea')).toEqual(['Toglilo: si ricrea da solo', 'Meglio toglierlo', 'Le app lo rifanno da sole quando serve. Di tuo non va perso niente.']);
  expect(dice(chrome, 'tieni', 'pesa-poco')).toEqual(['Tienilo: pesa poco', 'Meglio tenerlo', 'Pesa poco ed è cambiato 5 giorni fa: tornerebbe subito.']);
  expect(dice(pacchetti, 'togli', 'senza-app', 64)).toEqual(['Toglilo: l’app non si trova', 'Meglio toglierlo', 'Non cambia da 2 mesi, e macOS non trova nessuna app con questo nome.']);
  expect(dice(pacchetti, 'togli', 'fermo', 400)).toEqual(['Toglilo: fermo da un anno', 'Meglio toglierlo', 'Il progetto non cambia da un anno: è probabile che non serva più.']);
  // Fuori da un progetto si parla della voce.
  expect(consiglio({ ...con(pacchetti, 'togli', 'fermo', 400), progetto: false }).perche).toBe('Non cambia da un anno: è probabile che non serva più.');
  expect(dice(pacchetti, 'tieni', 'usato', 0)).toEqual(['Tienilo: cambiato oggi', 'Meglio tenerlo', 'È cambiato oggi: probabilmente serve ancora, e tornerebbe.']);
  expect(dice(pacchetti, 'guarda', 'dubbio')).toEqual(['Guardaci prima', 'Guardaci prima', 'Manca il file con le versioni esatte dei pacchetti.']);
  expect(dice(pacchetti, 'guarda', 'non-si-sa', null)).toEqual(['Guardaci prima', 'Guardaci prima', 'Orbita non ha potuto guardare tutto: non sa da quanto è fermo.']);
});

test('il tempo si dice come lo direbbe una persona', () => {
  const da = (g: number) => /da (.+):/.exec(consiglio(con(pacchetti, 'togli', 'fermo', g)).perche)![1];
  expect([30, 59, 60, 90, 364, 365, 729, 730].map(da)).toEqual(['30 giorni', '59 giorni', '2 mesi', '3 mesi', '12 mesi', 'un anno', 'un anno', '2 anni']);
  const fa = (g: number) => /cambiato (.+):/.exec(consiglio(con(pacchetti, 'tieni', 'usato', g)).perche)![1];
  expect([0, 1, 2, 75].map(fa)).toEqual(['oggi', 'ieri', '2 giorni fa', '2 mesi fa']);
});

test('prima quello che conviene togliere, poi quello da guardare, e in ogni parte dal più pesante', () => {
  const [a, b, c] = PULIZIA.voci;
  const ordine = unite({ ...PULIZIA, voci: [{ ...a!, consiglio: { cosa: 'tieni', perche: 'usato' } }, { ...b!, consiglio: { cosa: 'guarda', perche: 'dubbio' } }, c!, { ...c!, id: 14, peso: 1 }] });
  expect(ordine.map(v => v.id)).toEqual([temporaneo, 14, pacchetti, chrome]);
});

test('insieme si scelgono solo i verdi che conviene togliere', () => {
  const miste = [con(chrome, 'tieni', 'pesa-poco'), con(temporaneo, 'togli', 'si-ricrea'), con(pacchetti, 'togli', 'fermo', 400)];
  expect([...inBlocco(new Set(), miste, true)]).toEqual([temporaneo]);
  // Togliendo la spunta non resta scelto nessun verde, nemmeno quelli presi a mano.
  expect([...inBlocco(new Set([chrome, temporaneo, pacchetti]), miste, false)]).toEqual([pacchetti]);
});
