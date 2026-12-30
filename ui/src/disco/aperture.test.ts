import { expect, test } from 'vitest';
import type { Ramo } from '../motore';
import { aperture, clicRipetuto, type Poi, ritrova } from './aperture';
import { voce } from './finti';

const ramo = (id: number): Ramo => ({ strada: [], nodo: voce({ id }) });
function banco() {
  const chieste: number[] = [], arrivati: [number | null, unknown][] = [], guasti: string[] = [];
  const attese = new Map<number, { si: (r: Ramo) => void; no: (e: unknown) => void }>();
  const apri = aperture(
    (_, id) => (chieste.push(id), new Promise<Ramo>((si, no) => attese.set(id, { si, no }))),
    (r, poi) => arrivati.push([r.nodo.id, poi]),
    e => guasti.push(e),
  );
  const giro = () => new Promise(r => setTimeout(r));
  return { chieste, arrivati, guasti, apri: (id: number, poi?: Poi) => apri(1, id, poi), dopo: (id: number) => apri(2, id), risponde: async (id: number) => (attese.get(id)!.si(ramo(id)), giro()), rifiuta: async (id: number, e: unknown) => (attese.get(id)!.no(e), giro()) };
}

test('lo_zoom_chiede_il_ramo_una_volta_sola', async () => {
  const b = banco();
  b.apri(7, { fuoco: 'prima' });
  b.apri(7);
  expect(b.chieste).toEqual([7]);
  await b.risponde(7);
  expect(b.arrivati).toEqual([[7, { fuoco: 'prima' }]]);
  // Finita la prima, la stessa cartella si può richiedere: dopo una nuova analisi i numeri sono altri.
  b.apri(7);
  expect(b.chieste).toEqual([7, 7]);
});

test('lo stesso numero in un’altra analisi è un’altra cartella', async () => {
  const b = banco();
  b.apri(7);
  b.dopo(7);
  expect(b.chieste).toEqual([7, 7]);
});

test('chi cambia idea vede solo l’ultima cartella chiesta', async () => {
  const b = banco();
  b.apri(7);
  b.apri(9);
  await b.risponde(9);
  await b.risponde(7);
  expect(b.arrivati).toEqual([[9, {}]]);
});

test('un errore si dice, e poi si può riprovare', async () => {
  const b = banco();
  b.apri(7);
  await b.rifiuta(7, 'Questa voce non c’è più.');
  expect(b.guasti).toEqual(['Questa voce non c’è più.']);
  b.apri(7);
  expect(b.chieste).toEqual([7, 7]);
});

test('l’errore di una richiesta superata non si mostra', async () => {
  const b = banco();
  b.apri(7);
  b.apri(9);
  await b.rifiuta(7, 'vecchio');
  expect(b.guasti).toEqual([]);
});

test('un_doppio_clic_apre_una_cartella_sola', () => {
  let ora = 1000;
  const ripetuto = clicRipetuto(() => ora);
  const clic = (x: number, y: number, dopo: number, detail = 1) => ((ora += dopo), ripetuto({ clientX: x, clientY: y, detail }));
  expect(clic(100, 100, 0)).toBe(false);
  // Il secondo clic cade nello stesso punto, ma lì adesso c'è un'altra riga: non vale.
  expect(clic(102, 99, 180, 2)).toBe(true);
  expect(clic(101, 100, 180, 3)).toBe(true);
  // Altrove, oppure più tardi, è un clic nuovo.
  expect(clic(300, 100, 120)).toBe(false);
  expect(clic(300, 100, 700)).toBe(false);
  // Invio e barra spaziatrice arrivano come clic senza puntatore: valgono sempre.
  expect(clic(0, 0, 10, 0)).toBe(false);
  expect(clic(0, 0, 10, 0)).toBe(false);
});

/** Una nuova analisi: stesse cartelle, altri numeri. */
const DISCO: Record<number, ReturnType<typeof voce>[]> = {
  90: [voce({ id: 91, chiave: 'personale', nome: 'anna' }), voce({ id: 92, chiave: 'sistema', nome: '' })],
  91: [voce({ id: 93, nome: 'Progetti' }), voce({ id: 94, nome: 'Vuota', haFigli: false }), voce({ id: null, genere: 'altri-elementi', nome: '' })],
  93: [voce({ id: 95, nome: 'sito' }), voce({ id: 96, genere: 'file', nome: 'note', haFigli: false })],
};
const passo = (nome: string, chiave: string | null = null) => ({ id: 1, chiave, nome });

test('dopo una nuova analisi si torna nella cartella di prima, o fin dove c’è ancora', async () => {
  const chieste: number[] = [];
  const dove = (...strada: Ramo['strada']) => ritrova(90, [passo('Data', 'disco'), ...strada], async id => (chieste.push(id), { strada: [], nodo: voce({ id, figli: DISCO[id] ?? [] }) }));
  const casa = passo('anna', 'personale');
  expect(await dove(casa, passo('Progetti'), passo('sito'))).toBe(95);
  expect(await dove(casa, passo('Progetti'), passo('eliminata'), passo('dentro'))).toBe(93);
  // Una cartella rimasta vuota non si apre, e un file non è una cartella.
  expect(await dove(casa, passo('Vuota'))).toBe(91);
  expect(await dove(casa, passo('Progetti'), passo('note'))).toBe(93);
  expect(await dove(passo('', 'sistema'))).toBe(92);
  chieste.length = 0;
  expect([await dove(), await ritrova(90, [], async () => { throw new Error('non serve'); })]).toEqual([90, 90]);
  expect(chieste).toEqual([]);
  // Se il motore non risponde si riparte dal disco.
  expect(await ritrova(90, [passo('Data'), casa], () => Promise.reject('no'))).toBe(90);
});
