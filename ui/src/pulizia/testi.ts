/** Le parole della pagina Pulizia. */
import type { Riga } from '../disco/Righe';
import { data, nomeVisibile, quanti } from '../disco/testi';
import { peso } from '../misure';
import type { Analisi, Consiglio, Livello, Salto, VoceAnteprima } from '../motore';
import { somma, type Voce } from './elenco';

export const LIVELLI = {
  verde: { nome: 'Si ricrea da solo', icona: 'ok', colore: 'text-luce' },
  giallo: { nome: 'Da controllare', icona: 'avviso', colore: 'text-attento' },
  rosso: { nome: 'File tuo', icona: 'persona', colore: 'text-tenue' },
  bloccato: { nome: 'Di sistema o delle app', icona: 'lucchettoPieno', colore: 'text-tenue' },
} as const satisfies Record<Livello, object>;

export const seSiToglie = (v: Pick<Voce, 'seTolgo'>): Riga[] => [['Se lo togli', v.seTolgo], ['Si recupera?', 'Sì, finché resta nel Cestino.']];

const quantoTempo = (giorni: number) =>
  giorni < 60 ? quanti(giorni, 'giorno', 'giorni') : giorni < 365 ? `${Math.floor(giorni / 30)} mesi` : giorni < 730 ? 'un anno' : `${Math.floor(giorni / 365)} anni`;
const quandoFu = (giorni: number) => ['oggi', 'ieri'][giorni] ?? `${quantoTempo(giorni)} fa`;

const COSE = {
  togli: { nome: 'Meglio toglierlo', verbo: 'Toglilo', icona: 'ok', colore: 'text-luce', scritta: 'text-luce-testo' },
  tieni: { nome: 'Meglio tenerlo', verbo: 'Tienilo', icona: 'lucchettoPieno', colore: 'text-tenue', scritta: 'text-testo' },
  guarda: { nome: 'Guardaci prima', verbo: 'Guardaci prima', icona: 'avviso', colore: 'text-attento', scritta: 'text-attento' },
} as const satisfies Record<Consiglio['cosa'], object>;

/** Il consiglio del motore, in parole: cosa fare, il motivo in due parole per la riga e per intero per la scheda. */
export function consiglio({ consiglio: { cosa, perche }, fermo, dubbio, progetto }: Pick<Voce, 'consiglio' | 'fermo' | 'dubbio' | 'progetto'>) {
  const giorni = fermo ?? 0;
  const [corto, lungo] = {
    'si-ricrea': ['si ricrea da solo', 'Le app lo rifanno da sole quando serve. Di tuo non va perso niente.'],
    'pesa-poco': ['pesa poco', `Pesa poco ed è cambiato ${quandoFu(giorni)}: tornerebbe subito.`],
    'senza-app': ['l’app non si trova', `Non cambia da ${quantoTempo(giorni)}, e macOS non trova nessuna app con questo nome.`],
    fermo: [`fermo da ${quantoTempo(giorni)}`, `${progetto ? 'Il progetto non' : 'Non'} cambia da ${quantoTempo(giorni)}: è probabile che non serva più.`],
    usato: [`cambiato ${quandoFu(giorni)}`, `È cambiato ${quandoFu(giorni)}: probabilmente serve ancora, e tornerebbe.`],
    dubbio: ['', dubbio ?? ''],
    'non-si-sa': ['', 'Orbita non ha potuto guardare tutto: non sa da quanto è fermo.'],
  }[perche] as [string, string];
  const c = COSE[cosa];
  return { ...c, corto, perche: lungo, breve: corto ? `${c.verbo}: ${corto}` : c.verbo };
}

/** Sotto il megabyte la differenza è nei blocchi del disco, non in una copia. */
const POCO = 1e6;
const COPIE = 'lo usano anche copie o istantanee del disco.';

/** Cosa succederebbe, in parole. */
export function riassunto(voci: VoceAnteprima[]) {
  const [vanno, restano] = [voci.filter(v => !v.salto), voci.filter(v => v.salto)];
  const libera = vanno.reduce((s, v) => s + v.libera, 0);
  const inizio = `Sono ${peso(somma(vanno))}`;
  const solo = 'Lo spazio si libera solo svuotando il Cestino';
  return {
    vanno,
    restano,
    titolo: !vanno.length ? 'Adesso non si sposterebbe niente' : vanno.length === 1 ? 'Andrebbe nel Cestino un elemento' : `Andrebbero nel Cestino ${quanti(vanno.length, 'elemento', 'elementi')}`,
    spazio: !vanno.length ? ''
      : somma(vanno) - libera < POCO ? `${inizio}. ${solo}.`
      : libera < POCO ? `${inizio}, ma svuotando il Cestino lo spazio non torna: ${COPIE}`
      : `${inizio}. ${solo}: almeno ${peso(libera)}. Il resto ${COPIE}`,
    resto: !restano.length ? '' : restano.length === 1 ? 'Un elemento resterebbe dov’è' : `${quanti(restano.length, 'elemento', 'elementi')} resterebbero dove sono`,
  };
}

const MOTIVI: Record<Exclude<Salto['perche'], 'app-aperta'>, string> = {
  cambiato: 'È cambiato dopo l’analisi, o è stato usato da poco.',
  sparito: 'Non c’è più.',
  sincronizzato: 'È sincronizzato: sparirebbe anche dagli altri computer.',
  vietato: 'È tra le cose che Orbita non tocca.',
  'in-uso': 'Il sistema non dice se qualcuno lo sta usando.',
  'senza-permesso': 'Orbita non può guardarne una parte.',
};
export const perche = (s: Salto) => (s.perche === 'app-aperta' ? `${nomeVisibile(s.app)} è aperta: chiudila e riprova.` : MOTIVI[s.perche]);

/** Da mostrare sopra l'elenco se può non essere giusto. */
export function avvisoElenco(a: Analisi, incompleta: boolean, ora = new Date()): string | null {
  if (incompleta) return 'Questa analisi l’ha fatta una Orbita precedente, che non segnava tutte le date: qui può mancare qualcosa.';
  const giorni = (ora.getTime() / 1000 - a.quando) / 86_400;
  return giorni > 7 ? `L’analisi è del ${data(a.quando, ora)}: da allora qualcosa può essere cambiato.` : null;
}
