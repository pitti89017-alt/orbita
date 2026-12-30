import { expect, it } from 'vitest';
import type { Nodo } from '../dallapp/mappa/nodo';
import { CAPIENZA, ESEMPIO, USATI, VERDI, verdi } from './esempio';

it('i conti del disco di esempio tornano', () => {
  const guarda = (n: Nodo) => {
    if (n.figli.length) expect(Math.abs(n.figli.reduce((s, f) => s + f.peso, 0) - n.peso), n.nome).toBeLessThan(1e6);
    n.figli.forEach(guarda);
  };
  guarda(ESEMPIO);
  expect(USATI).toBeLessThan(CAPIENZA);
  expect(Math.abs(verdi(ESEMPIO) - VERDI)).toBeLessThan(1e6);
  expect(Math.round(VERDI / 1e8) / 10).toBe(32.8);
});
