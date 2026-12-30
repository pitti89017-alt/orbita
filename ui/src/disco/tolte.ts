import type { Ramo, VoceVista } from '../motore';

/** Una cartella aperta, e l'analisi a cui appartengono i suoi numeri. */
export type Aperto = Ramo & { analisi: number };
/** Una voce eliminata dopo un'analisi. `strada`: i numeri delle cartelle che la contenevano, dal disco in giù. */
export type Tolta = { analisi: number; strada: number[]; voce: VoceVista; /** Non è nel Cestino: non occupa più niente. */ svuotata: boolean };

/** Dove sta il Cestino: in quale gruppo, e come si chiama la cartella. */
const CESTINO: Record<string, { gruppo: string; cartella: string }> = { macos: { gruppo: 'personale', cartella: '.Trash' }, windows: { gruppo: 'altro', cartella: '$Recycle.Bin' } };

const somma = (v: VoceVista, t: VoceVista, segno: 1 | -1): VoceVista => {
  const con = (che: 'peso' | 'logica' | 'condivisa' | 'file' | 'cartelle' | 'soloCloud', piu = 0) => Math.max(0, v[che] + segno * (t[che] + piu));
  // Una cartella conta quelle che ha dentro, non se stessa.
  return { ...v, peso: con('peso'), logica: con('logica'), condivisa: con('condivisa'), file: con('file'), cartelle: con('cartelle', Number(t.genere === 'cartella')), soloCloud: con('soloCloud') };
};

function via(v: VoceVista, tolta: Tolta, sistema: string): VoceVista {
  const { strada, voce: t, svuotata } = tolta;
  let nuova = v;
  if (v.genere === 'disco') nuova = svuotata ? somma(v, t, -1) : v;
  else if (strada.includes(v.id!)) nuova = { ...somma(v, t, -1), verdi: Math.max(0, v.verdi - t.verdi), gialli: Math.max(0, v.gialli - t.gialli) };
  const cestino = svuotata ? undefined : CESTINO[sistema];
  const qui = cestino !== undefined && v.chiave === cestino.gruppo;
  if (qui) nuova = somma(nuova, t, 1);
  if (!v.figli.length || (nuova === v && v.genere !== 'disco')) return nuova;
  const figli = v.figli.filter(f => f.id !== t.id).map(f => (qui && f.nome === cestino.cartella ? somma(f, t, 1) : f.id === null ? f : via(f, tolta, sistema)));
  // Con altri pesi cambia anche l'ordine. Quello che non sta nell'elenco resta in fondo.
  const ultimo = (f: VoceVista) => Number(f.genere === 'altri-elementi');
  return { ...nuova, figli: figli.toSorted((a, b) => ultimo(a) - ultimo(b) || b.peso - a.peso) };
}

/**
 * L'ultima analisi senza le voci eliminate da allora, finché il disco non è stato riletto. Una voce nel Cestino ha cambiato
 * posto, ma occupa ancora spazio: il disco pesa come prima.
 */
export function senza(ramo: Aperto, tolte: Tolta[], sistema: string): Aperto {
  const valide = tolte.filter(t => t.analisi === ramo.analisi && !ramo.strada.some(p => p.id === t.voce.id));
  return valide.length ? { ...ramo, nodo: valide.reduce((v, t) => via(v, t, sistema), ramo.nodo) } : ramo;
}
