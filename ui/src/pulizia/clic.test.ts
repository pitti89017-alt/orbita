import { expect, test } from 'vitest';
import { CALMA, diFretta } from './clic';

test('il secondo clic di un doppio clic non vale per il pulsante che è appena comparso', () => {
  expect(diFretta(2, 120)).toBe(true);
  // Chi ha allungato il tempo del doppio clic nelle impostazioni del computer.
  expect(diFretta(2, 1500)).toBe(true);
  // Due clic che per il sistema sono separati, ma troppo vicini per aver letto la domanda.
  expect(diFretta(1, CALMA - 1)).toBe(true);
});

test('un clic dopo aver letto vale, e la tastiera vale sempre', () => {
  expect(diFretta(1, CALMA)).toBe(false);
  expect(diFretta(0, 0)).toBe(false);
});
