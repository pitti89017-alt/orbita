import { expect, test } from 'vitest';
import { ANALISI } from '../disco/finti';
import type { VoceRegistro } from '../motore';
import { nelCestino, siElimina, siRimette, superata } from './storia';

const v = (stato: VoceRegistro['stato'], quando = 1, peso = 10): VoceRegistro => ({ id: 1, nome: 'a', via: '/a', tua: false, peso, stato, salto: null, quando });
const op = (...voci: VoceRegistro[]) => ({ numero: 1, quando: 1, voci });

test('si rimette solo quello che è intero, si elimina anche quello rimasto a metà', () => {
  const o = op(v('nel-cestino'), v('elimino'), v('rimesso'), v('eliminato'), v('svuotato'), v('saltato'), v('non-so'));
  expect(siRimette(o).map(x => x.stato)).toEqual(['nel-cestino']);
  expect(siElimina(o).map(x => x.stato)).toEqual(['nel-cestino', 'elimino']);
});

test('nel Cestino si conta solo quello che ci ha messo Orbita e che c’è ancora', () => {
  expect(nelCestino([op(v('nel-cestino'), v('rimesso')), op(v('nel-cestino', 1, 5), v('saltato'), v('svuotato'))])).toBe(15);
  expect(nelCestino([])).toBe(0);
});

test('un’analisi è superata se dopo si è mosso qualcosa', () => {
  const prima = ANALISI.quando - 5, dopo = ANALISI.quando + 5;
  const dice = (...voci: VoceRegistro[]) => superata([op(...voci)], ANALISI);
  expect(dice(v('nel-cestino', prima))).toBe(false);
  expect(dice(v('nel-cestino', prima), v('rimesso', dopo))).toBe(true);
  expect(dice(v('non-so', dopo))).toBe(true);
  // Chi è rimasto dov'era non cambia l'elenco, e nemmeno il Cestino svuotato: dentro non c'era più niente da proporre.
  expect(dice(v('saltato', dopo), v('svuotato', dopo))).toBe(false);
  expect(superata([op(v('nel-cestino', dopo))], null)).toBe(false);
});
