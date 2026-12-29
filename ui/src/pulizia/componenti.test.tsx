import type { ComponentProps } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { StatoAnalisi } from '../disco/analisi';
import { ANALISI, PULIZIA, SITUAZIONE } from '../disco/finti';
import type { Salto } from '../motore';
import { Esito } from './Anteprima';
import { unite } from './elenco';
import { Lunga } from './Lunga';
import { Pulizia } from './Pulizia';
import { SchedaVoce } from './SchedaVoce';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const VOCI = unite(PULIZIA);
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
type Cosa = { stato?: Partial<StatoAnalisi>; pulizia?: Partial<ComponentProps<typeof Pulizia>['pulizia']>; scelti?: number[] };
const pagina = ({ stato, pulizia, scelti = [] }: Cosa = {}) =>
  renderToStaticMarkup(
    <Pulizia
      stato={{ situazione: SITUAZIONE, corsa: null, esito: null, rileggi: async () => {}, analizza: async () => {}, pausa: niente, annulla: async () => {}, ...stato }}
      pulizia={{ letto: { analisi: ANALISI.quando, incompleta: false, voci: VOCI }, errore: null, conviene: 5.6e9, trova: new Map(), scelti: new Set(scelti), riprova: niente, scegli: niente, scegliInsieme: niente, deseleziona: niente, ...pulizia }}
      alDisco={niente}
    />,
  );
const caselle = (html: string) => [...html.matchAll(/<input type="checkbox"[^>]*>/g)].map(([c]) => ({ nome: /aria-label="([^"]*)"/.exec(c)![1], scelta: c.includes('checked') }));

test('si apre con niente di scelto, e solo i verdi hanno la casella per prenderli tutti', () => {
  const c = caselle(pagina());
  expect(c.map(x => x.nome)).toEqual(['Seleziona quelli da togliere che si ricreano da soli', 'Seleziona Cache di Chrome', 'Seleziona monta[U+202E]ggio.tmp', 'Seleziona negozio/node_modules']);
  expect(c.some(x => x.scelta)).toBe(false);
  expect(pagina()).toMatch(/<button[^>]* disabled=""[^>]*>Guarda l’anteprima/);
});

test('sotto si legge quanto si è scelto', () => {
  const t = testo(pagina({ scelti: [11, 12] }));
  expect(t).toContain('5,2 GB in 2 elementi');
  expect(t).toContain('Deseleziona');
});

test('un nome non può diventare un pezzo di pagina', () => {
  const cattiva = { ...VOCI[0]!, nome: '<img src=x onerror=alert(1)>' };
  const html = pagina({ pulizia: { letto: { analisi: 1, incompleta: false, voci: [cattiva] } } });
  expect(html).not.toContain('<img');
  expect(html).toContain('&lt;img src=x');
});

test('ogni stato dice cosa succede e cosa fare', () => {
  const t = (c: Cosa) => testo(pagina(c));
  expect(t({ stato: { corsa: { avanza: null, pausa: false } } })).toBe('Analisi in corso. Questa lista si riempie quando l’analisi è finita. Guarda l’analisi');
  expect(t({ stato: { situazione: { ...SITUAZIONE, analisi: null } } })).toMatch(/^Prima serve un’analisi\. .+ Analizza il disco$/);
  expect(t({ stato: { situazione: null, esito: { errore: 'x' } } })).toBe('Pulizia Orbita non riesce a misurare il disco. Riprova');
  expect(t({ pulizia: { letto: null, errore: 'Il disco non risponde.' } })).toBe('L’elenco non è riuscito. Il disco non risponde. Riprova');
  expect(t({ pulizia: { letto: { analisi: 1, incompleta: false, voci: [] }, conviene: 0 } })).toContain('Niente che convenga togliere.');
  expect(t({ pulizia: { letto: { analisi: 1, incompleta: false, voci: [] }, conviene: 0 } })).toContain('Qui non c’è niente da togliere');
  expect(t({ pulizia: { letto: { analisi: 1, incompleta: true, voci: VOCI } } })).toContain('Analizza di nuovo');
});

test('la scheda risponde a tutte le domande', () => {
  const t = testo(renderToStaticMarkup(<SchedaVoce voce={VOCI[1]!} />));
  for (const r of ['negozio/node_modules', '2,1 GB', 'Da controllare Meglio toglierlo Il progetto non cambia da 10 mesi: è probabile che non serva più.', 'Cos’è Pacchetti di un progetto', 'Creato da npm', 'Se lo togli Per riaprire il progetto devi reinstallare i pacchetti.', 'Si recupera? Sì, finché resta nel Cestino.', 'Modificato', 'Dove si trova /Users/anna/Progetti/negozio/node_modules']) expect(t).toContain(r);
});

test('l’anteprima dice chi andrebbe e chi resta con il motivo, e non offre di farlo', () => {
  const a = (id: number, salto: Salto | null) => ({ id, peso: 1e9, libera: salto ? 0 : 1e9, trattenuti: 0, salto });
  const html = renderToStaticMarkup(<Esito voci={[a(1, null), a(2, { perche: 'app-aperta', app: 'Google Chrome' })]} nomi={new Map([[1, 'Uno'], [2, 'Due']])} />);
  const t = testo(html);
  expect(t).toContain('Andrebbe nel Cestino un elemento');
  expect(t).toMatch(/Uno 1,0 GB .*resterebbe .*Due Google Chrome è aperta: chiudila e riprova\. 1,0 GB/);
  expect(html).not.toContain('<button');
});

test('diecimila righe: se ne disegnano poche, e chi ascolta sa quante sono', () => {
  const html = renderToStaticMarkup(<Lunga voci={Array.from({ length: 10_000 }, (_, i) => i)} alta={52} riga={(v, posto) => <li key={v} {...posto}>{v}</li>} />);
  expect(html.match(/<li/g)!.length).toBe(40);
  expect(html).toContain('aria-setsize="10000" aria-posinset="1"');
  expect(html).toContain(`padding-bottom:${(10_000 - 40) * 52}px`);
});

// Senza pallini WebKit, su Mac, non dice più a VoiceOver che è un elenco: va scritto.
test('gli elenchi restano elenchi per chi ascolta', () => {
  for (const [ul] of pagina().matchAll(/<[uo]l[^>]*>/g)) expect(ul).toContain('role="list"');
});

test('la pagina dice quanto conviene togliere, e ogni riga cosa farne', () => {
  const t = testo(pagina());
  expect(t).toMatch(/^Pulizia\. Conviene togliere 5,6 GB\./);
  expect(t).toContain('negozio/node_modules Toglilo : fermo da 10 mesi npm');
  const tieni = VOCI.map(v => ({ ...v, consiglio: { cosa: 'tieni', perche: 'usato' } as const }));
  const html = pagina({ pulizia: { letto: { analisi: 1, incompleta: false, voci: tieni }, conviene: 0 } });
  expect(testo(html)).toMatch(/^Pulizia\. Niente che convenga togliere\./);
  // Niente da consigliare, niente casella per prenderli insieme.
  expect(caselle(html).map(c => c.nome)).not.toContain('Seleziona quelli da togliere che si ricreano da soli');
});
