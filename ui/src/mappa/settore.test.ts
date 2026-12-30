import { expect, test } from 'vitest';
import { type Forma, GIRO, passiPer, piega, settore, vivo } from './settore';

const punti = (g: NonNullable<ReturnType<typeof settore>>) => {
  const p = g.getAttribute('position').array;
  return Array.from({ length: p.length / 3 }, (_, i) => [p[i * 3]!, p[i * 3 + 1]!, p[i * 3 + 2]!] as const);
};

test('il blocco resta dentro il suo spicchio e la sua altezza', () => {
  const g = settore(0.1 * GIRO, 0.2 * GIRO, 0.4, 0.6, 0.1)!;
  for (const [x, y, z] of punti(g)) {
    const r = Math.hypot(x, y), a = Math.atan2(x, y) / GIRO;
    expect(r).toBeGreaterThan(0.399);
    expect(r).toBeLessThan(0.601);
    expect(a).toBeGreaterThan(0.099);
    expect(a).toBeLessThan(0.201);
    expect(z).toBeGreaterThanOrEqual(0);
    expect(z).toBeLessThanOrEqual(0.1001);
  }
});

test('ha una faccia di pietra e i fianchi di metallo', () => {
  expect(settore(0, 1, 0.4, 0.6, 0.1)!.groups.map(g => g.materialIndex)).toEqual([0, 1]);
});

test('gli spicchi sottilissimi non producono numeri rotti', () => {
  for (const largo of [0, 1e-9, 1e-5, 1e-3]) {
    const g = settore(1, 1 + largo, 0.4, 0.6, 0.1);
    if (g) expect(punti(g).flat().every(Number.isFinite)).toBe(true);
  }
});

test('ogni faccia guarda verso fuori: un fianco girato al contrario non si vedrebbe', () => {
  const g = settore(0.1 * GIRO, 0.3 * GIRO, 0.4, 0.6, 0.1)!;
  const p = punti(g), n = g.getAttribute('normal').array, id = [...g.getIndex()!.array];
  let girate = 0;
  for (let i = 0; i < id.length; i += 3) {
    const [a, b, c] = [id[i]!, id[i + 1]!, id[i + 2]!];
    const [u, v] = [[0, 1, 2].map(k => p[b]![k]! - p[a]![k]!), [0, 1, 2].map(k => p[c]![k]! - p[a]![k]!)] as [number[], number[]];
    const faccia = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const verso = [0, 1, 2].reduce((s, k) => s + faccia[k]! * (n[a * 3 + k]! + n[b * 3 + k]! + n[c * 3 + k]!), 0);
    if (verso < -1e-12) girate++;
  }
  expect(girate).toBe(0);
});

test('un blocco che cambia forma arriva identico a uno nato così', () => {
  const [prima, dopo]: Forma[] = [[0.1, 0.13, 0.4, 0.6, 0.1], [0.3, 0.8, 0.3, 0.5, 0.13]];
  const g = vivo(passiPer(0.5));
  expect(piega(g, prima!, true)).toBe(true);
  expect(piega(g, dopo!, true)).toBe(true);
  const nato = settore(0.3 * GIRO, 0.8 * GIRO, 0.3, 0.5, 0.13)!;
  for (const cosa of ['position', 'normal', 'uv']) expect([...g.getAttribute(cosa).array]).toEqual([...nato.getAttribute(cosa).array]);
  expect([...g.getIndex()!.array]).toEqual([...nato.getIndex()!.array]);
});

test('un blocco troppo sottile si dice, invece di disegnare facce rovesciate', () => {
  const g = vivo(4);
  for (const forma of [[0.2, 0.2, 0.4, 0.6, 0.1], [0.2, 0.4, 1, 1, 0.1], [0.2, 0.4, 0.3, 0.3, 0.004]] as Forma[]) expect(piega(g, forma, false)).toBe(false);
});
