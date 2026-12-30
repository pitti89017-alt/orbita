import { expect, test } from 'vitest';
import type { VoceVista } from '../motore';
import { voce } from '../disco/finti';
import { nomeVoce } from '../disco/testi';
import { disponi } from './anelli';
import { albero, type Nodo, resto } from './nodo';
import { chiavi, formaDi, passaggio, type Stato } from './passaggio';

const file = (id: number, nome: string, peso: number) => voce({ id, nome, peso, genere: 'file', haFigli: false });
const cartella = (id: number, nome: string, figli: VoceVista[]) => voce({ id, nome, figli, peso: figli.reduce((s, f) => s + f.peso, 0) });
const nome = (v: VoceVista) => nomeVoce(v, 'macos');
const casa = () => cartella(1, 'casa', [cartella(2, 'Film', [file(3, 'uno', 40), file(4, 'due', 20)]), cartella(5, 'Foto', [file(6, 'mare', 30)]), file(7, 'note', 10)]);

function veduta(v: VoceVista, chiave?: string, intero = v.peso) {
  const radice = albero(v, nome, null, chiave);
  const { strati, pezzi } = disponi(radice, intero);
  const nomi = chiavi(pezzi);
  const stati: Stato[] = pezzi.map((p, i) => ({ chiave: nomi[i]!, nodo: p.nodo, livello: p.livello, forma: formaDi(p, strati) }));
  return { radice, strati, pezzi, stati };
}
const dentro = (r: Nodo, quale: string) => r.figli.find(f => f.nome === quale)!.chiave;
const trova = <T extends { chiave: string }>(tutti: T[], chiave: string) => tutti.find(x => x.chiave === chiave)!;

test('ogni blocco ha una chiave sua, anche il resto di una cartella e due voci con lo stesso nome', () => {
  const v = voce({ id: 1, nome: 'x', peso: 100, figli: [voce({ id: 2, nome: 'a', peso: 50, figli: [file(3, 'b', 20)] }), file(4, 'c', 20), file(5, 'c', 20), voce({ id: null, genere: 'altri-elementi', nome: '', peso: 5, haFigli: false })] });
  const nomi = chiavi(disponi(albero(v, nome)).pezzi);
  expect(new Set(nomi).size).toBe(nomi.length);
});

test('aprendo una cartella il suo blocco diventa il giro intero e quelli dentro restano gli stessi', () => {
  const prima = veduta(casa());
  const film = dentro(prima.radice, 'Film');
  const dopo = veduta(casa().figli[0]!, film);
  const p = passaggio(prima.stati, prima, dopo, null)!;
  const uno = trova(p.entrano, dentro(dopo.radice, 'uno'));
  // «uno» c'era già, al secondo livello: parte da lì e arriva al primo.
  expect(uno.resta).toBe(true);
  expect(uno.da).toEqual(trova(prima.stati, uno.chiave).forma);
  expect(uno.a.slice(0, 2)).toEqual([0, 40 / 60]);
  // La cartella aperta esce allargandosi a tutto il giro, dentro il foro: senza spessore non si vede più.
  const via = trova(p.escono, film);
  expect(via.a.slice(0, 2)).toEqual([0, 1]);
  expect(via.a[2]).toBe(via.a[3]);
  // Quello che stava accanto finisce tutto da una parte, senza larghezza.
  const foto = trova(p.escono, dentro(prima.radice, 'Foto'));
  expect(foto.a[1] - foto.a[0]).toBe(0);
});

test('tornando su si fa la stessa strada al contrario', () => {
  const [su, giu] = [veduta(casa()), veduta(casa().figli[0]!, dentro(veduta(casa()).radice, 'Film'))];
  const p = passaggio(giu.stati, giu, su, null)!;
  const film = trova(p.entrano, giu.radice.chiave);
  expect(film.resta).toBe(false);
  expect(film.da.slice(0, 2)).toEqual([0, 1]);
  expect(film.da[2]).toBe(film.da[3]);
  expect(trova(p.entrano, dentro(giu.radice, 'uno')).resta).toBe(true);
});

test('una voce tolta si stacca con tutto quello che contiene, e le altre chiudono il vuoto', () => {
  const prima = veduta(casa());
  const senza = casa();
  senza.figli.shift();
  senza.peso -= 60;
  const dopo = veduta(senza);
  const film = dentro(prima.radice, 'Film');
  const p = passaggio(prima.stati, prima, dopo, film)!;
  expect(p.escono.filter(x => x.stacca).map(x => x.chiave).sort()).toEqual(prima.stati.map(x => x.chiave).filter(c => c.startsWith(film) || c === resto(film)).sort());
  for (const x of p.escono.filter(x => x.stacca)) expect(x.a).toEqual(trova(prima.stati, x.chiave).forma);
  expect(trova(p.entrano, dentro(prima.radice, 'Foto')).a.slice(0, 2)).toEqual([0, 30 / 40]);
});

test('dopo una nuova analisi i numeri cambiano, i nomi no: ogni blocco ritrova il suo posto', () => {
  const rinumera = (v: VoceVista): VoceVista => ({ ...v, id: v.id! + 100, figli: v.figli.map(rinumera) });
  const [prima, dopo] = [veduta(casa()), veduta(rinumera(casa()))];
  const p = passaggio(prima.stati, prima, dopo, null)!;
  expect(p.escono).toEqual([]);
  expect(p.entrano.every(x => x.resta && x.da.every((n, i) => n === x.a[i]))).toBe(true);
});

test('due cartelle che non si toccano non hanno una strada in comune', () => {
  const altra = veduta(voce({ id: 90, nome: 'altrove', peso: 5, figli: [file(91, 'x', 5)] }), 'altrove');
  const prima = veduta(casa());
  expect(passaggio(prima.stati, prima, altra, null)).toBeNull();
});
