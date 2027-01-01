/** I doppioni: quali copie si possono scegliere, e le tre regole. Qui non c'è niente di grafico: si prova da solo. */
import { nomeVisibile } from '../disco/testi';
import type { CopiaDoppione, ElencoDoppioni } from '../motore';

export type Copia = CopiaDoppione & { /** Lo stesso per tutto il gruppo. */ peso: number };
export type Gruppo = { peso: number; copie: Copia[] };
export type Elenco = Omit<ElencoDoppioni, 'gruppi'> & { gruppi: Gruppo[] };

export const unite = (l: ElencoDoppioni): Elenco => ({
  ...l,
  nonViste: l.nonViste.map(nomeVisibile),
  gruppi: l.gruppi.map(g => ({ peso: g.peso, copie: g.copie.map(c => ({ ...c, peso: g.peso, nome: nomeVisibile(c.nome), via: nomeVisibile(c.via), cartella: nomeVisibile(c.cartella) })) })),
});

/** La cartella senza il pezzo uguale per tutti: quello fino al nome di chi usa il computer. */
export const breve = (cartella: string) => cartella.replace(/^(?:\/Users\/[^/]+\/|[A-Za-z]:\\Users\\[^\\]+\\)/, '');

/** Le cartelle dove c'è almeno una copia, dalla più piena. */
export function cartelle(gruppi: Gruppo[]): string[] {
  const quante = new Map<string, number>();
  for (const c of gruppi.flatMap(g => g.copie)) quante.set(c.cartella, (quante.get(c.cartella) ?? 0) + 1);
  return [...quante].sort(([a, n], [b, m]) => m - n || a.localeCompare(b, 'it')).map(([c]) => c);
}

export type Ferma = 'sincronizzata' | 'ultima';
/** Le caselle che adesso non si possono spuntare: le copie sincronizzate, e quella che di un gruppo resta da sola. */
export function ferme(gruppi: Gruppo[], scelti: ReadonlySet<number>): Map<number, Ferma> {
  const ferme = new Map<number, Ferma>();
  for (const g of gruppi) {
    const restano = g.copie.filter(c => !scelti.has(c.id));
    for (const c of g.copie) {
      if (c.sincronizzata) ferme.set(c.id, 'sincronizzata');
      else if (restano.length === 1 && restano[0] === c) ferme.set(c.id, 'ultima');
    }
  }
  return ferme;
}

export type Regola = { tieni: 'vecchia' } | { tieni: 'download' } | { tieni: 'cartella'; cartella: string };

/** Nella cartella scelta, o in una di quelle che contiene. */
const dentro = (c: Copia, cartella: string) => c.cartella === cartella || c.cartella.startsWith(`${cartella}/`) || c.cartella.startsWith(`${cartella}\\`);

/**
 * Le copie in più secondo la regola. Dove la regola non trova una copia da tenere non si sceglie niente:
 * `intatti` conta quei gruppi. Le copie dalla parte da tenere restano tutte.
 */
export function applica(gruppi: Gruppo[], regola: Regola): { scelte: number[]; intatti: number } {
  const scelte: number[] = [];
  let intatti = 0;
  for (const g of gruppi) {
    const tenute = regola.tieni === 'vecchia' ? g.copie.slice(0, 1) : g.copie.filter(c => (regola.tieni === 'download' ? !c.inDownload : dentro(c, regola.cartella)));
    const inPiu = tenute.length ? g.copie.filter(c => !tenute.includes(c) && !c.sincronizzata) : [];
    if (!inPiu.length) intatti++;
    scelte.push(...inPiu.map(c => c.id));
  }
  return { scelte, intatti };
}

/** Le copie che condividono lo spazio ne occupano uno solo. */
const posti = (copie: Copia[]) => copie.filter(c => !c.condivide).length + (copie.some(c => c.condivide) ? 1 : 0);

/** Quanto si libera al massimo tenendo una copia. Quelle sincronizzate restano comunque. */
export const liberabile = (g: Gruppo) => g.peso * Math.max(0, posti(g.copie) - Math.max(1, posti(g.copie.filter(c => c.sincronizzata))));
