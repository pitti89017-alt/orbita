import { expect, test } from 'vitest';
import type { VoceVista } from '../motore';
import { voce } from './finti';
import { type Aperto, senza, type Tolta } from './tolte';

const file = (id: number, nome: string, peso: number, x: Partial<VoceVista> = {}) => voce({ id, nome, peso, logica: peso, genere: 'file', file: 1, cartelle: 0, haFigli: false, ...x });
const cartella = (id: number, nome: string, figli: VoceVista[], x: Partial<VoceVista> = {}): VoceVista => {
  const somma = (che: (v: VoceVista) => number) => figli.reduce((s, f) => s + che(f), 0);
  return voce({ id, nome, figli, peso: somma(f => f.peso), logica: somma(f => f.logica), file: somma(f => f.file), cartelle: figli.filter(f => f.genere === 'cartella').length, verdi: somma(f => f.verdi), gialli: somma(f => f.gialli), ...x });
};
const VIDEO = file(6, 'video', 50, { verdi: 50 });
const FILM = () => cartella(5, 'Film', [VIDEO, file(7, 'note', 10)]);
const CASA = () => cartella(2, 'anna', [FILM(), cartella(8, 'Foto', [file(9, 'mare', 40)]), cartella(3, '.Trash', [file(4, 'vecchio', 5)]), file(10, 'lista', 1), voce({ id: null, genere: 'altri-elementi', nome: '', peso: 1, haFigli: false })], { chiave: 'personale' });
const DISCO = () => voce({ id: 1, genere: 'disco', chiave: 'disco', nome: 'Data', peso: 200, figli: [CASA(), voce({ id: 20, genere: 'gruppo', chiave: 'altro', nome: '', peso: 80, figli: [file(21, 'grosso', 80)] })] });

const passo = (id: number, nome: string, chiave: string | null = null) => ({ id, chiave, nome });
const [D, C] = [passo(1, 'Data', 'disco'), passo(2, 'anna', 'personale')];
const film = (): Aperto => ({ analisi: 9, strada: [D, C, passo(5, 'Film')], nodo: FILM() });
const video: Tolta = { analisi: 9, strada: [1, 2, 5], voce: VIDEO, svuotata: false };
const pesi = (v: VoceVista) => Object.fromEntries(v.figli.map(f => [f.nome || f.genere, f.peso]));

test('dalla cartella aperta sparisce la voce tolta, e la cartella pesa meno', () => {
  const { nodo } = senza(film(), [video], 'macos');
  expect(nodo.figli.map(f => f.nome)).toEqual(['note']);
  expect([nodo.peso, nodo.logica, nodo.file, nodo.verdi]).toEqual([10, 10, 1, 0]);
});

test('più su la voce ha solo cambiato posto: è nel Cestino, e la cartella personale pesa come prima', () => {
  const { nodo } = senza({ analisi: 9, strada: [D, C], nodo: CASA() }, [video], 'macos');
  expect(nodo.peso).toBe(CASA().peso);
  // L'ordine resta quello dell'elenco, dal più pesante; in fondo il resto.
  expect(Object.entries(pesi(nodo))).toEqual([['.Trash', 55], ['Foto', 40], ['Film', 10], ['lista', 1], ['altri-elementi', 1]]);
  const disco = senza({ analisi: 9, strada: [D], nodo: DISCO() }, [video], 'macos').nodo;
  expect([disco.peso, disco.figli[0]!.peso, disco.figli[0]!.figli.find(f => f.nome === 'Film')!.peso]).toEqual([200, CASA().peso, 10]);
});

test('quello che stava fuori dalla cartella personale passa da un gruppo all’altro', () => {
  const { nodo } = senza({ analisi: 9, strada: [D], nodo: DISCO() }, [{ analisi: 9, strada: [1, 20], voce: file(21, 'grosso', 80), svuotata: false }], 'macos');
  expect(nodo.peso).toBe(200);
  expect(nodo.figli.map(f => [f.chiave, f.peso])).toEqual([['personale', CASA().peso + 80], ['altro', 0]]);
});

test('una voce eliminata per sempre non pesa più da nessuna parte', () => {
  const { nodo } = senza({ analisi: 9, strada: [D], nodo: DISCO() }, [{ ...video, svuotata: true }], 'macos');
  const casa = nodo.figli.find(f => f.chiave === 'personale')!;
  expect([nodo.peso, casa.peso, casa.figli.find(f => f.nome === '.Trash')!.peso]).toEqual([150, CASA().peso - 50, 5]);
});

test('su Windows il Cestino sta fuori dalla cartella personale', () => {
  const disco = DISCO();
  disco.figli[1]!.figli.push(cartella(22, '$Recycle.Bin', []));
  const { nodo } = senza({ analisi: 9, strada: [D], nodo: disco }, [video], 'windows');
  expect(nodo.figli.map(f => [f.chiave, f.peso])).toEqual([['altro', 130], ['personale', CASA().peso - 50]]);
  expect(pesi(nodo.figli[0]!)).toEqual({ grosso: 80, '$Recycle.Bin': 50 });
});

test('una cartella tolta conta anche se stessa', () => {
  const nodo = cartella(5, 'Film', [cartella(11, 'Vacanze', [cartella(12, 'Mare', [VIDEO])], { cartelle: 1 }), file(7, 'note', 10)], { cartelle: 2 });
  const tolta: Tolta = { analisi: 9, strada: [1, 2, 5], voce: nodo.figli[0]!, svuotata: false };
  expect(senza({ ...film(), nodo }, [tolta], 'macos').nodo).toMatchObject({ cartelle: 0, file: 1, peso: 10 });
});

test('se ne tolgono più di una, una alla volta', () => {
  const note: Tolta = { analisi: 9, strada: [1, 2, 5], voce: file(7, 'note', 10), svuotata: false };
  expect(senza(film(), [video, note], 'macos').nodo).toMatchObject({ peso: 0, file: 0, figli: [] });
});

test('dopo una nuova analisi gli stessi numeri sono di altre voci', () => {
  const r = film();
  expect(senza(r, [{ ...video, analisi: 8 }], 'macos')).toBe(r);
});

test('senza niente da togliere, e nella cartella tolta, il ramo resta lo stesso oggetto', () => {
  const r = film();
  expect(senza(r, [], 'macos')).toBe(r);
  expect(senza(r, [{ analisi: 9, strada: [1, 2], voce: FILM(), svuotata: false }], 'macos')).toBe(r);
});
