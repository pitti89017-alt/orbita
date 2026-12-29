import { expect, test } from 'vitest';
import type { Grandi } from '../motore';
import { cartella, filtra, sincronizzati, tipo, unite } from './elenco';

const g = (...nomi: string[]): Grandi => ({ analisi: 1, voci: nomi.map((nome, i) => ({ id: i, nome, via: `/Users/anna/Film/${nome}`, peso: 1e9, modificata: 1 })), sincronizzati: [0, 0] });

test('video e archivi si riconoscono dall’estensione, comunque sia scritta', () => {
  expect(['a.MOV', 'b.mkv', 'c.zip', 'd.tar.gz', 'e.DMG', 'f.psd', 'mp4', '.zip', 'g.mov.psd'].map(tipo)).toEqual(['video', 'video', 'archivio', 'archivio', 'archivio', null, null, null, null]);
});

test('si filtra per tipo e per testo insieme', () => {
  const voci = unite(g('mare.mov', 'mare.zip', 'neve.mov'));
  expect(filtra(voci, 'tutti', '').length).toBe(3);
  expect(filtra(voci, 'video', '').map(v => v.nome)).toEqual(['mare.mov', 'neve.mov']);
  expect(filtra(voci, 'video', ' MARE ').map(v => v.nome)).toEqual(['mare.mov']);
  expect(filtra(voci, 'tutti', 'anna/film').length).toBe(3);
});

test('sotto il nome c’è la cartella, anche su Windows', () => {
  expect(cartella({ nome: 'a.mov', via: '/Users/anna/Film/a.mov' })).toBe('/Users/anna/Film');
  expect(cartella({ nome: 'a.mov', via: 'C:\\Users\\anna\\a.mov' })).toBe('C:\\Users\\anna');
  // Un nome non può fingere di essere un altro.
  expect(unite(g('a\u202evom.exe'))[0]!.nome).toBe('a[U+202E]vom.exe');
});

test('i file sincronizzati non si elencano, ma si dice che ci sono', () => {
  expect(sincronizzati([0, 0])).toBe('');
  expect(sincronizzati([1, 2e9])).toBe('Un altro file grande (2,0 GB) è in una cartella sincronizzata. Orbita non lo tocca: sparirebbe anche dagli altri computer.');
  expect(sincronizzati([3, 2e9])).toBe('Altri 3 file grandi (2,0 GB) sono in cartelle sincronizzate. Orbita non li tocca: sparirebbero anche dagli altri computer.');
});
