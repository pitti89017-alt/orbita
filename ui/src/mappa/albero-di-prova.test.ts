import { expect, test } from 'vitest';
import { alberoDiProva } from './albero-di-prova';
import type { Nodo } from './nodo';

const tutti = (n: Nodo): Nodo[] => [n, ...n.figli.flatMap(tutti)];

test('ogni cartella pesa quanto il suo contenuto', () => {
  for (const n of tutti(alberoDiProva())) if (n.figli.length) expect(n.figli.reduce((s, f) => s + f.peso, 0) / n.peso).toBeCloseTo(1, 9);
});

test('è sempre uguale, così due misure si possono confrontare', () => {
  const forma = (n: Nodo) => tutti(n).map(x => `${x.id} ${x.peso} ${x.accende}`).join();
  expect(forma(alberoDiProva())).toBe(forma(alberoDiProva()));
});

test('ha cinque livelli e qualcosa da accendere', () => {
  const nodi = tutti(alberoDiProva());
  expect(Math.max(...nodi.map(n => n.profondo))).toBe(5);
  expect(nodi.filter(n => n.accende === 'g').length).toBeGreaterThan(2);
});
