/** Le parole della pagina Disco. Qui non c'è niente di grafico: si provano da sole. */
import { peso } from '../misure';
import type { Analisi, Conto, LetteMale, Situazione, VoceVista } from '../motore';
import type { Corsa, Esito } from './analisi';

export const intero = (n: number) => n.toLocaleString('it-IT', { useGrouping: 'always' });
export const quanti = (n: number, uno: string, piu: string) => `${intero(n)} ${n === 1 ? uno : piu}`;

const COMANDI = /[\u0000-\u001f\u007f]/g;
/** Cambiano la direzione del testo o non si vedono: servono a far sembrare un nome quello che non è. */
const NASCOSTI = /[\u0080-\u009f\u061c\u200b\u200e\u200f\u2028-\u202e\u2060\u2066-\u2069\ufeff]/g;

/** Il nome di un file come lo si può leggere: ogni carattere invisibile diventa visibile. */
export function nomeVisibile(nome: string): string {
  if (!nome.trim() && !COMANDI.test(nome)) nome = nome.replace(/ /g, '␠');
  return nome
    .replace(COMANDI, c => (c === '\u007f' ? '␡' : String.fromCharCode(0x2400 + c.charCodeAt(0))))
    .replace(NASCOSTI, c => `[U+${c.charCodeAt(0).toString(16).toUpperCase().padStart(4, '0')}]`);
}

export const nomeSistema = (sistema: string) => ({ macos: 'macOS', windows: 'Windows' })[sistema] ?? 'Sistema';

const GRUPPI: Record<string, (sistema: string) => string> = {
  disco: () => 'Disco',
  personale: () => 'Cartella personale',
  applicazioni: s => (s === 'windows' ? 'Programmi' : 'Applicazioni'),
  'altri-utenti': () => 'Altri utenti',
  sistema: nomeSistema,
  altro: () => 'Altro',
  'non-spiegato': () => 'Non spiegato',
};

export function nomeVoce(v: Pick<VoceVista, 'chiave' | 'nome'> & Partial<Pick<VoceVista, 'genere' | 'elementi'>>, sistema: string): string {
  if (v.chiave) return GRUPPI[v.chiave]?.(sistema) ?? v.chiave;
  if (v.genere === 'altri-file') return quanti(v.elementi ?? 0, 'file più piccolo', 'file più piccoli');
  if (v.genere === 'altri-elementi') return v.elementi === 1 ? 'Un altro elemento' : `Altri ${intero(v.elementi ?? 0)} elementi`;
  return nomeVisibile(v.nome);
}

const due = (n: number) => String(n).padStart(2, '0');

/** `secondi`: dal 1970, come li scrive il motore. */
export function quando(secondi: number, ora = new Date()): string {
  const d = new Date(secondi * 1000);
  const alle = `alle ${due(d.getHours())}:${due(d.getMinutes())}`;
  const giorno = (x: Date, piu = 0) => new Date(x.getFullYear(), x.getMonth(), x.getDate() + piu).getTime();
  if (giorno(d) === giorno(ora)) return `oggi ${alle}`;
  if (giorno(d) === giorno(ora, -1)) return `ieri ${alle}`;
  return `il ${data(secondi, ora)} ${alle}`;
}

/** Da quando si guarda cosa è cambiato. */
export function rispettoA(secondi: number, ora = new Date()): string {
  const mezzanotte = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const giorni = Math.round((mezzanotte(ora) - mezzanotte(new Date(secondi * 1000))) / 86_400_000);
  if (giorni < 0) return 'Rispetto all’analisi di prima.';
  if (giorni < 2) return `Rispetto a ${quando(secondi, ora)}.`;
  return `Rispetto a ${giorni} giorni fa, il ${data(secondi, ora)}.`;
}

export function data(secondi: number, ora = new Date()): string {
  const d = new Date(secondi * 1000);
  const mese = d.toLocaleDateString('it-IT', { month: 'long' });
  return `${d.getDate() === 1 ? '1º' : d.getDate()} ${mese}${d.getFullYear() === ora.getFullYear() ? '' : ` ${d.getFullYear()}`}`;
}

const cambio = (byte: number) => `lo spazio usato è ${byte > 0 ? 'aumentato' : 'diminuito'} di ${peso(Math.abs(byte))}`;
const PROMESSA = 'Orbita legge nomi e dimensioni dei file, non il contenuto. Non tocca niente senza chiedertelo.';

/** Quanti file e cartelle ci sono dentro. Niente per le parti del disco di cui si conosce solo il peso. */
export const contiene = (v: Pick<VoceVista, 'file' | 'cartelle'>) =>
  v.file || v.cartelle ? quanti(v.file, 'file', 'file') + (v.cartelle ? ` in ${quanti(v.cartelle, 'cartella', 'cartelle')}` : '') : '';

export type Frase = { forte: string; piano: string; nota: string };
/** Cosa si accende nella mappa: `g` quello che si ricrea da solo, `y` quello da controllare. */
export type Luce = 'g' | 'y';
type Momento = { situazione: Situazione | null; corsa: Corsa | null; esito: Esito; qui: VoceVista | null; luce: Luce; /** Quanto pesa quello che Orbita ha spostato nel Cestino. */ nelCestino?: number };

/** Guardando tutto il disco si dice prima cosa aspetta nel Cestino: occupa ancora spazio. Sotto il megabyte non vale la pena. */
export const aspetta = (qui: VoceVista | null, luce: Luce, nelCestino: number) => qui?.genere === 'disco' && luce === 'g' && nelCestino >= 1e6;

export function frase({ situazione: s, corsa, esito, qui, luce, nelCestino = 0 }: Momento, ora = new Date()): Frase {
  const dice = (forte: string, piano = '', nota = '') => ({ forte, piano, nota });
  const errore = esito && esito !== 'annullata' ? `Il sistema ha risposto: ${esito.errore}` : '';
  if (corsa) return corsa.pausa ? dice('In pausa.', 'Riprendi quando vuoi.') : dice('Leggo il disco.', 'Non tocco niente.');
  if (!s) return errore ? dice('Non riesco a misurare il disco.', '', errore) : dice('');
  if (errore) return dice('L’analisi non è riuscita.', '', errore);
  if (!s.analisi) return dice('Cosa occupa il disco?', `${peso(s.usati)} ancora da leggere.`, esito ? `Analisi annullata. ${PROMESSA}` : PROMESSA);

  const dopo = s.usati - s.analisi.conto.usati;
  const cartella = qui && qui.genere !== 'disco' ? qui : null;
  const fatta = `Analisi fatta ${quando(s.analisi.quando, ora)}.`;
  const nota = cartella ? [contiene(cartella) && `${contiene(cartella)}.`, lettura(cartella.lettura, s.sistema)]
    : [esito ? 'Nuova analisi annullata. Questa è quella di prima.' : Math.abs(dopo) >= 1e9 ? `Da allora ${cambio(dopo)}. Analizza di nuovo per vedere dove.` : ''];
  // La data dell'analisi c'è sempre: se il posto grande serve per altro, sta qui sotto.
  const sotto = (cartella ? nota : [fatta, ...nota]).filter(Boolean).join(' ');
  if (qui && luce === 'y') return qui.gialli ? dice(`${peso(qui.gialli)} da controllare.`, 'Decidi tu, uno per uno.', sotto) : dice('Qui non c’è niente da controllare.', '', sotto);
  if (aspetta(qui, luce, nelCestino)) return dice(`${peso(nelCestino)} nel Cestino.`, 'Occupano ancora spazio.', sotto);
  if (qui?.verdi) return dice(`${peso(qui.verdi)} si ricreano da soli.`, qui.verdi > qui.peso * 0.995 ? 'Le app li rifanno quando servono.' : 'Il resto resta dov’è.', sotto);
  if (cartella) return dice(peso(cartella.peso), `in ${nomeVoce(cartella, s.sistema)}.`, sotto);
  return dice(`${peso(s.liberi)} liberi.`, fatta, nota.join(''));
}

/** Con l'Accesso completo al disco la cartella personale si legge tutta: quelle che restano chiuse altrove non le apre nessun permesso. */
export const mancaPermesso = (m: LetteMale, sistema: string) => sistema === 'macos' && m.protettePersonali > 0;

/** Cosa può esserci nello spazio non spiegato. Si nomina solo ciò che su questo computer c'è davvero. */
export function cause(c: Conto, m: LetteMale, sistema: string): string[] {
  const chiuse = m.chiuse + m.inParte;
  return [
    ...(!m.protette ? []
      : mancaPermesso(m, sistema) ? [`${quanti(m.protette, 'cartella protetta', 'cartelle protette')} da macOS`]
      : [`${quanti(m.protette, 'cartella', 'cartelle')} che ${nomeSistema(sistema)} tiene ${m.protette === 1 ? 'chiusa' : 'chiuse'} anche con il permesso`]),
    ...(chiuse ? [`${quanti(chiuse, 'cartella', 'cartelle')} che il tuo utente non può leggere`] : []),
    ...(c.istantanee ? [`${quanti(c.istantanee, 'istantanea locale', 'istantanee locali')} di Time Machine`] : []),
    `dati che il sistema tiene per sé, come ${sistema === 'windows' ? 'la tabella dei file e i punti di ripristino' : 'l’indice dei file'}`,
  ];
}

export const nonSpiegato = ({ conto, letteMale }: Analisi, sistema: string) =>
  `Orbita non può misurarlo. Può contenere: ${cause(conto, letteMale, sistema).join('; ')}.`;

/** Quando i file letti pesano più di quello che dichiara il sistema. */
export function diTroppo(c: Conto): string {
  const mentre = Math.abs(c.cambiato) >= 50e6 ? `durante l’analisi ${cambio(c.cambiato)}` : 'alcuni file si dividono lo stesso spazio';
  return `Le righe pesano ${peso(-c.scarto)} più dello spazio usato: ${mentre}.`;
}

const AVVISI = {
  rovinato: 'L’analisi salvata era rovinata. Orbita l’ha messa da parte: analizza di nuovo il disco.',
  'versione-nuova': 'L’analisi salvata è di una Orbita più nuova. Questa non la tocca e non salva le sue.',
  'non-salvata': 'Orbita non riesce a salvare le analisi. Quando la chiudi, questa si perde.',
};
export const avviso = (a: Situazione['avviso']) => (a ? AVVISI[a] : null);

/** Perché una cartella non si è letta tutta. */
export const lettura = (l: VoceVista['lettura'], sistema: string) =>
  ({
    chiusa: 'Il tuo utente non può leggere questa cartella: il suo peso non si conosce.',
    protetta: `${nomeSistema(sistema)} protegge questa cartella: il suo peso non si conosce.`,
    'in-parte': 'Letta solo in parte: pesa più di così.',
    'solo-cloud': 'È solo nel cloud: Orbita non la scarica.',
    completa: '',
  })[l ?? 'completa'];
