import { expect, test } from 'vitest';
import { aggiorna, sottofondo } from './analisi';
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

/** Una lettura finta: finisce quando lo dice il test, o quando la si annulla. */
function lettura() {
  let fine: (letta: boolean) => void = () => {};
  const partite: number[] = [];
  const s = sottofondo(ferma => (partite.push(1), new Promise<boolean>(r => { fine = r; ferma.addEventListener('abort', () => r(false)); })), () => {});
  return { s, partite, finisci: () => fine(true) };
}

test('chi vuole eliminare non aspetta la rilettura: la ferma, e poi riparte', async () => {
  const l = lettura();
  // Se non si sta rileggendo niente il motore è già libero.
  expect(await l.s.lascia()).toBe('libero');
  void l.s.avvia();
  expect(await l.s.lascia()).toBe('fermata');
  void l.s.avvia();
  expect(l.partite.length).toBe(2);
});

test('se il motore non sente la prima volta, si insiste finché non si ferma', async () => {
  let [chieste, fine]: [number, (letta: boolean) => void] = [0, () => {}];
  const s = sottofondo(() => new Promise(r => (fine = r)), () => void (++chieste === 3 && fine(false)));
  void s.avvia();
  expect(await s.lascia()).toBe('fermata');
  expect(chieste).toBe(3);
});

test('una rilettura finita proprio adesso ha cambiato i numeri: chi li aveva in mano deve saperlo', async () => {
  const l = lettura();
  void l.s.avvia();
  const lascia = l.s.lascia.bind(l.s);
  l.finisci();
  expect(await lascia()).toBe('finita');
});

test('due riletture insieme sono una sola', async () => {
  const l = lettura();
  const [a, b] = [l.s.avvia(), l.s.avvia()];
  l.finisci();
  await Promise.all([a, b]);
  expect(l.partite.length).toBe(1);
});
