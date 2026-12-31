import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { ElencoAvvio, VoceAvvio } from '../motore';
import { AllAvvio } from './AllAvvio';
import { cambiaVoce, sottotitolo } from './avvio';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const PROVA = { accesa: false, cambia: niente };
const voce = (v: Partial<VoceAvvio>): VoceAvvio => ({ id: 0, nome: 'com.ditta.x', etichetta: 'com.ditta.x', da: 'tua', accesa: true, spegnibile: true, dove: '/x.plist', ...v });
const VOCI = [
  voce({ id: 0, nome: 'Mia', etichetta: 'com.ditta.mia' }),
  voce({ id: 1, nome: 'com.ditta.spenta', etichetta: 'com.ditta.spenta', accesa: false }),
  voce({ id: 2, nome: 'com.ditta.boh', etichetta: 'com.ditta.boh', accesa: null, spegnibile: false }),
  voce({ id: 3, nome: 'com.ditta.demone', etichetta: 'com.ditta.demone', da: 'sistema', spegnibile: false }),
];
const stato = (letto: ElencoAvvio | null, errore: string | null = null) => ({ letto, errore, rileggi: async () => {} });
const pagina = (voci: VoceAvvio[], sistema = 'macos') => renderToStaticMarkup(<AllAvvio avvio={stato({ elenco: 1, sistema, voci })} prova={PROVA} />);
const interruttori = (html: string) => [...html.matchAll(/<button[^>]*role="switch"[^>]*aria-checked="(true|false)"[^>]*aria-label="([^"]*)"/g)].map(m => `${m[2]} ${m[1]}`);

test('l’interruttore c’è solo sulle voci che si possono cambiare, e dice com’è', () => {
  const html = pagina(VOCI);
  expect(interruttori(html)).toEqual(['Mia (com.ditta.mia) all’avvio true', 'com.ditta.spenta all’avvio false']);
  const t = testo(html);
  expect(t).toContain('Mia Solo per te (com.ditta.mia)');
  expect(html).not.toContain('tabindex="0"');
  // Lo stato che non si legge non si indovina.
  expect(t).toContain('com.ditta.boh Solo per te. Da qui non si cambia. Stato non noto');
  expect(t).toContain('com.ditta.demone Servizio di sistema. Da qui non si cambia. Accesa');
});

test('dice che l’elenco non è completo, e porta alle Impostazioni', () => {
  const t = testo(pagina(VOCI));
  expect(t).toContain('Mancano');
  // Lo stato non sa niente di quello che si spegne nelle Impostazioni di sistema.
  expect(t).toContain('quello che spegni in Elementi login qui può risultare acceso');
  expect(t).toContain('dal prossimo accesso');
  expect(t).toContain('Apri Elementi login');
  expect(t).toContain('Modalità prova');
});

test('su Windows non ci sono né stati né interruttori', () => {
  const html = pagina([voce({ nome: 'OneDrive', etichetta: 'OneDrive', accesa: null, spegnibile: false }), voce({ id: 1, nome: 'Audio', etichetta: 'Audio', da: 'di-tutti', accesa: null, spegnibile: false })], 'windows');
  expect(interruttori(html)).toEqual([]);
  const t = testo(html);
  for (const no of ['Accesa', 'Spenta', 'Stato non noto', 'Modalità prova', 'Elementi login']) expect(t).not.toContain(no);
  expect(t).toContain('OneDrive Solo per te');
  expect(t).toContain('Audio Per tutti gli utenti');
  expect(t).toContain('Apri Avvio nelle Impostazioni');
  // Le chiavi restano anche per le voci spente: non si lascia credere che partano tutte.
  expect(t).toContain('alcune possono essere già spente');
  // Senza interruttori l'elenco si deve poter scorrere da tastiera.
  expect(html).toMatch(/<ul[^>]*tabindex="0"[^>]*aria-label="Voci all’avvio"/);
});

test('mentre si legge, se non riesce e se non c’è niente lo dice', () => {
  const vuota = (s: ReturnType<typeof stato>) => testo(renderToStaticMarkup(<AllAvvio avvio={s} prova={PROVA} />));
  expect(vuota(stato(null))).toContain('Guardo cosa parte da solo.');
  expect(vuota(stato(null, 'negato'))).toContain('L’elenco non è riuscito. negato Riprova');
  expect(testo(pagina([]))).toContain('Nessuna voce');
  expect(testo(pagina([]))).toContain('Apri Elementi login');
});

test('il sottotitolo conta quello che si sa', () => {
  expect(sottotitolo(VOCI, 'macos')).toBe('4 voci, 1 spenta.');
  expect(sottotitolo([voce({})], 'macos')).toBe('1 voce.');
  expect(sottotitolo([voce({ accesa: null }), voce({ accesa: null })], 'windows')).toBe('2 voci.');
  expect(sottotitolo([], 'macos')).toBe('');
});

test('in modalità prova non si chiede niente al motore', async () => {
  const cambia = vi.fn(async () => {});
  await expect(cambiaVoce(VOCI[0]!, 7, false, true, cambia)).resolves.toBe('Modalità prova: non ho cambiato niente. Spegnerei la voce «Mia (com.ditta.mia)», dal prossimo accesso.');
  expect(cambia).not.toHaveBeenCalled();
  await expect(cambiaVoce(VOCI[0]!, 7, false, false, cambia)).resolves.toBe('La voce «Mia (com.ditta.mia)» è spenta, dal prossimo accesso. Quello che è aperto adesso resta aperto.');
  expect(cambia).toHaveBeenLastCalledWith(7, 0, false);
  await expect(cambiaVoce(VOCI[1]!, 7, true, false, cambia)).resolves.toBe('La voce «com.ditta.spenta» è riaccesa, dal prossimo accesso. Se è spenta in Elementi login, resta spenta.');
});
