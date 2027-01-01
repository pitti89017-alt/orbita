import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { StatoAnalisi } from '../disco/analisi';
import type { CopiaDoppione, ElencoDoppioni } from '../motore';
import { Doppioni } from './Doppioni';
import { applica, breve, cartelle, ferme, liberabile, unite } from './elenco';
import type { StatoDoppioni } from './stato';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const GB = 1e9;

const copia = (id: number, dove: string, piu: Partial<CopiaDoppione> = {}): CopiaDoppione => {
  const nome = dove.slice(dove.lastIndexOf('/') + 1), cartella = `/Users/anna/${dove.slice(0, dove.lastIndexOf('/'))}`;
  return { id, nome, via: `/Users/anna/${dove}`, cartella, modificata: 1_800_000_000 + id, inDownload: dove.startsWith('Downloads/'), sincronizzata: false, condivide: false, ...piu };
};
// Tre gruppi: il primo ha una copia fuori da Download, il secondo è tutto in Download, il terzo ha una copia sincronizzata.
const ELENCO: ElencoDoppioni = {
  elenco: 1, annullata: false, nonViste: [], nonLetti: 0,
  gruppi: [
    { peso: 3 * GB, copie: [copia(0, 'Downloads/film.mov'), copia(1, 'Movies/film.mov'), copia(2, 'Downloads/vecchi/film.mov')] },
    { peso: 2 * GB, copie: [copia(3, 'Downloads/a.zip'), copia(4, 'Downloads/a (1).zip')] },
    { peso: GB, copie: [copia(5, 'Documents/b.pdf'), copia(6, 'Documents/OneDrive/b.pdf', { sincronizzata: true })] },
  ],
};
const gruppi = unite(ELENCO).gruppi;
const scelte = (ids: number[]) => new Set(ids);

test('di ogni gruppo resta sempre una copia, e quella sincronizzata non si sceglie', () => {
  expect([...ferme(gruppi, scelte([]))]).toEqual([[6, 'sincronizzata']]);
  expect([...ferme(gruppi, scelte([0, 2, 3, 5]))]).toEqual([[1, 'ultima'], [4, 'ultima'], [6, 'sincronizzata']]);
  expect([...ferme(gruppi, scelte([0]))]).toEqual([[6, 'sincronizzata']]);
});

test('le tre regole dicono quali sono le copie in più, e lasciano stare i gruppi che non sanno decidere', () => {
  expect(applica(gruppi, { tieni: 'vecchia' })).toEqual({ scelte: [1, 2, 4], intatti: 1 });
  // Fuori da Download: si scelgono solo quelle in Download, e solo dove ne resta una altrove.
  expect(applica(gruppi, { tieni: 'download' })).toEqual({ scelte: [0, 2], intatti: 2 });
  expect(applica(gruppi, { tieni: 'cartella', cartella: '/Users/anna/Downloads' })).toEqual({ scelte: [1], intatti: 2 });
  expect(applica(gruppi, { tieni: 'cartella', cartella: '/Users/anna/Documents' })).toEqual({ scelte: [], intatti: 3 });
  // Nessuna regola sceglie mai tutte le copie di un gruppo.
  for (const c of cartelle(gruppi)) {
    const ids = new Set(applica(gruppi, { tieni: 'cartella', cartella: c }).scelte);
    expect(gruppi.every(g => g.copie.some(x => !ids.has(x.id)))).toBe(true);
  }
});

test('le cartelle si scrivono corte, dalla più piena, e lo spazio che si libera non si gonfia', () => {
  expect([breve('/Users/anna/Documents/Foto'), breve('C:\\Users\\anna\\Downloads'), breve('/Volumes/Dati/x')]).toEqual(['Documents/Foto', 'Downloads', '/Volumes/Dati/x']);
  expect(cartelle(gruppi)[0]).toBe('/Users/anna/Downloads');
  expect(liberabile(gruppi[0]!)).toBe(6 * GB);
  // La copia sincronizzata resta comunque: si libera quella che le sta accanto.
  expect(liberabile(gruppi[2]!)).toBe(GB);
  const cloni = unite({ ...ELENCO, gruppi: [{ peso: GB, copie: [copia(0, 'a/x', { condivide: true }), copia(1, 'b/x', { condivide: true })] }] }).gruppi;
  expect(liberabile(cloni[0]!)).toBe(0);
  expect(unite({ ...ELENCO, gruppi: [{ peso: GB, copie: [copia(0, 'a/x\u202ey'), copia(1, 'b/z')] }] }).gruppi[0]!.copie[0]!.nome).toBe('x[U+202E]y');
});

const analisi = { situazione: { analisi: { quando: 1 } }, corsa: null } as unknown as StatoAnalisi;
const stato = (piu: Partial<StatoDoppioni> = {}): StatoDoppioni => ({
  letto: unite(ELENCO), corsa: null, errore: null, scelti: new Set(), scegli: niente, scegliTutte: niente, deseleziona: niente, cerca: niente, aggiorna: niente, pausa: niente, annulla: niente, ...piu,
});
const pagina = (d: StatoDoppioni, s = analisi) => renderToStaticMarkup(<Doppioni stato={s} doppioni={d} sistema="macos" prova={{ accesa: false, cambia: niente }} alDisco={niente} dopo={niente} />);
const caselle = (html: string) => [...html.matchAll(/<input type="checkbox"[^>]*>/g)].map(([c]) => ({ nome: /aria-label="([^"]*)"/.exec(c)![1], scelta: c.includes('checked'), ferma: c.includes('aria-disabled="true"') }));

test('l’elenco ha i gruppi con le loro copie, e all’inizio non è spuntato niente', () => {
  const html = pagina(stato());
  expect(testo(html)).toContain('9,0 GB di copie in più, in 3 gruppi.');
  expect(testo(html)).toContain('3 copie da 3,0 GB');
  expect(testo(html)).toContain('Nessun elemento selezionato');
  expect(testo(html)).toContain('Scegli le copie in più');
  expect(caselle(html).filter(c => c.scelta)).toEqual([]);
  expect(caselle(html).map(c => c.ferma)).toEqual([false, false, false, false, false, false, true]);
  expect(caselle(html)[1]!.nome).toBe('Seleziona film.mov in Movies');
});

test('l’ultima copia non scelta di un gruppo non si può spuntare, e dice perché', () => {
  const html = pagina(stato({ scelti: new Set([3]) }));
  expect(caselle(html).filter(c => c.nome!.includes('.zip')).map(c => [c.scelta, c.ferma])).toEqual([[true, false], [false, true]]);
  expect(testo(html)).toContain('Ne deve restare una.');
  expect(testo(html)).toContain('Sincronizzata: resta dov’è.');
});

test('finché non si è cercato la pagina lo propone, e senza analisi chiede di farla', () => {
  expect(testo(pagina(stato({ letto: null })))).toContain('Cerca i doppioni');
  const senza = { situazione: { analisi: null }, corsa: null } as unknown as StatoAnalisi;
  expect(testo(pagina(stato({ letto: null }), senza))).toContain('Prima serve un’analisi.');
});

test('mentre cerca mostra quanto ha controllato, e si può mettere in pausa o annullare', () => {
  const html = pagina(stato({ letto: null, corsa: { letti: 1.5e9, daLeggere: 6e9, pausa: false } }));
  expect(testo(html)).toContain('Controllati 1,5 GB di 6,0 GB');
  expect(html).toMatch(/<progress[^>]*max="6000000000"[^>]*value="1500000000"|<progress[^>]*value="1500000000"[^>]*max="6000000000"/);
  expect(testo(html)).toContain('Pausa');
  expect(testo(html)).toContain('Annulla');
  expect(testo(pagina(stato({ letto: null, corsa: { letti: 0, daLeggere: 0, pausa: true } })))).toMatch(/In pausa.*Riprendi/);
});

test('niente doppioni, ricerca fermata ed errore hanno le loro parole', () => {
  expect(testo(pagina(stato({ letto: { elenco: 1, annullata: false, nonViste: [], nonLetti: 0, gruppi: [] } })))).toContain('Nessun doppione.');
  expect(testo(pagina(stato({ letto: { elenco: 1, annullata: true, nonViste: [], nonLetti: 0, gruppi: [] } })))).toContain('La ricerca è stata fermata');
  expect(testo(pagina(stato({ letto: { ...unite(ELENCO), annullata: true } })))).toContain('La ricerca è stata fermata');
  expect(testo(pagina(stato({ letto: null, errore: 'Non si legge.' })))).toMatch(/La ricerca non è riuscita.*Non si legge\./);
});

test('quando non ha potuto guardare dappertutto lo dice, anche senza doppioni', () => {
  const con = (piu: Partial<ElencoDoppioni>) => testo(pagina(stato({ letto: unite({ ...ELENCO, ...piu }) })));
  const html = con({ nonViste: ['D:\\Documenti'], nonLetti: 3 });
  expect(html).toContain('Qui Orbita non può guardare: D:\\Documenti.');
  expect(html).toContain('3 cartelle o file non si sono lasciati leggere: qui può mancare qualcosa.');
  const vuota = con({ gruppi: [], nonLetti: 1 });
  expect(vuota).toContain('Una cartella o un file non si è lasciato leggere: qui può mancare qualcosa.');
  expect(vuota).toContain('In quello che Orbita ha potuto guardare non ce ne sono due identici.');
  expect(con({ gruppi: [] })).toContain('Tra i file da 1 MB in su non ce ne sono due identici.');
});

test('senza il permesso di macOS o con un’analisi di prima avvisa, come le altre pagine', () => {
  const con = (protettePersonali: number, superata = false) => {
    const s = { situazione: { sistema: 'macos', analisi: { quando: Date.now() / 1000, letteMale: { protettePersonali } } }, corsa: null } as unknown as StatoAnalisi;
    return testo(renderToStaticMarkup(<Doppioni stato={s} doppioni={stato()} sistema="macos" prova={{ accesa: false, cambia: niente }} superata={superata} alDisco={niente} dopo={niente} />));
  };
  expect(con(2)).toContain('macOS non ha lasciato leggere alcune cartelle protette');
  expect(con(0, true)).toContain('Dopo questa analisi Orbita ha spostato qualcosa');
  expect(con(0)).not.toContain('macOS non ha lasciato');
});

test('se cercare di nuovo non riesce, quello che si era trovato resta', () => {
  const html = testo(pagina(stato({ errore: 'Orbita sta già facendo un’altra cosa.' })));
  expect(html).toContain('La ricerca non è riuscita. Orbita sta già facendo un’altra cosa.');
  expect(html).toContain('3 copie da 3,0 GB');
});
