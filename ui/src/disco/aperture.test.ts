import { expect, test } from 'vitest';
import type { Ramo } from '../motore';
import { aperture, clicRipetuto } from './aperture';
import { voce } from './finti';

const ramo = (id: number): Ramo => ({ strada: [], nodo: voce({ id }) });
function banco() {
  const chieste: number[] = [], arrivati: [number | null, unknown][] = [], guasti: string[] = [];
  const attese = new Map<number, { si: (r: Ramo) => void; no: (e: unknown) => void }>();
  const apri = aperture(
    id => (chieste.push(id), new Promise<Ramo>((si, no) => attese.set(id, { si, no }))),
    (r, poi) => arrivati.push([r.nodo.id, poi]),
    e => guasti.push(e),
  );
  const giro = () => new Promise(r => setTimeout(r));
  return { chieste, arrivati, guasti, apri, risponde: async (id: number) => (attese.get(id)!.si(ramo(id)), giro()), rifiuta: async (id: number, e: unknown) => (attese.get(id)!.no(e), giro()) };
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
