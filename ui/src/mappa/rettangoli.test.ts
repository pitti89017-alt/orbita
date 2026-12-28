import { expect, test } from 'vitest';
import { voce } from '../disco/finti';
import { albero } from './nodo';
import { dispone, type Posto, riquadri } from './rettangoli';

/** Numeri a caso ma sempre gli stessi, così un errore si può rifare. */
function caso(seme: number) {
  return () => (seme = (seme * 48271) % 2147483647) / 2147483647;
}
const area = (p: Posto) => p.w * p.h;

function controlla(pesi: number[], W: number, H: number) {
  const posti = dispone(pesi, 0, 0, W, H);
  const totale = pesi.reduce((s, x) => s + x, 0);
  expect(posti).toHaveLength(pesi.length);
  const somma = posti.reduce((s, p) => s + area(p), 0);
  expect(somma / (W * H)).toBeCloseTo(totale > 0 ? 1 : 0, 6);
  posti.forEach((p, i) => {
    expect([p.x, p.y, p.w, p.h].every(Number.isFinite)).toBe(true);
    expect(Math.min(p.x, p.y, p.w, p.h)).toBeGreaterThanOrEqual(-1e-6);
    expect(p.x + p.w).toBeLessThanOrEqual(W + 1e-6);
    expect(p.y + p.h).toBeLessThanOrEqual(H + 1e-6);
    // Ogni area è in proporzione al peso, e chi non pesa non occupa niente.
    if (totale > 0) expect(area(p) / (W * H)).toBeCloseTo(pesi[i]! / totale, 6);
  });
  const veri = posti.filter(p => area(p) > 0);
  for (let i = 0; i < veri.length; i++)
    for (let j = i + 1; j < veri.length; j++) {
      const [a, b] = [veri[i]!, veri[j]!];
      const [largo, alto] = [Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y)];
      if (largo > 1e-6 && alto > 1e-6) expect.fail(`si sovrappongono: ${JSON.stringify([a, b])}`);
    }
}

test('i_rettangoli_riempiono_tutto_senza_sovrapporsi', () => {
  const x = caso(20261228);
  for (let giro = 0; giro < 120; giro++) {
    const quanti = 1 + Math.floor(x() * 60);
    // Pesi da un byte a migliaia di terabyte, con qualche zero in mezzo.
    const pesi = Array.from({ length: quanti }, () => (x() < 0.15 ? 0 : Math.floor(10 ** (x() * 16))));
    controlla(pesi, 40 + x() * 1400, 40 + x() * 900);
  }
});

test('i casi al limite non rompono i rettangoli', () => {
  controlla([], 600, 400);
  controlla([0, 0, 0], 600, 400);
  controlla([5], 600, 400);
  controlla([Number.MAX_SAFE_INTEGER, 1], 600, 400);
  controlla(Array.from({ length: 500 }, () => 1), 600, 400);
  controlla([1, 2, 3], 1200, 3);
});

const conta = (id: number, peso: number, x = {}) => voce({ id, nome: `n${id}`, peso, haFigli: false, ...x });

test('anche nei rettangoli non manca nessuna voce dell’elenco', () => {
  const figli = Array.from({ length: 500 }, (_, i) => conta(10 + i, 90e9 / (i + 1) ** 1.3));
  const r = albero(voce({ id: 1, peso: figli.reduce((s, f) => s + f.peso, 0), figli }), v => v.nome);
  const fuori = riquadri(r, 560, 360).filter(q => !q.dentro);
  const voci = fuori.flatMap(q => (q.nodo.nome === 'Voci più piccole' ? q.nodo.figli : [q.nodo]));
  expect(voci.map(n => n.id).sort()).toEqual(figli.map(f => f.id).sort());
  expect(fuori.reduce((s, q) => s + q.w * q.h, 0)).toBeCloseTo(560 * 360, 3);
});

test('un gruppo grande mostra cosa contiene, senza uscire dai suoi bordi', () => {
  const r = albero(voce({ id: 1, peso: 100, figli: [voce({ id: 2, peso: 90, figli: [conta(3, 60), conta(4, 25)] }), conta(5, 10)] }), v => v.nome);
  const q = riquadri(r, 600, 400);
  const gruppo = q.find(x => x.nodo.id === 2)!;
  expect(gruppo.gruppo).toBe(true);
  const dentro = q.filter(x => x.dentro);
  // Dei 90 ne sono arrivati 85: i 5 che mancano restano visibili, e appartengono al gruppo.
  expect(dentro.map(x => x.nodo.id)).toEqual([3, 4, 2]);
  for (const d of dentro) {
    expect(d.x).toBeGreaterThanOrEqual(gruppo.x);
    expect(d.y).toBeGreaterThanOrEqual(gruppo.y);
    expect(d.x + d.w).toBeLessThanOrEqual(gruppo.x + gruppo.w);
    expect(d.y + d.h).toBeLessThanOrEqual(gruppo.y + gruppo.h);
  }
});
