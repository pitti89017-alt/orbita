// Copiato da ui/src con «npm run mappa»: non modificare qui.
import type { Nodo } from './nodo';

export type Tocchi = {
  punta?: (n: Nodo | null, e?: PointerEvent) => void;
  scegli?: (n: Nodo) => void;
  /** La scheda grafica ha smesso di rispondere: chi chiama passa ai rettangoli. */
  perso?: () => void;
  /** Dove sta il foro del disco, in pixel: lì va il peso totale. */
  foro?: (x: number, y: number, raggio: number) => void;
  /** La voce indicata e dove sta il suo blocco, in pixel. */
  segna?: (n: Nodo | null, x?: number, y?: number) => void;
  /** Una voce tolta si sta staccando dal disco, o ha finito. */
  stacca?: (sta: boolean) => void;
  /** Scrive i nomi sui blocchi dove ci stanno. */
  nomi?: boolean;
};

/** Quello che anelli e rettangoli sanno fare allo stesso modo: la pagina non sa quale dei due sta usando. */
export interface Disegno {
  scelto: Nodo | null;
  /** Quale livello è acceso. Dopo averlo cambiato va chiamato `tema`. */
  luce: 'g' | 'y';
  attacca(dove: HTMLElement): void;
  chiudi(): void;
  /** Rilegge i colori dalla pagina. */
  tema(): void;
  /** Mostra il contenuto di `radice`. `intero` è il peso che vale tutto il giro. */
  vai(radice: Nodo, intero?: number): void;
  /** Mostra `prima`, la cartella con la voce ancora dentro, poi la voce se ne va e si vede `dopo`. Chi non sa farlo mostra `dopo` e basta. */
  togli?(prima: Nodo, interoPrima: number, via: string, dopo: Nodo, intero: number): void;
  /** Durante l'analisi: i gruppi letti finora crescono, il resto dello spazio usato è ancora un pezzo unico. */
  leggi(letti: Nodo, usati: number, intero: number): void;
  evidenzia(n: Nodo | null): void;
}

export const calmo = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Un blocco è questa voce, o la tiene insieme alle altre piccole. */
export const tocca = (blocco: Nodo, voce: Nodo | null) => voce !== null && (blocco === voce || (blocco.id === null && blocco.figli.includes(voce)));
