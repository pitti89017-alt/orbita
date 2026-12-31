import type { ComponentProps } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { StatoAnalisi } from '../disco/analisi';
import { ANALISI, PULIZIA, SITUAZIONE } from '../disco/finti';
import type { Grandi as Letti, Operazione, Salto, VoceRegistro, VoceStrumento, CambioAvvio } from '../motore';
import { Grandi } from '../grandi/Grandi';
import { unite as unisciGrandi } from '../grandi/elenco';
import { Avanzamento } from './Avanzamento';
import { Conferma, ConfermaElimina } from './Conferma';
import { unite } from './elenco';
import { Lunga } from './Lunga';
import { Pulizia } from './Pulizia';
import { Registro } from './Registro';
import { Eliminati, Spostati } from './Riepilogo';
import { SchedaVoce } from './SchedaVoce';
import { STRUMENTI } from '../strumenti/finti';
import type { StatoStrumenti } from '../strumenti/stato';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const VOCI = unite(PULIZIA);
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const PROVA = { accesa: false, cambia: niente };
const STATO: StatoAnalisi = { situazione: SITUAZIONE, corsa: null, esito: null, rilegge: false, seguita: null, tolte: [], segnaTolta: () => {}, rinfresca: async () => true, lascia: async () => 'libero', rileggi: async () => {}, analizza: async () => {}, pausa: niente, annulla: async () => {} };
type Cosa = { stato?: Partial<StatoAnalisi>; prova?: boolean; superata?: boolean; strumenti?: Partial<StatoStrumenti>; pulizia?: Partial<ComponentProps<typeof Pulizia>['pulizia']>; scelti?: number[] };
const pagina = ({ stato, pulizia, strumenti, scelti = [], prova = false, superata = false }: Cosa = {}) =>
  renderToStaticMarkup(
    <Pulizia
      stato={{ ...STATO, ...stato }}
      pulizia={{ letto: { analisi: ANALISI.quando, incompleta: false, voci: VOCI }, errore: null, conviene: 5.6e9, trova: new Map(), scelti: new Set(scelti), riprova: niente, scegli: niente, scegliInsieme: niente, deseleziona: niente, ...pulizia }}
      strumenti={{ letti: { lettura: 1, gruppi: [] }, legge: false, prima: false, rileggi: async () => {}, ...strumenti }}
      prova={{ ...PROVA, accesa: prova }}
      superata={superata}
      alDisco={niente}
      dopo={niente}
    />,
  );
const caselle = (html: string) => [...html.matchAll(/<input type="checkbox"[^>]*>/g)].map(([c]) => ({ nome: /aria-label="([^"]*)"/.exec(c)![1], scelta: c.includes('checked') }));

test('si apre con niente di scelto, e solo i verdi hanno la casella per prenderli tutti', () => {
  const c = caselle(pagina());
  expect(c.map(x => x.nome)).toEqual(['Seleziona quelli da togliere che si ricreano da soli', 'Seleziona Cache di Chrome', 'Seleziona monta[U+202E]ggio.tmp', 'Seleziona negozio/node_modules']);
  expect(c.some(x => x.scelta)).toBe(false);
  expect(pagina()).toMatch(/<button[^>]* disabled=""[^>]*>Sposta nel Cestino…/);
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

test('in modalità prova si guarda e basta, e l’interruttore lo dice', () => {
  const [spenta, accesa] = [pagina(), pagina({ prova: true })];
  expect(spenta).toMatch(/role="switch" aria-checked="false"[^>]*>.*Modalità prova/);
  expect(accesa).toMatch(/role="switch" aria-checked="true"/);
  expect(testo(accesa)).toContain('Guarda l’anteprima');
  expect(testo(accesa)).not.toContain('Sposta nel Cestino');
});

test('se Orbita ha spostato qualcosa dopo l’analisi, l’elenco lo dice', () => {
  expect(testo(pagina({ superata: true }))).toContain('Dopo questa analisi Orbita ha spostato qualcosa: l’elenco può non essere più giusto. Analizza di nuovo');
});

const a = (id: number, salto: Salto | null = null) => ({ id, peso: 1e9, libera: salto ? 0 : 1e9, trattenuti: 0, salto });
const NOMI = new Map([[1, 'Uno'], [2, 'Due']]);
const APERTA: Salto = { perche: 'app-aperta', app: 'Google Chrome' };

test('l’anteprima dice chi va e chi resta con il motivo', () => {
  const conferma = (prova: boolean, x = {}) => testo(renderToStaticMarkup(<Conferma prova={prova} nomi={NOMI} anteprima={{ piano: 1, pronto: true, tuoi: 0, voci: [a(1), a(2, APERTA)], ...x }} />));
  expect(conferma(true)).toMatch(/^Andrebbe nel Cestino un elemento .*Uno 1,0 GB .*resterebbe .*Due 1,0 GB Google Chrome è aperta: chiudila e riprova\./);
  expect(conferma(false)).toMatch(/^Spostare un elemento nel Cestino\? .*Uno 1,0 GB Un elemento resta dov’è Due /);
  expect(conferma(false, { tuoi: 1 })).toContain('È un file tuo.');
  // In prova si promette solo quello che succederebbe davvero.
  expect(conferma(true, { pronto: false })).toContain('così com’è adesso non sposterebbe niente');
});

test('eliminando dal disco non si parla di spostare', () => {
  const voci = [a(1)];
  const giro = [
    <Conferma prova={false} nomi={NOMI} guardata="cartella" anteprima={{ piano: 1, pronto: true, tuoi: 1, voci }} />,
    <Avanzamento fa="cestina" voci={[{ nome: 'Uno' }]} fatte={0} fermo={false} />,
    <Spostati nomi={NOMI} guardata="cartella" fatte={{ operazione: 1, voci }} />,
    <Spostati nomi={NOMI} guardata="cartella" fatte={{ operazione: 1, voci: [a(1, { perche: 'occupato' })] }} />,
  ].map(x => testo(renderToStaticMarkup(x)));
  expect(giro.join()).not.toMatch(/spost/i);
  expect(giro.map(t => t.split(' ').slice(0, 3).join(' '))).toEqual(['Eliminare questa cartella?', 'Elimino Uno', '1,0 GB sono', 'Niente è stato']);
  // Una cartella vuota nel Cestino non pesa: si dice quante cose, non quanti byte.
  expect(testo(renderToStaticMarkup(<Spostati nomi={NOMI} guardata="cartella" fatte={{ operazione: 1, voci: [{ ...a(1), peso: 0, libera: 0 }] }} />))).toMatch(/^Un elemento è nel Cestino Finché resta lì puoi rimetterlo a posto\. Uno/);
});

test('l’avanzamento si vede sempre e si annuncia di rado', () => {
  const voci = Array.from({ length: 100 }, (_, i) => ({ nome: `voce ${i}` }));
  const html = (fatte: number, fermo = false, v = voci) => renderToStaticMarkup(<Avanzamento fa="sposta" voci={v} fatte={fatte} fermo={fermo} />);
  expect(html(30)).toContain('max="100" value="30"');
  expect(testo(html(30))).toBe('Sposto nel Cestino voce 30 30 di 100 Fatto un quarto.');
  const detto = (n: number) => /role="status"[^>]*>([^<]*)/.exec(html(n))![1];
  expect(new Set(Array.from({ length: 101 }, (_, i) => detto(i)))).toEqual(new Set(['', 'Fatto un quarto.', 'A metà.', 'Fatti tre quarti.']));
  expect(testo(html(30, true))).toContain('Mi fermo appena ho finito con questo.');
  // Con uno solo non si finge di sapere a che punto è.
  expect(html(0, false, voci.slice(0, 1))).not.toContain('value=');
});

test('il riepilogo dice cosa è andato e cosa è rimasto', () => {
  expect(testo(renderToStaticMarkup(<Spostati nomi={NOMI} fatte={{ operazione: 1, voci: [a(1), a(2, APERTA)] }} />))).toMatch(/^1,0 GB sono nel Cestino Occupano ancora spazio.* Uno 1,0 GB Un elemento è rimasto dov’era Due 1,0 GB Google Chrome è aperta/);
});

test('lo spazio liberato si legge subito intero, anche se la scritta sale', () => {
  const html = renderToStaticMarkup(<Eliminati ora={{ liberi: 190e9, capienza: 494.4e9 }} tornate={{ liberati: 5.2e9, voci: [{ id: 1, nome: 'Uno', peso: 5.3e9, resta: null }] }} />);
  expect(html).toContain('<span class="sr-only">Hai liberato 5,2 GB.</span><span aria-hidden="true">');
  expect(testo(html)).toContain('Ora hai 190,0 GB liberi su 494,4 GB.');
});

test('eliminare per sempre dice cosa, e che non si torna indietro', () => {
  expect(testo(renderToStaticMarkup(<ConfermaElimina voci={[{ id: 1, nome: 'Uno', peso: 1e9 }]} />))).toBe('Eliminare per sempre un elemento? Sono 1,0 GB. Dopo non si può più recuperare. Il resto del Cestino non si tocca. Uno 1,0 GB');
});

const r = (id: number, stato: VoceRegistro['stato'], x: Partial<VoceRegistro> = {}): VoceRegistro => ({ id, nome: `voce ${id}`, via: `/Users/anna/voce ${id}`, tua: false, peso: 1e9, stato, salto: null, quando: 1, ...x });
const registro = (operazioni: Operazione[], { errore = null, corsa = false, prova = false, ricominciato = false, attrezzi = [], guasto = null, chiarisce = false, avvio = [] }: { avvio?: CambioAvvio[]; attrezzi?: VoceStrumento[] | null; chiarisce?: boolean; guasto?: string | null; errore?: string | null; corsa?: boolean; prova?: boolean; ricominciato?: boolean } = {}) =>
  renderToStaticMarkup(<Registro registro={{ letto: { ricominciato, operazioni, avvio }, errore, nelCestino: 1e9, superata: false, rileggi: async () => {} }} attrezzi={{ letta: attrezzi && { ricominciato: false, voci: attrezzi }, errore: guasto, chiarisce }} corsa={corsa} prova={{ ...PROVA, accesa: prova }} dopo={niente} />);

test('il registro dice com’è andata, dov’era ogni cosa, e lascia tornare indietro', () => {
  const op: Operazione = { numero: 7, quando: 1798468320, voci: [r(1, 'nel-cestino'), r(2, 'saltato', { salto: APERTA })] };
  const html = registro([op]);
  const t = testo(html);
  expect(t).toMatch(/^Registro\. 1,0 GB ancora nel Cestino\. Apri il Cestino voce 1 e un altro elemento 1 nel Cestino, 1 rimasto dov’era /);
  expect(t).toContain('voce 1 Nel Cestino. Era in /Users/anna/voce 1 1,0 GB');
  expect(t).toContain('voce 2 Rimasto dov’era. Google Chrome è aperta: chiudila e riprova. Era in');
  expect(t).toMatch(/Rimetti a posto Elimina per sempre…$/);
  // Mentre si legge il disco, e in modalità prova, non si tocca niente.
  for (const x of [{ corsa: true }, { prova: true }]) expect(registro([op], x).match(/disabled=""/g)?.length).toBe(2);
  expect(testo(registro([op], { prova: true }))).toContain('spegnila');
  expect(testo(registro([op], { corsa: true }))).toContain('Aspetta che l’analisi finisca.');
});

test('dal registro si può fare solo quello che ha ancora senso', () => {
  const uno = (stato: VoceRegistro['stato']) => testo(registro([{ numero: 1, quando: 1, voci: [r(1, stato)] }]));
  for (const s of ['rimesso', 'eliminato', 'svuotato', 'saltato', 'non-so'] as const) expect(uno(s)).not.toMatch(/Rimetti a posto|Elimina per sempre…/);
  // Una cartella eliminata a metà non torna: si può solo finire.
  expect(uno('elimino')).toMatch(/Era in \S+ \d 1,0 GB Elimina per sempre…$/);
});

test('il registro vuoto, rotto o ricominciato lo dice', () => {
  expect(testo(registro([]))).toContain('Ancora niente');
  expect(testo(registro([], { errore: 'Non si apre.' }))).toBe('Il registro non si apre. Non si apre. Riprova');
  expect(testo(registro([], { ricominciato: true }))).toContain('ne ha cominciato uno nuovo');
});

const LETTI: Letti = { analisi: 1, voci: [{ id: 5, nome: 'mare.mov', via: '/Users/anna/Film/mare.mov', peso: 3e9, modificata: 1790000000 }], sincronizzati: [2, 4e9] };
const grandi = (letti: Letti, scelti: number[] = []) =>
  renderToStaticMarkup(<Grandi stato={STATO} prova={PROVA} superata={false} alDisco={niente} dopo={niente} grandi={{ letto: { ...letti, voci: unisciGrandi(letti) }, errore: null, scelti: new Set(scelti), trova: new Map(), setScelti: niente, riprova: niente, scegli: niente, deseleziona: niente }} />);

test('i file grandi si aprono senza niente di scelto, e dicono dove stanno', () => {
  const html = grandi(LETTI);
  expect(caselle(html)).toEqual([{ nome: 'Seleziona mare.mov', scelta: false }]);
  expect(testo(html)).toMatch(/^File grandi\. 3,0 GB in 1 file\. Tutti Video Archivi .*mare\.mov \/Users\/anna\/Film .* Altri 2 file grandi \(4,0 GB\) sono in cartelle sincronizzate/);
  expect(testo(grandi({ ...LETTI, voci: [] }))).toContain('Nella tua cartella non ci sono file da 100 MB in su. Altri 2 file grandi');
});

test('diecimila righe: se ne disegnano poche, e chi ascolta sa quante sono', () => {
  const html = renderToStaticMarkup(<Lunga voci={Array.from({ length: 10_000 }, (_, i) => i)} alta={52} riga={(v, posto) => <li key={v} {...posto}>{v}</li>} />);
  expect(html.match(/<li/g)!.length).toBe(40);
  expect(html).toContain('aria-setsize="10000" aria-posinset="1"');
  expect(html).toContain(`padding-bottom:${(10_000 - 40) * 52}px`);
});

// Senza pallini WebKit, su Mac, non dice più a VoiceOver che è un elenco: va scritto.
test('gli elenchi restano elenchi per chi ascolta', () => {
  for (const [ul] of [pagina(), grandi(LETTI), registro([{ numero: 1, quando: 1, voci: [r(1, 'nel-cestino')] }])].join('').matchAll(/<[uo]l[^>]*>/g)) expect(ul).toContain('role="list"');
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

test('in fondo alla Pulizia c’è quello che non passa dal Cestino, e in cima non si conta', () => {
  const html = pagina({ strumenti: { letti: STRUMENTI } });
  const t = testo(html);
  expect(t).toMatch(/^Pulizia\. Conviene togliere 5,6 GB\./);
  expect(t.indexOf('Con gli strumenti del sistema')).toBeGreaterThan(t.indexOf('Da controllare'));
  expect(caselle(html).map(c => c.nome)).toEqual(caselle(pagina()).map(c => c.nome));
  // Anche senza niente da spostare nel Cestino.
  const sola = testo(pagina({ pulizia: { letto: { analisi: 1, incompleta: false, voci: [] }, conviene: 0 }, strumenti: { letti: STRUMENTI } }));
  expect(sola).toContain('nginx:latest');
  // Sotto c'è scritto «Da togliere»: in cima non si può dire che non conviene togliere niente.
  expect(sola).toMatch(/^Pulizia\. Niente che convenga spostare nel Cestino\./);
  const daTenere = { ...STRUMENTI, gruppi: STRUMENTI.gruppi.slice(2) };
  expect(testo(pagina({ pulizia: { conviene: 0 }, strumenti: { letti: daTenere } }))).toMatch(/^Pulizia\. Niente che convenga togliere\./);
  // Finché non si sa cosa hanno Docker e Xcode, non si dice.
  expect(testo(pagina({ pulizia: { conviene: 0 }, strumenti: { prima: true } }))).not.toContain('Niente che convenga');
  expect(sola).not.toContain('Qui non c’è niente da togliere');
});

const tolto = (x: Partial<VoceStrumento> = {}): VoceStrumento => ({ numero: 1, quando: 1798468321, toglie: 'immagine', nome: 'nginx:latest', chi: 'Docker', peso: 1.9e8, stima: 'fino-a', stato: 'tolta', perche: null, parole: '', liberati: 1.8e8, ...x });

test('nel registro quello che non passa dal Cestino sta in ordine di tempo, e non si rimette a posto', () => {
  const op: Operazione = { numero: 1, quando: 1798468320, voci: [r(1, 'nel-cestino')] };
  const html = registro([op], { attrezzi: [tolto(), tolto({ numero: 2, quando: 5, toglie: 'cache', nome: 'Cache delle compilazioni', stato: 'rimasta', perche: 'in-uso' })] });
  const t = testo(html);
  expect(t).toMatch(/nginx:latest Tolta per sempre .* 190 MB L’ha tolta Docker: non è passata dal Cestino, quindi non si può rimettere a posto\. Subito dopo il disco aveva 180 MB liberi in più\. voce 1 .*Cache delle compilazioni Rimasta dov’era/);
  // Aperta è l'ultima, che è dello strumento: nessun tasto.
  expect(html).not.toMatch(/Rimetti a posto<|Elimina per sempre…/);
  expect(testo(registro([], { attrezzi: [tolto({ stato: 'rimasta', perche: 'altro', parole: 'conflict' })] }))).toContain('Docker ha risposto: conflict');
  // Finché non si sa, o se non si può sapere, non si dice che non c'è niente.
  expect(testo(registro([]))).toContain('Ancora niente');
  expect(testo(registro([], { attrezzi: null }))).not.toContain('Ancora niente');
  expect(testo(registro([], { attrezzi: null, guasto: 'Non si apre.' }))).toMatch(/Non si vede quello che non è passato dal Cestino\. Non si apre\. Nel Cestino ancora niente/);
  expect(testo(registro([], { attrezzi: [tolto({ stato: 'non-so' })], chiarisce: true }))).toContain('Guardo com’è finita…');
  expect(testo(registro([op], { attrezzi: null, guasto: 'Non si apre.' }))).toMatch(/Non si vede quello che non è passato dal Cestino\. Non si apre\..*voce 1/);
});

test('le voci spente all’avvio stanno nel Registro, con «Riaccendi» solo sull’ultimo cambio', () => {
  const cambio = (c: Partial<CambioAvvio>): CambioAvvio => ({ numero: 1, quando: 100, nome: 'Mia', etichetta: 'com.ditta.mia', accesa: false, riaccendibile: true, ...c });
  const spenta = testo(registro([], { avvio: [cambio({})] }));
  expect(spenta).toContain('Mia Spenta all’avvio: com.ditta.mia');
  expect(spenta).toContain('com.ditta.mia');
  expect(spenta).toContain('Riaccendi');
  expect(spenta).not.toContain('Ancora niente');
  const riaccesa = testo(registro([], { avvio: [cambio({ accesa: true, riaccendibile: false })] }));
  expect(riaccesa).toContain('Mia Riaccesa all’avvio: com.ditta.mia');
  expect(riaccesa).not.toContain('Riaccendi ');
  expect(riaccesa.endsWith('Riaccendi')).toBe(false);
  // In modalità prova il tasto è fermo, e si dice perché.
  const prova = registro([], { avvio: [cambio({})], prova: true });
  expect(prova).toMatch(/<button[^>]*disabled=""[^>]*>Riaccendi<\/button>/);
  expect(testo(prova)).toContain('spegnila');
});
