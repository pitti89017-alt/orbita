import { expect, test } from 'vitest';
import { fetta } from './fetta';

const base = { n: 10_000, alta: 52, scorso: 0, visto: 600, aperta: null, extra: 0 };
const righe = (x: Partial<Parameters<typeof fetta>[0]>) => fetta({ ...base, ...x });

test('si disegnano solo le righe che si vedono, con un po’ di margine', () => {
  const [da, a] = righe({ scorso: 52 * 5000 });
  expect(da).toBeLessThanOrEqual(4996);
  expect(a).toBeGreaterThanOrEqual(5000 + Math.ceil(600 / 52) + 4);
  expect(a - da).toBeLessThan(60);
});

test('agli estremi non si esce dall’elenco, e un pezzo resta sempre pronto per la tastiera', () => {
  expect(righe({})[0]).toBe(0);
  expect(righe({ scorso: 52 * 10_000 })[1]).toBe(10_000);
  // L'elenco è tutto sotto o tutto sopra quello che si vede.
  const [sotto, sopra] = [righe({ scorso: -90_000 }), righe({ scorso: 9_000_000 })];
  expect([sotto[0], sotto[1] > 0]).toEqual([0, true]);
  expect([sopra[1], sopra[0] < 10_000]).toEqual([10_000, true]);
  expect(righe({ n: 3 })).toEqual([0, 3]);
  expect(righe({ n: 0 })).toEqual([0, 0]);
});

test('una riga aperta è più alta e sposta quelle dopo', () => {
  // La riga 10 è aperta e alta 300 in più: a quell'altezza si vede ancora lei.
  const [da, a] = righe({ aperta: 10, extra: 300, scorso: 52 * 11 + 250 });
  expect(da).toBeLessThanOrEqual(10);
  expect(a).toBeGreaterThan(20);
  // Molto più sotto conta solo lo spostamento.
  expect(righe({ aperta: 10, extra: 520, scorso: 52 * 1010 })).toEqual(righe({ scorso: 52 * 1000 }));
});
