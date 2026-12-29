import { expect, test } from 'vitest';
import { PULIZIA, SITUAZIONE, ANALISI } from '../disco/finti';
import type { Consiglio, Salto, VoceAnteprima } from '../motore';
import { aGruppi, cerca, inBlocco, quantiScelti, unite } from './elenco';
import { avvisoElenco, consiglio, perche, riassunto } from './testi';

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

const a = (id: number, x: Partial<VoceAnteprima> = {}): VoceAnteprima => ({ id, peso: 1e9, libera: 1e9, trattenuti: 0, salto: null, ...x });

test('l’anteprima dice quanto andrebbe nel Cestino e quanto spazio torna', () => {
  const r = riassunto([a(1), a(2, { peso: 2e9, libera: 1.5e9, trattenuti: 0.5e9 }), a(3, { salto: { perche: 'sparito' } })]);
  expect(r.titolo).toBe('Andrebbero nel Cestino 2 elementi');
  expect(r.spazio).toBe('Sono 3,0 GB. Lo spazio si libera solo svuotando il Cestino: almeno 2,5 GB. Il resto lo usano anche copie o istantanee del disco.');
  expect([r.vanno.map(v => v.id), r.restano.map(v => v.id)]).toEqual([[1, 2], [3]]);
  expect(r.resto).toBe('Un elemento resterebbe dov’è');
});

test('se torna tutto non si parla di copie, e uno solo è al singolare', () => {
  const r = riassunto([a(1, { libera: 1e9 - 4096, trattenuti: 4096 })]);
  expect([r.titolo, r.spazio, r.resto]).toEqual(['Andrebbe nel Cestino un elemento', 'Sono 1,0 GB. Lo spazio si libera solo svuotando il Cestino.', '']);
});

test('se non torna niente non si promette niente', () => {
  expect(riassunto([a(1, { libera: 0, trattenuti: 1e9 })]).spazio).toBe('Sono 1,0 GB, ma svuotando il Cestino lo spazio non torna: lo usano anche copie o istantanee del disco.');
});

test('se si salta tutto lo si dice', () => {
  const r = riassunto([a(1, { salto: { perche: 'cambiato' } }), a(2, { salto: { perche: 'app-aperta', app: 'Google Chrome' } })]);
  expect([r.titolo, r.spazio, r.resto]).toEqual(['Adesso non si sposterebbe niente', '', '2 elementi resterebbero dove sono']);
});

test('ogni motivo dice cosa fare o cosa è successo', () => {
  expect(perche({ perche: 'app-aperta', app: 'Google Chrome' })).toBe('Google Chrome è aperta: chiudila e riprova.');
  const altri: Exclude<Salto['perche'], 'app-aperta'>[] = ['cambiato', 'sparito', 'sincronizzato', 'vietato', 'in-uso', 'senza-permesso'];
  const frasi = altri.map(p => perche({ perche: p }));
  expect(new Set(frasi).size).toBe(altri.length);
  expect(frasi.every(f => f.endsWith('.') && f.length > 10)).toBe(true);
  // Anche il nome di un'app può provare a ingannare.
  expect(perche({ perche: 'app-aperta', app: 'a\u202eb' })).toContain('a[U+202E]b');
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
