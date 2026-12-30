/** Le parole di quello che si toglie con gli strumenti dei sistemi. */
import { nomeSistema } from '../disco/testi';
import { peso } from '../misure';
import type { Andata, RigaStrumento, Toglie, VoceStrumento } from '../motore';
import type { Muto } from './righe';

/** Come si chiama, con il suo articolo. `o`: come finiscono le parole che lo riguardano. */
const QUALE = {
  simulatore: { questo: 'questo simulatore', il: 'il simulatore', o: 'o' },
  sistema: { questo: 'questo sistema simulato', il: 'il sistema simulato', o: 'o' },
  immagine: { questo: 'questa immagine', il: 'l’immagine', o: 'a' },
  cache: { questo: 'questa cache', il: 'la cache', o: 'a' },
} as const satisfies Record<Toglie, object>;
const grande = (s: string) => s[0]!.toUpperCase() + s.slice(1);

/** Il consiglio, con parole che vanno bene per un simulatore e per un'immagine. */
export const DETTO = { togli: 'Da togliere', guarda: 'Guardaci prima', tieni: 'Da tenere' } as const satisfies Record<RigaStrumento['consiglio'], string>;

/** Sotto il megabyte non c'è niente da spiegare. */
const POCO = 1e6;

export const quantoPesa = (r: Pick<RigaStrumento, 'peso' | 'stima'>) => (r.peso === null ? 'Non si sa quanto pesa' : `${r.stima === 'almeno' ? 'almeno ' : r.stima === 'fino-a' ? 'fino a ' : ''}${peso(r.peso)}`);

/** Perché adesso non si può togliere, se di solito si può. */
export const notaCorta = (r: RigaStrumento) => (r.nota === 'acceso' ? 'Acceso adesso' : r.nota === 'piu-nomi' ? 'Ha più nomi: si toglie da Docker' : '');
export const nota = (r: RigaStrumento) =>
  r.nota === 'acceso' ? (r.regola === 'sistema-simulato' ? 'Un suo simulatore è acceso: spegnilo e riprova.' : 'È acceso: spegnilo e riprova.')
  : r.nota === 'piu-nomi' ? 'Ha più nomi, e Docker la toglie solo se forzato. Orbita non lo fa: toglila da Docker.'
  : '';

/** Cosa si vede di quello che macOS non lascia guardare. */
export const chiusi = (r: RigaStrumento) => (r.regola === 'backup-telefoni' && r.quante === 0 ? 'macOS protegge la cartella dei backup: senza il permesso Orbita non sa se ce ne sono, né quanto pesano.' : '');

/** Che data è quella della riga. */
export const cheData = (r: RigaStrumento) => (r.regola.startsWith('simulatore') ? 'Acceso l’ultima volta' : 'Creata');

export function domanda(r: RigaStrumento) {
  const { questo, il } = QUALE[r.toglie!];
  return {
    titolo: `Togliere ${questo}?`,
    prova: `Orbita toglierebbe ${questo}`,
    testo: `${r.peso === null ? `${r.chi} non dice quanto pesa. ` : ''}${r.seTolgo} Non passa dal Cestino, e non si può annullare.`,
    tasto: `Togli ${il}`,
    faccio: `Tolgo ${il}`,
    intanto: `Ci pensa ${r.chi}, e può metterci un po’. Una volta cominciato non si interrompe.`,
    lento: `Ci mette più del solito. Puoi chiudere: ${r.chi} va avanti da solo, e com’è finita lo trovi nel Registro.`,
  };
}

/** Perché è rimasta dov'era. */
export function percheResta({ toglie, chi, perche, parole }: Pick<VoceStrumento, 'toglie' | 'chi' | 'perche' | 'parole'>): string {
  const { o } = QUALE[toglie];
  switch (perche) {
    case 'in-uso':
      return { simulatore: 'È acceso: spegnilo e riprova.', sistema: 'Un suo simulatore è acceso: spegnilo e riprova.', immagine: 'La usa un contenitore: togli prima quello, da Docker.', cache: 'Docker la sta usando: aspetta che finisca e riprova.' }[toglie];
    case 'sparita':
      return `L’ha già tolt${o} qualcun altro.`;
    case 'cambiata':
      return `È cambiat${o} da quando hai aperto l’elenco, e Orbita non l’ha toccat${o}. Riguardal${o}, e se vuoi riprova.`;
    case 'spento':
      return `${chi} si è chiuso: aprilo e riprova.`;
    case 'non-risponde':
      return `${chi} non dice com’è adesso: nel dubbio Orbita non ha fatto niente. Riprova tra poco.`;
    case 'resta':
      return `${chi} ha detto di sì, ma c’è ancora. Prova a toglierl${o} da ${chi}.`;
    case 'lento':
      return `${chi} non ha ancora finito.`;
    case 'interrotta':
      return 'Orbita si è fermata prima di sapere com’è finita, e c’è ancora.';
    default:
      return parole ? `${chi} ha risposto: ${parole}` : `${chi} non ci è riuscito.`;
  }
}

type Ora = { sistema: string; liberi: number; capienza: number } | null;

/** Perché lo spazio non è tornato, o non tutto. */
function perchePoco(r: RigaStrumento, ora: Ora) {
  const cache = r.stima === 'fino-a';
  // Lì Docker tiene tutto in un disco suo, e lo rimpicciolisce con calma.
  if (r.chi === 'Docker' && ora && ora.sistema !== 'linux') return `${ora.sistema === 'macos' ? 'sul Mac' : `su ${nomeSistema(ora.sistema)}`} Docker lo restituisce dopo qualche minuto${cache ? ', e una parte può tenerla la cache delle compilazioni' : ''}.`;
  return `può volerci qualche minuto, o ${cache ? 'può tenerlo la cache delle compilazioni' : 'possono usarlo istantanee del disco'}.`;
}

/** Vero se è tornato molto meno di quanto pesava: dire «Hai liberato» sarebbe una presa in giro. Se il peso era un massimo, che torni meno è normale. */
const briciola = (r: RigaStrumento, liberati: number) => r.peso !== null && liberati < r.peso / (r.stima === 'fino-a' ? 10 : 2);

/** Com'è andata. `ora`: quanto spazio c'è adesso, se si sa. `liberato`: i byte da mostrare in grande. */
export function andata(r: RigaStrumento, a: Andata, ora: Ora) {
  const { il, o } = QUALE[r.toglie!];
  if (a.esito === 'non-so') return { titolo: 'Non è chiaro com’è finita', liberato: 0, testo: `${r.chi} non ha ancora finito, o non risponde. Tra qualche minuto guarda nel Registro.` };
  if (a.esito === 'rimasta') {
    const titolo = a.perche === 'sparita' ? `${grande(il)} non c’era già più` : `${grande(il)} non è stat${o} tolt${o}`;
    return { titolo, liberato: 0, testo: percheResta({ toglie: r.toglie!, chi: r.chi, perche: a.perche, parole: a.parole }) };
  }
  const tornati = (a.liberati ?? 0) >= POCO;
  if (tornati && !briciola(r, a.liberati!)) return { titolo: `Hai liberato ${peso(a.liberati!)}.`, liberato: a.liberati!, testo: ora ? `Ora hai ${peso(ora.liberi)} liberi su ${peso(ora.capienza)}.` : '' };
  return {
    titolo: `${grande(il)} è stat${o} tolt${o}`,
    liberato: 0,
    testo: r.peso !== null && r.peso < POCO ? ''
      : a.liberati === null ? 'Orbita non ha potuto misurare quanto spazio è tornato.'
      : `Lo spazio non è ancora tornato${tornati ? ` tutto, per adesso ${peso(a.liberati)}` : ''}: ${perchePoco(r, ora)}`,
  };
}

export const muto = (m: Muto) =>
  m.stato === 'spento' ? `${m.chi} è chiuso. Aprilo e riprova, se vuoi vedere cosa occupa.` : `${m.chi} non risponde${m.parole ? `: ${m.parole}` : '.'}`;

export const guardo = (sistema: string) => (sistema === 'macos' ? 'Guardo cosa hanno Docker e Xcode…' : 'Guardo cosa ha Docker…');

/** Come sta nel registro, in una riga. `chiarisce`: si sta chiedendo com'è finito quello che era rimasto a metà. */
export function comeSta(v: VoceStrumento, chiarisce: boolean) {
  const { o } = QUALE[v.toglie];
  return v.stato === 'tolta' ? `Tolt${o} per sempre` : v.stato === 'rimasta' ? `Rimast${o} dov’era` : chiarisce ? 'Guardo com’è finita…' : 'Da controllare';
}
/** Il resto, quando si apre. */
export const raccontoDi = (v: VoceStrumento, chiarisce: boolean) =>
  v.stato === 'rimasta' ? percheResta(v)
  : v.stato === 'non-so' ? (chiarisce ? `Chiedo a ${v.chi} com’è finita.` : `${v.chi} non ha ancora detto com’è finita.`)
  : `L’ha tolt${QUALE[v.toglie].o} ${v.chi}: non è passat${QUALE[v.toglie].o} dal Cestino, quindi non si può rimettere a posto.${(v.liberati ?? 0) >= POCO ? ` Subito dopo il disco aveva ${peso(v.liberati!)} liberi in più.` : ''}`;
