// Copiato da ui/src con «npm run mappa»: non modificare qui.
import type { VoceVista } from '../motore';

/** Una cartella o un file come lo vede la mappa. */
export type Nodo = {
  /** Il numero con cui lo conosce il motore. Manca se non si può aprire né indicare. */
  id: number | null;
  /** I nomi dal disco fin qui: resta la stessa anche dopo una nuova analisi, che cambia tutti i numeri. */
  chiave: string;
  nome: string;
  /** Byte occupati sul disco. */
  peso: number;
  /** Spazio che Orbita non sa misurare: ha un aspetto suo. */
  ignoto: boolean;
  /** Dentro c'è altro, anche se il motore non l'ha mandato perché è troppo piccolo per vederlo. */
  haFigli: boolean;
  /** Livello che la mappa può accendere: `g` si ricrea da solo, `y` da controllare. */
  accende: 'g' | 'y' | null;
  figli: Nodo[];
  su: Nodo | null;
  profondo: number;
};

/** Una cartella si accende se quello che contiene è tutto dello stesso colore, a parte qualche briciola. */
const accende = ({ livello, verdi, gialli, peso }: VoceVista) =>
  livello === 'verde' ? 'g' : livello === 'giallo' ? 'y' : !peso ? null : verdi >= peso * 0.995 ? 'g' : gialli >= peso * 0.995 ? 'y' : null;

/** Un nome di file non può contenere questo carattere: due strade diverse non danno mai la stessa chiave. */
const POI = '\0';
type Tappa = Pick<VoceVista, 'chiave' | 'nome'> & Partial<Pick<VoceVista, 'genere'>>;
const tappa = ({ chiave, nome, genere }: Tappa) => chiave ?? (nome || genere || '');
export const percorso = (strada: Tappa[]) => strada.map(tappa).join(POI);
/** Questa chiave è di `sopra`, o di qualcosa che ci sta dentro. */
export const sotto = (chiave: string, sopra: string) => chiave === sopra || chiave.startsWith(sopra + POI);

/** Il ramo mandato dal motore, pronto per la mappa. Restano le stesse voci e lo stesso ordine dell'elenco. `chiave` è la strada fino a questa voce. */
export function albero(v: VoceVista, nome: (v: VoceVista) => string, su: Nodo | null = null, chiave = tappa(v)): Nodo {
  const n: Nodo = {
    id: v.id, chiave, nome: nome(v), peso: v.peso, ignoto: v.genere === 'non-spiegato', haFigli: v.haFigli, accende: accende(v), figli: [], su, profondo: su ? su.profondo + 1 : 0,
  };
  n.figli = v.figli.map(f => albero(f, nome, n, chiave + POI + tappa(f)));
  return n;
}

/** La riga dell'elenco che contiene questo blocco. */
export function inElenco(n: Nodo | null): Nodo | null {
  while (n && n.profondo > 1) n = n.su;
  return n?.profondo === 1 ? n : null;
}

/** La chiave del blocco con quello che di una cartella non si vede da solo. */
export const resto = (chiave: string) => `\x01${chiave}`;

/** Nella cartella aperta le voci troppo piccole per vederle stanno in un blocco solo, con un nome suo. */
export const insieme = (su: Nodo, figli: Nodo[], peso: number): Nodo => ({
  id: null, chiave: resto(su.chiave), nome: 'Voci più piccole', peso, ignoto: false, haFigli: false, accende: null, figli, su, profondo: su.profondo + 1,
});
