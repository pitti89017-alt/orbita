import { expect, it } from 'vitest';
import { passo, posa, POSE, strada, uscita } from './percorso';

it('il passo segue i riquadri', () => {
  expect(passo([0, 800, 2000], 800)).toBe(0);
  expect(passo([-400, 400, 1600], 800)).toBe(0.5);
  expect(passo([-1600, -800, 0], 800)).toBe(2);
});
it('i pezzi escono uno per volta e rientrano tutti', () => {
  const tutti = (p: number) => [0, 1, 2, 3].map(i => uscita(p, i, 4));
  expect(tutti(2)).toEqual([0, 0, 0, 0]);
  tutti(3).forEach(k => expect(k).toBeCloseTo(1));
  expect(tutti(4)).toEqual([0, 0, 0, 0]);
  const [primo, , , ultimo] = tutti(2.5);
  expect(primo).toBeGreaterThan(ultimo!);
});
it('un pezzo parte e arriva posato', () => {
  expect(strada(0)).toEqual({ fuori: 0, su: 0 });
  expect(strada(1)).toEqual({ fuori: 1, su: 0 });
});
it('a ogni passo intero la posa è quella scritta', () => POSE.largo.forEach((v, i) => expect(posa(i, 'largo')).toEqual(v)));
