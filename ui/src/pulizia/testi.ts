/** Le parole della pagina Pulizia. */
import type { Riga } from '../disco/Righe';
import { data, intero, nomeVisibile, quanti } from '../disco/testi';
import { peso } from '../misure';
import type { Analisi, Consiglio, Livello, Operazione, Resta, Salto, Tornate, VoceAnteprima, VoceRegistro } from '../motore';
import { somma, type Voce } from './elenco';

export const LIVELLI = {
  verde: { nome: 'Si ricrea da solo', icona: 'ok', colore: 'text-luce' },
  giallo: { nome: 'Da controllare', icona: 'avviso', colore: 'text-attento' },
  rosso: { nome: 'File tuo', icona: 'persona', colore: 'text-tenue' },
  bloccato: { nome: 'Di sistema o delle app', icona: 'lucchettoPieno', colore: 'text-tenue' },
} as const satisfies Record<Livello, object>;

export const RECUPERA: Riga = ['Si recupera?', 'Sì, finché resta nel Cestino.'];
export const seSiToglie = (v: Pick<Voce, 'seTolgo'>): Riga[] => [['Se lo togli', v.seTolgo], RECUPERA];

const quantoTempo = (giorni: number) =>
  giorni < 60 ? quanti(giorni, 'giorno', 'giorni') : giorni < 365 ? `${Math.floor(giorni / 30)} mesi` : giorni < 730 ? 'un anno' : `${Math.floor(giorni / 365)} anni`;
export const quandoFu = (giorni: number) => ['oggi', 'ieri'][giorni] ?? `${quantoTempo(giorni)} fa`;

export const COSE = {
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

const minuscola = (s: string) => s[0]!.toLowerCase() + s.slice(1);
const elementi = (n: number) => quanti(n, 'elemento', 'elementi');
/** `uno` se è uno solo, altrimenti `piu` dopo il numero. Niente se non ce ne sono. */
const conta = (n: number, uno: string, piu: string) => (n === 0 ? '' : n === 1 ? uno : `${elementi(n)} ${piu}`);

/** Una voce sola, scelta mentre la si guardava nel disco: lì il tasto dice «Elimina», e le parole lo seguono. */
export type Guardata = 'cartella' | 'file';
const QUESTA = { cartella: 'Questa cartella', file: 'Questo file' } as const satisfies Record<Guardata, string>;

function fileTuoi(tuoi: number, vanno: number, guardata?: Guardata) {
  if (!tuoi) return '';
  if (guardata === 'cartella') return 'È una cartella tua. Se non hai altrove una copia di quello che contiene, lo perdi quando la elimini per sempre. Se un programma la tiene uguale su più computer, sparisce subito anche dagli altri.';
  const inizio = tuoi === vanno ? (tuoi === 1 ? 'È un file tuo' : 'Sono file tuoi') : tuoi === 1 ? 'Uno è un file tuo' : `${intero(tuoi)} sono file tuoi`;
  return tuoi === 1
    ? `${inizio}. Se non ne hai una copia altrove, lo perdi quando lo elimini per sempre. Se un programma lo tiene uguale su più computer, sparisce subito anche dagli altri.`
    : `${inizio}. Se non ne hai una copia altrove, li perdi quando li elimini per sempre. Se un programma li tiene uguali su più computer, spariscono subito anche dagli altri.`;
}

/** L'anteprima in parole: cosa succederebbe in prova, o cosa si sta per fare. `tuoi`: quanti sono file dell'utente. */
export function riassunto(voci: VoceAnteprima[], { prova, tuoi = 0, guardata }: { prova: boolean; tuoi?: number; guardata?: Guardata }) {
  const [vanno, restano] = [voci.filter(v => !v.salto), voci.filter(v => v.salto)];
  const [n, uno] = [vanno.length, vanno.length === 1];
  const libera = vanno.reduce((s, v) => s + v.libera, 0);
  const inizio = `Sono ${peso(somma(vanno))}`;
  const solo = 'Lo spazio si libera solo svuotando il Cestino';
  const pesa = somma(vanno) > 0;
  const sole = vanno.filter(v => v.soloSincronizzata).length;
  const spazio = !pesa ? 'Non occupa spazio.'
    : somma(vanno) - libera < POCO ? `${inizio}. ${solo}.`
    : libera < POCO ? `${inizio}, ma svuotando il Cestino lo spazio non torna: ${COPIE}`
    : `${inizio}. ${solo}: almeno ${peso(libera)}. Il resto ${COPIE}`;
  return {
    vanno,
    restano,
    titolo: guardata
      ? !n ? `${QUESTA[guardata]} non si può eliminare` : prova ? `${QUESTA[guardata]} andrebbe nel Cestino` : `Eliminare ${minuscola(QUESTA[guardata])}?`
      : prova
      ? !n ? 'Adesso non si sposterebbe niente' : uno ? 'Andrebbe nel Cestino un elemento' : `Andrebbero nel Cestino ${elementi(n)}`
      : !n ? 'Adesso non si può spostare niente' : uno ? 'Spostare un elemento nel Cestino?' : `Spostare ${elementi(n)} nel Cestino?`,
    spazio: !n ? '' : prova ? spazio : `${guardata ? 'Va nel Cestino. ' : ''}${spazio} ${pesa ? 'Fino ad allora' : 'Finché resta lì'} puoi ${guardata === 'cartella' ? 'rimetterla a posto' : uno ? 'rimetterlo a posto' : 'rimettere tutto a posto'}.`,
    tuoi: fileTuoi(tuoi, n, guardata),
    sole: sole ? `Di ${sole === 1 ? 'un' : intero(sole)} file resta solo la copia sincronizzata: se la cancelli da un altro dispositivo, sparisce anche qui.` : '',
    resto: prova ? conta(restano.length, 'Un elemento resterebbe dov’è', 'resterebbero dove sono') : conta(restano.length, 'Un elemento resta dov’è', 'restano dove sono'),
  };
}

/** Com'è andato lo spostamento. */
export function spostati(voci: VoceAnteprima[], guardata?: Guardata) {
  const [fatti, restano] = [voci.filter(v => !v.salto), voci.filter(v => v.salto)];
  const dubbi = restano.some(v => v.salto!.perche === 'non-so');
  const pesano = somma(fatti) > 0;
  return {
    fatti,
    restano,
    titolo: pesano ? `${peso(somma(fatti))} sono nel Cestino` : conta(fatti.length, 'Un elemento è nel Cestino', 'sono nel Cestino') || (guardata ? 'Niente è stato eliminato' : 'Nessun elemento spostato'),
    testo: pesano ? 'Occupano ancora spazio, finché non li elimini per sempre o svuoti il Cestino.'
      : fatti.length ? `Finché resta lì puoi ${fatti.length === 1 ? 'rimetterlo' : 'rimettere tutto'} a posto.` : dubbi ? '' : 'È rimasto tutto al suo posto.',
    resto: dubbi ? conta(restano.length, 'Un elemento da guardare', 'da guardare') : conta(restano.length, 'Un elemento è rimasto dov’era', 'sono rimasti dov’erano'),
  };
}

const divise = (voci: Tornate['voci']) => ({ fatti: voci.filter(v => !v.resta), restano: voci.filter(v => v.resta) });

export function rimessi(voci: Tornate['voci']) {
  const { fatti, restano } = divise(voci);
  return {
    fatti,
    restano,
    titolo: conta(fatti.length, 'Un elemento è tornato al suo posto', 'sono tornati al loro posto') || 'Nessun elemento rimesso a posto',
    testo: '',
    resto: conta(restano.length, 'Un elemento non è tornato', 'non sono tornati'),
  };
}

/** `ora`: quanto spazio c'è adesso, se si sa. `liberati` è misurato: può essere meno di quello che pesavano. */
export function eliminati({ voci, liberati }: Tornate, ora: { liberi: number; capienza: number } | null) {
  const { fatti, restano } = divise(voci);
  const liberato = fatti.length && (liberati ?? 0) >= POCO ? liberati! : 0;
  return {
    fatti,
    restano,
    /** I byte da mostrare in grande. Zero se non c'è niente da mostrare. */
    liberato,
    titolo: liberato ? `Hai liberato ${peso(liberato)}.` : conta(fatti.length, 'Un elemento eliminato per sempre', 'eliminati per sempre') || 'Nessun elemento eliminato',
    testo: liberato ? (ora ? `Ora hai ${peso(ora.liberi)} liberi su ${peso(ora.capienza)}.` : '')
      : somma(fatti) < POCO ? ''
      : liberati === null ? 'Orbita non ha potuto misurare quanto spazio è tornato.'
      : 'Lo spazio non è ancora tornato: possono usarlo copie o istantanee del disco.',
    resto: conta(restano.length, 'Un elemento non è stato eliminato', 'non sono stati eliminati'),
  };
}

export const chiedoElimina = (voci: { peso: number }[]) => ({
  titolo: `Eliminare per sempre ${voci.length === 1 ? 'un elemento' : elementi(voci.length)}?`,
  testo: `Sono ${peso(somma(voci))}. Dopo non si ${voci.length === 1 ? 'può' : 'possono'} più recuperare. Il resto del Cestino non si tocca.`,
});

const MOTIVI: Record<Exclude<Salto['perche'], 'app-aperta'>, string> = {
  'app-rimasta': 'Resta perché resta l’app.',
  cambiato: 'È cambiato nel frattempo, o è stato usato da poco.',
  sparito: 'Non c’è più.',
  sincronizzato: 'È sincronizzato: sparirebbe anche dagli altri computer.',
  vietato: 'È tra le cose che Orbita non tocca.',
  'contiene-protetti': 'Dentro c’è qualcosa che Orbita non tocca, come chiavi, backup o librerie di foto. Aprila ed elimina il resto.',
  'altro-disco': 'Dentro c’è un altro disco collegato, e andrebbe via anche quello: scollegalo e riprova.',
  'in-uso': 'Il sistema non dice se qualcuno lo sta usando.',
  'senza-permesso': 'Orbita non ha il permesso di toccarlo, o di guardarlo tutto.',
  occupato: 'Un programma lo sta usando: chiudilo e riprova.',
  'non-ci-sta': 'Il Cestino è pieno o spento: il sistema eliminerebbe per sempre qualcosa. Controllalo e riprova.',
  'non-riuscito': 'Il sistema non è riuscito a spostarlo.',
  'senza-registro': 'Orbita non riesce a scrivere il suo registro, e senza non sposta niente.',
  'senza-cestino': 'Orbita non può guardare nel Cestino.',
  'copia-cambiata': 'La copia che doveva restare è cambiata o non c’è più: questa non si sposta.',
  'ultima-copia': 'Hai scelto tutte le copie di questo file: questa resta.',
  interrotto: 'Orbita si è fermata prima di arrivarci.',
  'non-so': 'Non è chiaro com’è finita: controlla se è al suo posto o nel Cestino.',
};
export const perche = (s: Salto) => (s.perche === 'app-aperta' ? `${nomeVisibile(s.app)} è aperta: chiudila e riprova.` : MOTIVI[s.perche]);

const PERCHE_NO: Partial<typeof MOTIVI> = {
  vietato: 'È del sistema o di un’app: da qui non si elimina.',
  'contiene-protetti': 'Questa cartella deve restare. Puoi eliminare quello che contiene.',
  sincronizzato: 'È in una cartella sincronizzata: sparirebbe anche dagli altri computer.',
  cambiato: 'È cambiato dopo l’analisi. Analizza di nuovo per eliminarlo.',
};
/** Perché la voce che si sta guardando non ha il tasto «Elimina». */
export const percheNo = (s: Salto) => (s.perche !== 'app-aperta' && PERCHE_NO[s.perche]) || perche(s);

const RESTA: Record<Resta, string> = {
  'posto-occupato': 'Al suo posto adesso c’è un’altra cosa con lo stesso nome.',
  'senza-cartella': 'La cartella dove stava non c’è più.',
  svuotato: 'Nel Cestino non c’è più: l’ha tolto qualcun altro.',
  occupato: 'Un programma lo sta usando: chiudilo e riprova.',
  'senza-permesso': 'Il sistema non dà a Orbita il permesso. Puoi provare tu, dal Cestino.',
  'altro-disco': 'Dentro c’è un altro disco collegato, e si svuoterebbe anche quello: scollegalo e riprova.',
  'non-riuscito': 'Il sistema non ci è riuscito.',
  'senza-registro': 'Orbita non riesce a scrivere il suo registro, e senza si ferma.',
  interrotto: 'Orbita si è fermata prima di arrivarci.',
};
export const percheResta = (r: Resta) => RESTA[r];

const STATI: Record<VoceRegistro['stato'], [uno: string, piu: string]> = {
  'nel-cestino': ['Nel Cestino', 'nel Cestino'],
  rimesso: ['Rimesso a posto', 'rimessi a posto'],
  eliminato: ['Eliminato per sempre', 'eliminati per sempre'],
  elimino: ['Eliminato solo in parte', 'eliminati solo in parte'],
  svuotato: ['Non più nel Cestino', 'non più nel Cestino'],
  saltato: ['Rimasto dov’era', 'rimasti dov’erano'],
  'non-so': ['Da controllare', 'da controllare'],
};
/** Come sta una voce del registro, e perché se è rimasta dov'era. */
export const statoVoce = (v: VoceRegistro) => (v.salto ? `${STATI[v.stato][0]}. ${perche(v.salto)}` : `${STATI[v.stato][0]}.`);

/** Quanti sono in ogni stato. Se è uno solo il numero non serve. */
export function comeSta({ voci }: Operazione): string {
  if (voci.length === 1) return STATI[voci[0]!.stato][0];
  return (Object.keys(STATI) as VoceRegistro['stato'][])
    .map(s => [voci.filter(v => v.stato === s).length, ...STATI[s]] as const)
    .filter(([n]) => n)
    .map(([n, uno, piu]) => `${intero(n)} ${n === 1 ? minuscola(uno) : piu}`)
    .join(', ');
}

/** Il nome di qualcosa che si è mosso davvero, e quanti altri con lui. */
export function titoloOperazione({ voci }: Operazione): string {
  const una = voci.find(v => v.stato !== 'saltato') ?? voci[0];
  if (!una) return 'Niente';
  if (una.app) return `Disinstallazione di ${nomeVisibile(una.app)}`;
  const altri = voci.length - 1;
  return `${nomeVisibile(una.nome)}${altri === 0 ? '' : altri === 1 ? ' e un altro elemento' : ` e altri ${elementi(altri)}`}`;
}

/** Da mostrare sopra l'elenco se può non essere giusto. */
export function avvisoElenco(a: Analisi, incompleta: boolean, ora = new Date()): string | null {
  if (incompleta) return 'Questa analisi l’ha fatta una Orbita precedente, che non segnava tutte le date: qui può mancare qualcosa.';
  const giorni = (ora.getTime() / 1000 - a.quando) / 86_400;
  return giorni > 7 ? `L’analisi è del ${data(a.quando, ora)}: da allora qualcosa può essere cambiato.` : null;
}
