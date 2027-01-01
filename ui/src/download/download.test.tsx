import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { ElencoDownload, VoceDownload } from '../motore';
import { Download } from './Download';
import { filtra, presenti, sotto, superato, unite } from './elenco';
import { lettura, type StatoDownload } from './stato';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const ADESSO = 1_800_000_000;
const GIORNO = 86_400;

const voce = (id: number, nome: string, tipo: VoceDownload['tipo'], piu: Partial<VoceDownload> = {}): VoceDownload => ({
  id, nome, via: `/Users/anna/Downloads/${nome}`, tipo, peso: 1e9, parziale: false, arrivato: ADESSO - GIORNO, sito: null, installerDi: null, fermo: null, ...piu,
});
const VOCI = [
  voce(0, 'film.mp4', 'video', { peso: 3e9, arrivato: ADESSO - 45 * GIORNO }),
  voce(1, 'Zoom.pkg', 'installer', { sito: 'zoom.us', installerDi: 'Zoom' }),
  voce(2, 'foto.jpg', 'immagine', { arrivato: 0 }),
  voce(3, 'Lavoro', 'cartella', { fermo: { perche: 'sincronizzato' }, parziale: true }),
  voce(4, 'canzone.mp3', 'audio', { sito: 'esempio.it' }),
];
const nomi = (voci: { nome: string }[]) => voci.map(v => v.nome);

test('si filtra per tipo, per età e per testo, e si propongono solo i tipi che ci sono', () => {
  const voci = unite(VOCI);
  expect(nomi(filtra(voci, 'tutti', false, '', ADESSO))).toEqual(nomi(VOCI));
  expect(nomi(filtra(voci, 'media', false, '', ADESSO))).toEqual(['film.mp4', 'foto.jpg']);
  expect(nomi(filtra(voci, 'altro', false, '', ADESSO))).toEqual(['canzone.mp3']);
  expect(nomi(filtra(voci, 'tutti', false, ' ZOOM ', ADESSO))).toEqual(['Zoom.pkg']);
  expect(nomi(filtra(voci, 'tutti', false, 'esempio', ADESSO))).toEqual(['canzone.mp3']);
  // La cartella è la stessa per tutti: cercarla non trova niente.
  expect([nomi(filtra(voci, 'tutti', false, 'anna', ADESSO)), nomi(filtra(voci, 'tutti', false, 'down', ADESSO))]).toEqual([[], []]);
  // Senza una data non si dice che è vecchio.
  expect(nomi(filtra(voci, 'tutti', true, '', ADESSO))).toEqual(['film.mp4']);
  expect(nomi(filtra(voci, 'installer', true, '', ADESSO))).toEqual([]);
  expect(presenti(voci).map(([, n]) => n)).toEqual(['Tutti', 'Installer', 'Foto e video', 'Cartelle', 'Altro']);
});

test('sotto il nome c’è la cosa più utile da sapere, e un nome non può fingere di essere un altro', () => {
  const [film, zoom, foto, lavoro, canzone] = unite(VOCI);
  expect(sotto(zoom!)).toBe('Installer di Zoom, che hai già');
  expect(sotto(canzone!)).toBe('da esempio.it');
  expect([sotto(film!), sotto(foto!)]).toEqual(['Video', 'Immagine']);
  expect(sotto(lavoro!)).toBe('È sincronizzato: sparirebbe anche dagli altri computer.');
  expect(sotto(unite([voce(9, 'a', 'cartella', { parziale: true })])[0]!)).toBe('Cartella, pesata solo in parte');
  expect(unite([voce(9, 'a\u202evom.exe', 'installer', { installerDi: 'X\u202e' })])[0]).toMatchObject({ nome: 'a[U+202E]vom.exe', installerDi: 'X[U+202E]' });
});

const elenco = (voci: VoceDownload[], piu: Partial<ElencoDownload> = {}): ElencoDownload => ({ elenco: 1, cartella: '/Users/anna/Downloads', negato: false, incompleto: false, voci, ...piu });
const stato = (letto: ElencoDownload | null, piu: Partial<StatoDownload> = {}): StatoDownload => ({
  letto: letto && { ...letto, voci: unite(letto.voci) }, errore: null, scelti: new Set(), scegli: niente, deseleziona: niente, rileggi: niente, ...piu,
});
const pagina = (s: StatoDownload, sistema = 'macos') => renderToStaticMarkup(<Download download={s} sistema={sistema} prova={{ accesa: false, cambia: niente }} dopo={niente} />);
const caselle = (html: string) => [...html.matchAll(/<input type="checkbox"[^>]*>/g)].map(([c]) => ({ nome: /aria-label="([^"]*)"/.exec(c)![1], scelta: c.includes('checked'), ferma: c.includes('aria-disabled="true"') }));

test('l’elenco dice quanto pesa, non spunta niente da solo e non lascia spuntare quello che non si toglie', () => {
  const html = pagina(stato(elenco(VOCI)));
  expect(testo(html)).toContain('7,0 GB in 5 elementi.');
  expect(testo(html)).toContain('Nessun elemento selezionato');
  expect(testo(html)).toContain('Più vecchi di 30 giorni');
  expect(caselle(html)).toEqual([
    { nome: 'Seleziona film.mp4', scelta: false, ferma: false },
    { nome: 'Seleziona Zoom.pkg', scelta: false, ferma: false },
    { nome: 'Seleziona foto.jpg', scelta: false, ferma: false },
    { nome: 'Seleziona Lavoro', scelta: false, ferma: true },
    { nome: 'Seleziona canzone.mp3', scelta: false, ferma: false },
  ]);
  // La casella ferma resta raggiungibile con le frecce, e chi ascolta ne sente il motivo.
  expect(html).not.toMatch(/<input[^>]* disabled=/);
  const detto = /<input[^>]*aria-describedby="([^"]*)"/.exec(html)![1];
  expect(testo(new RegExp(`id="${detto}"[^>]*>(.*?)</span>`).exec(html)![1]!)).toBe('È sincronizzato: sparirebbe anche dagli altri computer.');
  // La data è l’ultima che si conosce: non si chiama «arrivo». E si può sempre rileggere.
  expect(testo(html)).not.toContain('Arrivato');
  expect(testo(html)).toContain('Rileggi');
  // Senza data si scrive un trattino, non il 1970.
  expect(testo(html)).not.toContain('1970');
  // Orbita non sa se un file è stato aperto: non lo dice.
  expect(testo(html)).not.toMatch(/mai apert/i);
});

test('mentre legge, se è vuota, se non può, se non ci riesce', () => {
  expect(testo(pagina(stato(null)))).toContain('Leggo la cartella Download.');
  expect(testo(pagina(stato(elenco([]))))).toContain('La cartella Download è vuota.');
  const negata = testo(pagina(stato(elenco([], { negato: true }))));
  expect(negata).toContain('Orbita non può leggere la cartella Download.');
  expect(negata).toContain('Come dare il permesso');
  expect(testo(pagina(stato(elenco([], { negato: true })), 'windows'))).not.toContain('Come dare il permesso');
  expect(testo(pagina(stato(elenco(VOCI, { incompleto: true }))))).toContain('può mancare qualcosa');
  const no = testo(pagina(stato(null, { errore: 'Il disco non risponde.' })));
  expect(no).toContain('Il disco non risponde.');
  expect(no).toContain('Riprova');
});

test('con cinquantamila voci se ne disegnano solo poche', () => {
  const tante = Array.from({ length: 50_000 }, (_, i) => voce(i, `file-${i}.bin`, 'altro'));
  const html = pagina(stato(elenco(tante)));
  expect(caselle(html).length).toBeLessThan(60);
  expect(testo(html)).toContain('50.000 elementi');
});

test('dopo un’anteprima che trova la cartella cambiata, l’elenco va riletto', () => {
  const anteprima = (...salti: ('cambiato' | 'sparito' | 'vietato' | null)[]) => ({ piano: 1, pronto: true, tuoi: 0, voci: salti.map((s, id) => ({ id, peso: 1, libera: 1, trattenuti: 0, salto: s && { perche: s } })) });
  expect([superato(anteprima(null, 'vietato')), superato(anteprima(null, 'cambiato')), superato(anteprima('sparito')), superato(null)]).toEqual([false, true, true, false]);
});

test('una lettura che si lascia ferma il motore; senza risposta si richiede', async () => {
  const visto: string[] = [];
  const ascolta = { letto: () => void visto.push('letto'), errore: () => void visto.push('errore'), ancora: () => void visto.push('ancora') };
  const ferma = () => void visto.push('ferma');
  lettura(async () => null, ferma, ascolta);
  await new Promise(r => setTimeout(r));
  expect(visto.splice(0)).toEqual(['ancora']);
  const lascia = lettura(async () => elenco([]), ferma, ascolta);
  lascia();
  await new Promise(r => setTimeout(r));
  expect(visto).toEqual(['ferma']);
});

test('di un download con una copia identica altrove si vede il segno', () => {
  const [film, zoom, , lavoro, canzone] = unite([...VOCI.slice(0, 3), VOCI[3]!, VOCI[4]!].map(v => ({ ...v, haUnaCopia: true })));
  expect([sotto(film!), sotto(canzone!)]).toEqual(['Ha una copia identica', 'Ha una copia identica']);
  // Quello che conta di più resta davanti.
  expect(sotto(zoom!)).toBe('Installer di Zoom, che hai già');
  expect(sotto(lavoro!)).toBe('È sincronizzato: sparirebbe anche dagli altri computer.');
  expect(testo(pagina(stato(elenco([{ ...VOCI[0]!, haUnaCopia: true }]))))).toContain('Ha una copia identica');
});
