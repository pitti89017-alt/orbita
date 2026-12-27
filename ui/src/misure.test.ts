import { expect, test } from 'vitest';
import { durata, fluidita, peso } from './misure';

test('sessanta fotogrammi al secondo senza scatti', () => {
  const f = fluidita(Array(120).fill(1000 / 60));
  expect(f.alSecondo).toBeCloseTo(60, 0);
  expect(f.lenti).toBe(0);
});

test('uno scatto si vede, anche se la media resta buona', () => {
  const f = fluidita([...Array(99).fill(16.7), 90]);
  expect(f.peggiore).toBe(90);
  expect(f.lenti).toBeCloseTo(0.01);
});

test('su uno schermo a 120 Hz il ritmo giusto è 120, non 60', () => {
  expect(fluidita(Array(100).fill(8.33)).alSecondo).toBeCloseTo(120, 0);
});

test('senza fotogrammi non inventa un numero', () => {
  expect(fluidita([])).toEqual({ alSecondo: null, peggiore: null, lenti: null });
});

test('pesi scritti come nel sistema: decimali e virgola', () => {
  expect([0, 999, 1500, 940_000_000, 32_700_000_000].map(peso)).toEqual(['0 byte', '999 byte', '2 KB', '940 MB', '32,7 GB']);
});

test('durate leggibili', () => {
  expect([420, 3240, 75_000].map(durata)).toEqual(['420 ms', '3,2 s', '1 min 15 s']);
});
