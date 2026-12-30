import type { ComponentProps } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { AppRiga, Operazione, Pesata, Scheda, VoceRegistro } from '../motore';
import { perche, titoloOperazione } from '../pulizia/testi';
import { cerca, ordina, type Riga, unisci } from './elenco';
import { Installate } from './Installate';
import { SchedaApp } from './SchedaApp';
import type { StatoInstallate } from './stato';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const PROVA = { accesa: false, cambia: niente };
const APP: AppRiga[] = [
  { id: 0, nome: 'Zoom', versione: '6.0', editore: '', peso: null },
  { id: 1, nome: 'Blender', versione: '4.2', editore: 'Blender', peso: null },
];
const PESATE = new Map<number, Pesata>([
  [0, { id: 0, peso: 2e9, parziale: false, usata: null, editore: 'Zoom Video', icona: 'AAAA' }],
  [1, { id: 1, peso: 5e8, parziale: true, usata: null, editore: null, icona: null }],
]);

test('per nome finché si misura, poi dalla più pesante; quello che si sa guardando prende il posto', () => {
  const righe = unisci(APP, PESATE);
  expect(righe[0]).toMatchObject({ editore: 'Zoom Video', peso: 2e9, icona: 'AAAA' });
  expect(righe[1]).toMatchObject({ editore: 'Blender', parziale: true });
  expect(ordina(righe, true).map(r => r.nome)).toEqual(['Blender', 'Zoom']);
  expect(ordina(righe, false).map(r => r.nome)).toEqual(['Zoom', 'Blender']);
  // Senza peso va in fondo, non in cima.
  expect(ordina(unisci(APP, new Map([[1, PESATE.get(1)!]])), false).map(r => r.nome)).toEqual(['Blender', 'Zoom']);
  expect(cerca(righe, ' video ').map(r => r.nome)).toEqual(['Zoom']);
  expect(cerca(righe, '').length).toBe(2);
});

const stato = (s: Partial<StatoInstallate> = {}): StatoInstallate => ({
  letto: { elenco: 1, sistema: 'macos', app: APP }, errore: null, righe: ordina(unisci(APP, PESATE), false), pesate: 2, pesando: false, rileggi: niente, ...s,
});
const pagina = (s?: Partial<StatoInstallate>) => renderToStaticMarkup(<Installate installate={stato(s)} prova={PROVA} dopo={niente} />);

test('l’elenco dice quante sono e quanto pesano, e mentre misura a che punto è', () => {
  expect(testo(pagina())).toContain('2,5 GB in 2 app.');
  expect(testo(pagina({ pesando: true, pesate: 1 }))).toContain('2 app. Misuro: 1 di 2.');
  expect(testo(pagina())).toContain('Zoom Video');
  expect(pagina()).toContain('src="data:image/png;base64,AAAA"');
  expect(pagina({ letto: { elenco: 1, sistema: 'windows', app: APP } })).not.toContain('>Aperta<');
});

test('mentre cerca, se non ne trova, se non ci riesce', () => {
  expect(testo(pagina({ letto: null, righe: [] }))).toContain('Cerco le app installate');
  expect(testo(pagina({ letto: { elenco: 1, sistema: 'macos', app: [] }, righe: [] }))).toContain('Nessuna app');
  const no = testo(pagina({ letto: null, righe: [], errore: 'Il sistema non risponde.' }));
  expect(no).toContain('Il sistema non risponde.');
  expect(no).toContain('Riprova');
});

const RIGA: Riga = unisci(APP, PESATE)[0]!;
const voce = (n: number, cosa: Scheda['voci'][number]['cosa'], proposto: boolean, parziale = false) => ({ n, cosa, via: `/Users/anna/posto/${n}`, peso: 1e8, parziale, proposto });
const MAC: Scheda = { nome: 'Zoom', via: '/Applications/Zoom.app', voci: [voce(0, 'app', true), voce(1, 'dati', false), voce(2, 'cache', true)], altre: [], disinstallatore: null, comando: null };
type Cose = Partial<ComponentProps<typeof SchedaApp>>;
const scheda = (s: Cose = {}) =>
  renderToStaticMarkup(<SchedaApp app={RIGA} mac scheda={MAC} errore={null} scelti={new Set([0, 2])} scegli={niente} prova={false} avviato={false} rimasta={null} togli={niente} mostra={niente} rimuovi={niente} controlla={niente} permesso={niente} {...s} />);
const caselle = (html: string) => [...html.matchAll(/<input type="checkbox"[^>]*>/g)].map(([c]) => ({ nome: /aria-label="([^"]*)"/.exec(c)![1], scelta: c.includes('checked'), ferma: c.includes('disabled') }));
const bottoni = (html: string) => [...html.matchAll(/<button([^>]*)>(.*?)<\/button>/g)].map(([, a, t]) => ({ testo: testo(t!), fermo: a!.includes('disabled') }));

test('sul Mac l’app c’è sempre, i dati si spuntano solo a mano e si dice perché', () => {
  expect(caselle(scheda())).toEqual([
    { nome: 'L’app', scelta: true, ferma: true },
    { nome: 'Dati', scelta: false, ferma: false },
    { nome: 'Cache', scelta: true, ferma: false },
  ]);
  expect(testo(scheda())).toContain('Spuntalo solo se non ti serve più.');
  expect(testo(scheda())).toContain('Selezionati 200 MB.');
  expect(bottoni(scheda()).map(b => b.testo)).toEqual(['Disinstalla…', 'Mostra nel Finder']);
  expect(bottoni(scheda({ prova: true }))[0]!.testo).toBe('Guarda l’anteprima');
  // Finché non si sa cosa c'è, non si può fare niente.
  expect(testo(scheda({ scheda: null }))).toContain('Guardo cosa ha lasciato');
  expect(bottoni(scheda({ scheda: null }))).toEqual([]);
  // Qualcosa non si è potuto leggere.
  expect(testo(scheda({ scheda: { ...MAC, voci: [voce(0, 'app', true, true)] } }))).toContain('Come dare il permesso');
});

test('con un’altra copia si dice perché i file restano, e senza niente da togliere si può solo guardare', () => {
  const altre = testo(scheda({ scheda: { ...MAC, voci: [voce(0, 'app', true)], altre: ['/Users/anna/Downloads/Zoom.app'] } }));
  expect(altre).toContain('C’è un’altra copia');
  expect(altre).toContain('/Users/anna/Downloads/Zoom.app');
  const chiusa = scheda({ scheda: { ...MAC, voci: [] } });
  expect(testo(chiusa)).toContain('Orbita non la può togliere da qui');
  expect(bottoni(chiusa).map(b => b.testo)).toEqual(['Mostra nel Finder']);
});

test('con il suo programma di rimozione si propone quello, e poi si toglie quello che resta', () => {
  const sua: Scheda = { ...MAC, disinstallatore: '/Applications/Zoom.app/Contents/Uninstall.app' };
  expect(bottoni(scheda({ scheda: sua })).map(b => b.testo)).toEqual(['Avvia il programma di rimozione', 'Disinstalla senza…', 'Mostra nel Finder']);
  expect(bottoni(scheda({ scheda: sua, prova: true }))[0]!.fermo).toBe(true);
  expect(bottoni(scheda({ scheda: sua, avviato: true })).map(b => b.testo)).toContain('Ho finito');
  expect(testo(scheda({ scheda: sua, avviato: true, rimasta: { rimossa: false, cartella: null, si_puo: false, restano: [] } }))).toContain('è ancora al suo posto');
  const dopo = scheda({ scheda: sua, avviato: true, rimasta: { rimossa: true, cartella: null, si_puo: true, restano: [2] } });
  expect(caselle(dopo).map(c => c.nome)).toEqual(['Cache']);
  expect(bottoni(dopo).map(b => b.testo)).toEqual(['Togli quello che resta…']);
  expect(testo(scheda({ scheda: sua, avviato: true, rimasta: { rimossa: true, cartella: null, si_puo: false, restano: [] } }))).toContain('Non è rimasto niente');
});

test('su Windows si vede il comando prima di avviarlo, e dopo cosa è rimasto', () => {
  const win: Scheda = { nome: 'Zoom', via: 'C:\\Users\\anna\\AppData\\Local\\Programs\\Zoom', voci: [], altre: [], disinstallatore: null, comando: '"C:\\x\\unins.exe" /x' };
  const w = (s: Cose = {}) => scheda({ mac: false, scheda: win, ...s });
  expect(testo(w())).toContain('unins.exe');
  expect(bottoni(w()).map(b => b.testo)).toEqual(['Avvia la rimozione', 'Apri in Esplora file']);
  expect(bottoni(w({ avviato: true })).map(b => b.testo)).toContain('Ho finito');
  const resta = w({ avviato: true, rimasta: { rimossa: true, cartella: win.via, si_puo: true, restano: [] } });
  expect(bottoni(resta).map(b => b.testo)).toEqual(['Sposta la cartella nel Cestino…', 'Apri in Esplora file']);
  const altrove = w({ avviato: true, rimasta: { rimossa: true, cartella: 'D:\\Zoom', si_puo: false, restano: [] } });
  expect(bottoni(altrove).map(b => b.testo)).toEqual(['Apri in Esplora file']);
  expect(testo(w({ avviato: true, rimasta: { rimossa: true, cartella: null, si_puo: false, restano: [] } }))).toContain('Non è rimasto niente');
});

test('il registro dice di quale app è stata la disinstallazione, e perché qualcosa è rimasto', () => {
  const v: VoceRegistro = { id: 1, nome: 'com.zoom.xos', via: '/x', tua: false, peso: 1, stato: 'nel-cestino', salto: null, quando: 1, app: 'Zoom' };
  const o: Operazione = { numero: 1, quando: 1, voci: [v, { ...v, id: 2 }] };
  expect(titoloOperazione(o)).toBe('Disinstallazione di Zoom');
  expect(perche({ perche: 'app-rimasta' })).toBe('Resta perché resta l’app.');
});
