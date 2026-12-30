import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, expect, test, vi } from 'vitest';
import type { Rifiuto, RigaStrumento, Toglie } from '../motore';
import { Chiedo, Finito } from './Conferma';
import { STRUMENTI } from './finti';
import { inRighe, mute } from './righe';
import { Scheda } from './Scheda';
import { Sezione } from './Sezione';
import { andata, domanda, percheResta, quantoPesa } from './testi';

beforeAll(() => void vi.stubGlobal('matchMedia', () => ({ matches: false })));

const niente = () => {};
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const RIGHE = inRighe(STRUMENTI);
const di = (regola: string, nota: RigaStrumento['nota'] = null) => RIGHE.find(r => r.regola === regola && r.nota === nota)!;
const scheda = (r: RigaStrumento, ferma = false) => renderToStaticMarkup(<Scheda riga={r} ferma={ferma} togli={niente} />);
const TOGLIE: Toglie[] = ['simulatore', 'sistema', 'immagine', 'cache'];

test('prima quello che conviene togliere, poi quello da guardare, in fondo quello da tenere', () => {
  expect(RIGHE.map(r => r.consiglio)).toEqual(['togli', 'togli', 'togli', 'guarda', 'guarda', 'tieni', 'tieni']);
  expect(RIGHE[0]!.regola).toBe('docker-cache');
  expect(inRighe(null)).toEqual([]);
});

test('il tasto non c’è sul rosso, né su quello che adesso non si può togliere', () => {
  for (const r of RIGHE) {
    const conTasto = /<button[^>]*>Togli…/.test(scheda(r));
    expect(conTasto, r.regola).toBe(r.toglie !== null);
    if (r.livello === 'rosso' || r.nota) expect(conTasto).toBe(false);
  }
  expect(testo(scheda(di('simulatore', 'acceso')))).toContain('È acceso: spegnilo e riprova.');
  expect(testo(scheda(di('docker-immagine', 'piu-nomi')))).toContain('Ha più nomi');
  // Mentre si rilegge l'elenco il tasto aspetta: quello vecchio non vale più.
  expect(scheda(di('docker-cache'), true)).toMatch(/<button[^>]*disabled=""[^>]*>Togli…/);
});

test('la scheda dice cosa si perde, e che non si recupera', () => {
  const t = testo(scheda(di('docker-immagine')));
  for (const r of ['nginx:latest', 'fino a 190 MB', 'Da controllare', 'Da togliere', 'Cos’è Immagine scaricata', 'Creato da Docker', 'Se lo togli Quando ti serve va riscaricata', 'Si recupera? No: non passa dal Cestino.']) expect(t).toContain(r);
  // Quello che Orbita non toglie non passa da nessuna parte: la domanda non ha senso.
  expect(testo(scheda(di('docker-volumi')))).not.toContain('Si recupera?');
});

test('un peso che non si sa si dice', () => {
  expect(quantoPesa(di('docker-volumi'))).toBe('Non si sa quanto pesa');
  expect(testo(scheda(di('docker-volumi')))).toContain('Non si sa quanto pesa');
  expect(quantoPesa({ peso: 2e9, stima: null })).toBe('2,0 GB');
  const t = domanda({ ...di('docker-immagine'), peso: null, stima: null }).testo;
  expect(t).toContain('Docker non dice quanto pesa.');
});

test('dei backup che macOS non lascia guardare non si inventa niente', () => {
  const chiusi = { ...di('backup-telefoni'), quante: 0, peso: null };
  expect(testo(scheda(chiusi))).toContain('macOS protegge la cartella dei backup');
  expect(testo(scheda(chiusi))).not.toContain('Quanti sono');
  expect(testo(scheda(di('backup-telefoni')))).toContain('Quanti sono 2');
  expect(scheda(di('backup-telefoni'))).toMatch(/<button[^>]*>Apri nel Finder/);
});

test('la domanda dice cosa si toglie, cosa si perde e che non si torna indietro', () => {
  for (const toglie of TOGLIE) {
    const d = domanda({ ...di('docker-cache'), toglie });
    expect(d.titolo).toMatch(/^Togliere quest.+\?$/);
    expect(d.testo).toContain('Docker riparte da zero');
    expect(d.testo).toContain('Non passa dal Cestino: dopo non si può più recuperare.');
    expect(d.tasto).toMatch(/^Togli (il|la|l’)/);
  }
});

test('con la modalità prova non parte niente', () => {
  const chiedo = (prova: boolean) => renderToStaticMarkup(<Chiedo riga={di('docker-cache')} prova={prova} no={null} annulla={niente} vai={niente} />);
  expect(chiedo(false)).toMatch(/bottone-rosso[^>]*>Togli la cache/);
  expect(chiedo(true)).not.toContain('bottone-rosso');
  expect(testo(chiedo(true))).toContain('Modalità prova: Orbita non tocca nulla.');
  expect(testo(chiedo(true))).toContain('Orbita toglierebbe questa cache');
});

test('ogni rifiuto ha la sua frase', () => {
  const tutti: Rifiuto[] = ['in-uso', 'sparita', 'spento', 'non-risponde', 'resta', 'lento', 'altro', 'interrotta'];
  for (const toglie of TOGLIE) {
    const frasi = tutti.map(perche => percheResta({ toglie, chi: 'Docker', perche, parole: '' }));
    expect(new Set(frasi).size).toBe(tutti.length);
    for (const f of frasi) expect(f).toMatch(/^\p{Lu}.*\.$/u);
  }
  expect(percheResta({ toglie: 'immagine', chi: 'Docker', perche: 'altro', parole: 'conflict: <b>no</b>' })).toBe('Docker ha risposto: conflict: <b>no</b>');
});

const ORA = { sistema: 'macos', liberi: 2e11, capienza: 5e11 };
const come = (a: Partial<Parameters<typeof andata>[1]>, r: Partial<RigaStrumento> = {}, ora: typeof ORA | null = ORA) => andata({ ...di('docker-cache'), ...r }, { esito: 'tolta', perche: null, parole: '', liberati: null, ...a }, ora);

test('lo spazio è quello misurato, anche quando è zero', () => {
  expect(come({ liberati: 3.2e9 })).toEqual({ titolo: 'Hai liberato 3,2 GB.', liberato: 3.2e9, testo: 'Ora hai 200,0 GB liberi su 500,0 GB.' });
  expect(come({ liberati: 0 })).toMatchObject({ titolo: 'La cache è stata tolta', liberato: 0, testo: 'Lo spazio non è ancora tornato: sul Mac Docker lo restituisce dopo qualche minuto.' });
  expect(come({ liberati: 0 }, { chi: 'Xcode', toglie: 'simulatore' }).testo).toContain('Lo spazio non è ancora tornato');
  expect(come({ liberati: 0 }, { chi: 'Xcode', toglie: 'simulatore' }).testo).not.toContain('Docker');
  expect(come({ liberati: null }).testo).toBe('Orbita non ha potuto misurare quanto spazio è tornato.');
  expect(come({ liberati: 0 }, { stima: 'fino-a' }, { ...ORA, sistema: 'windows' }).testo).toContain('può tenerlo la cache delle compilazioni');
  // Pesava poco: non c'è niente da spiegare.
  expect(come({ liberati: 0 }, { peso: 4000 }).testo).toBe('');
});

test('se non è stata tolta lo dice, e dice perché', () => {
  expect(come({ esito: 'rimasta', perche: 'in-uso' }, { toglie: 'immagine' })).toMatchObject({ titolo: 'L’immagine non è stata tolta', liberato: 0 });
  expect(come({ esito: 'rimasta', perche: 'sparita' }, { toglie: 'sistema' }).titolo).toBe('Il sistema non c’era già più');
  expect(come({ esito: 'non-so' }).titolo).toBe('Non è chiaro com’è finita');
  expect(testo(renderToStaticMarkup(<Finito riga={di('docker-cache')} andata={{ esito: 'non-so', perche: null, parole: '', liberati: null }} ora={null} />))).toContain('Registro');
});

const sezione = (p: Partial<Parameters<typeof Sezione>[0]> = {}) => renderToStaticMarkup(<Sezione righe={RIGHE} mute={[]} legge={false} sistema="macos" aperta={null} apri={niente} stretto={false} togli={niente} riprova={niente} {...p} />);

test('la sezione dice che non passa dal Cestino, e non ha caselle da spuntare', () => {
  const html = sezione();
  expect(testo(html)).toMatch(/^Con gli strumenti del sistema Non passano dal Cestino\./);
  expect(html).not.toContain('checkbox');
  expect(testo(html)).toContain('Acceso adesso');
  // Vale per un simulatore e per un'immagine: niente “toglilo”.
  expect(testo(html)).toContain('Da togliere. Docker la ricrea da solo.');
  expect(testo(html)).not.toMatch(/Toglilo:|Tienilo/);
  expect(sezione({ righe: [] })).toBe('');
});

test('uno strumento chiuso o che non risponde si dice, con il modo di riprovare', () => {
  const muti = mute({ lettura: 1, gruppi: [{ chi: 'Docker', stato: 'spento', parole: '', righe: [] }, { chi: 'Xcode', stato: 'non-risponde', parole: 'license <b>', righe: [] }] });
  const t = testo(sezione({ righe: [], mute: muti }));
  expect(t).toContain('Docker è chiuso. Aprilo e riprova, se vuoi vedere cosa occupa.');
  expect(t).toContain('Xcode non risponde: license &lt;b&gt;');
  expect(t.match(/Riprova/g)).toHaveLength(1);
  // Mentre si riprova lo si dice, e il tasto resta al suo posto.
  const intanto = sezione({ righe: [], mute: muti, legge: true });
  expect(testo(intanto)).toContain('Guardo cosa hanno Docker e Xcode… Riprova');
  expect(intanto).not.toContain('disabled=""');
});

test('la prima volta si dice che si sta guardando', () => {
  expect(testo(sezione({ righe: [], legge: true, prima: true }))).toContain('Guardo cosa hanno Docker e Xcode');
  expect(testo(sezione({ righe: [], legge: true, prima: true, sistema: 'windows' }))).toContain('Guardo cosa ha Docker');
});

test('un nome non può diventare un pezzo di pagina, né nascondersi', () => {
  const [r] = inRighe({ lettura: 1, gruppi: [{ chi: 'Docker', stato: 'letto', parole: '', righe: [{ ...di('docker-immagine'), nome: '<img src=x>\u202egnp' }] }] });
  const html = scheda(r!) + sezione({ righe: [r!] });
  expect(html).not.toContain('<img');
  expect(html).toContain('&lt;img src=x&gt;[U+202E]gnp');
});
