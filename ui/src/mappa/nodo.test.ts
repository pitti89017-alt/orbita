import { expect, test } from 'vitest';
import { voce } from '../disco/finti';
import { nomeVoce } from '../disco/testi';
import { disponi } from './anelli';
import { albero, inElenco, type Nodo } from './nodo';

const nome = (v: Parameters<typeof nomeVoce>[0]) => nomeVoce(v, 'macos');
const conta = (id: number, peso: number, x = {}) => voce({ id, nome: `n${id}`, peso, haFigli: false, ...x });
/** Il primo anello, con le voci piccole che la mappa tiene insieme di nuovo separate. */
const primo = (r: Nodo, intero?: number) => disponi(r, intero).pezzi.filter(p => p.livello === 1);

test('mappa_ed_elenco_mostrano_le_stesse_voci', () => {
  const figli = Array.from({ length: 500 }, (_, i) => conta(10 + i, 90e9 / (i + 1) ** 1.3));
  figli.push(voce({ id: null, nome: '', genere: 'altri-elementi', elementi: 2801, peso: 1.1e9, haFigli: false }));
  const cartella = voce({ id: 7, peso: figli.reduce((s, f) => s + f.peso, 0), figli });
  const anello = primo(albero(cartella, nome));

  // Ogni riga dell'elenco è un blocco suo o sta nel blocco delle voci più piccole: nessuna manca, nessuna è doppia.
  const voci = anello.flatMap(p => (p.nodo.nome === 'Voci più piccole' ? p.nodo.figli : [p.nodo]));
  expect(voci.map(n => n.id).sort()).toEqual(figli.map(f => f.id).sort());
  expect(new Set(voci.map(n => n.nome))).toEqual(new Set(figli.map(nome)));
  // Stesso ordine dell'elenco, e il giro è tutto pieno.
  const ordine: (number | null)[] = anello.map(p => p.nodo.id).filter(id => id !== null);
  expect(ordine).toEqual(figli.map(f => f.id).filter(id => ordine.includes(id)));
  expect(anello.reduce((s, p) => s + p.quota, 0)).toBeCloseTo(1, 9);
});

test('nel disco intero la pietra che manca è lo spazio libero', () => {
  const disco = voce({ id: 1, genere: 'disco', peso: 308e9, figli: [conta(2, 200e9), conta(3, 88e9), conta(4, 20e9)] });
  const anello = primo(albero(disco, nome), 494.4e9);
  expect(anello.reduce((s, p) => s + p.quota, 0)).toBeCloseTo(308 / 494.4, 9);
  expect(anello.at(-1)!.da + anello.at(-1)!.quota).toBeCloseTo(308 / 494.4, 9);
});

test('quello che il motore non ha mandato resta nel blocco della sua cartella', () => {
  // Dentro «grande» è arrivato solo un file da 30: gli altri 70 sono pezzi troppo piccoli per la mappa.
  const grande = voce({ id: 2, peso: 100e9, figli: [conta(3, 30e9)] });
  const chiusa = voce({ id: 4, nome: 'mille briciole', peso: 100e9, haFigli: true, figli: [] });
  const { pezzi } = disponi(albero(voce({ id: 1, peso: 200e9, figli: [grande, chiusa] }), nome));
  const secondo = pezzi.filter(p => p.livello === 2);
  expect(secondo.map(p => [p.nodo.id, Math.round(p.quota * 200)])).toEqual([[3, 30], [2, 70], [4, 100]]);
});

test('una voce che non contiene niente non ha un secondo anello', () => {
  const { pezzi } = disponi(albero(voce({ id: 1, peso: 10e9, figli: [conta(2, 10e9)] }), nome));
  expect(pezzi.map(p => p.livello)).toEqual([1]);
});

test('una cartella vuota non disegna niente e non rompe i conti', () => {
  expect(disponi(albero(voce({ id: 1, peso: 0, figli: [], haFigli: false }), nome)).pezzi).toEqual([]);
  expect(disponi(albero(voce({ id: 1, peso: 0, figli: [conta(2, 0)] }), nome)).pezzi).toEqual([]);
});

test('lo spazio non spiegato è segnato, il resto no', () => {
  const r = albero(voce({ id: 1, genere: 'disco', peso: 30, figli: [conta(2, 20), conta(3, 10, { genere: 'non-spiegato', chiave: 'non-spiegato' })] }), nome);
  expect(r.figli.map(f => f.ignoto)).toEqual([false, true]);
});

test('si accende quello che si può togliere, e una cartella solo se è tutta così', () => {
  const r = albero(voce({
    id: 1, peso: 100, livello: null, figli: [
      conta(2, 10, { livello: 'verde', verdi: 10 }),
      conta(3, 10, { livello: 'giallo', gialli: 10 }),
      conta(4, 20, { livello: 'rosso' }),
      conta(5, 10, { livello: 'bloccato' }),
      // Dentro c'è solo roba verde, tranne qualche byte.
      conta(6, 1000, { livello: null, verdi: 999 }),
      conta(7, 10, { livello: null, verdi: 6, gialli: 4 }),
      conta(8, 10, { livello: null, gialli: 10 }),
      conta(9, 0, { livello: null }),
    ],
  }), nome);
  expect(r.accende).toBe(null);
  expect(r.figli.map(n => n.accende)).toEqual(['g', 'y', null, null, 'g', null, 'y', null]);
});

test('un blocco interno indica la riga dell’elenco che lo contiene', () => {
  const r = albero(voce({ id: 1, figli: [voce({ id: 2, figli: [voce({ id: 3, figli: [conta(4, 1)] })] })] }), nome);
  const fondo = r.figli[0]!.figli[0]!.figli[0]!;
  expect(fondo.id).toBe(4);
  expect(inElenco(fondo)?.id).toBe(2);
  expect(inElenco(r)).toBe(null);
  expect(inElenco(null)).toBe(null);
});
