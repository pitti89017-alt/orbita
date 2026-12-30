import { expect, test } from 'vitest';
import { aggiorna } from './analisi';
import { ANALISI, SITUAZIONE } from './finti';

// Chi tiene un elenco preso dall'analisi, con le sue scelte, riparte da capo solo se l'analisi è un'altra.
test('rileggere lo spazio libero non fa sembrare nuova l’analisi', () => {
  const prima = { ...SITUAZIONE, analisi: ANALISI };
  const dopo = aggiorna(prima, { ...SITUAZIONE, liberi: 5, analisi: { ...ANALISI } });
  expect(dopo.liberi).toBe(5);
  expect(dopo.analisi).toBe(ANALISI);
  const nuova = { ...ANALISI, quando: ANALISI.quando + 1 };
  expect(aggiorna(prima, { ...SITUAZIONE, analisi: nuova }).analisi).toBe(nuova);
  expect(aggiorna(null, prima)).toBe(prima);
  expect(aggiorna(prima, { ...SITUAZIONE, analisi: null }).analisi).toBeNull();
});
