import { expect, test } from 'vitest';
import { angolo, tracciato } from './etichetta';

const [W, H] = [800, 600];

test('l’etichetta sta nell’angolo più vicino al blocco', () => {
  expect(angolo({ x: 100, y: 100 }, W, H, null)).toEqual([-1, -1]);
  expect(angolo({ x: 700, y: 500 }, W, H, null)).toEqual([1, 1]);
});

test('vicino al centro resta dov’è: se no salterebbe avanti e indietro', () => {
  const sinistra = angolo({ x: 300, y: 100 }, W, H, null);
  expect(angolo({ x: 412, y: 100 }, W, H, sinistra)).toEqual([-1, -1]);
  expect(angolo({ x: 450, y: 100 }, W, H, sinistra)).toEqual([1, -1]);
});

test('la linea arriva sul bordo dell’etichetta e non ci passa mai sotto', () => {
  const targa = { x: 20, y: 44, w: 180, h: 50 };
  const punti = (b: { x: number; y: number }) => [...tracciato(b, targa, true).matchAll(/(-?[\d.]+) (-?[\d.]+)/g)].map(m => [Number(m[1]), Number(m[2])] as const);
  // Un blocco di fianco: si arriva sul lato, a mezza altezza. Uno sotto: sul bordo di sotto.
  expect(punti({ x: 400, y: 300 }).at(-1)).toEqual([200, 69]);
  expect(punti({ x: 100, y: 300 }).at(-1)).toEqual([100, 94]);
  for (const b of [{ x: 400, y: 300 }, { x: 100, y: 300 }, { x: 210, y: 200 }, { x: 0, y: 500 }])
    for (const [x, y] of punti(b)) expect(x > targa.x && x < targa.x + targa.w && y > targa.y && y < targa.y + targa.h).toBe(false);
});
