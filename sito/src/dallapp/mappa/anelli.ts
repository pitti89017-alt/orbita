// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { insieme, type Nodo } from './nodo';
import { GIRO } from './settore';

/** Un blocco della mappa. `da` e `quota` sono parti del giro intero, che comincia a mezzogiorno. */
export type Pezzo = { nodo: Nodo; da: number; quota: number; livello: number; tono: number };

export const STRATI_MASSIMI = 5;
/** Un blocco più stretto di così non si vede: finisce insieme agli altri piccoli. Il raggio del disco vale 1. */
const STRETTO = 0.022;

/** Raggio interno di un livello: gli anelli sono sempre più sottili verso fuori. */
export function raggio(livello: number, strati: number) {
  const [calo, foro] = [0.75, 0.3];
  return foro + ((1 - foro) * (1 - calo ** (livello - 1))) / (1 - calo ** strati);
}

/** Quanti anelli servono per mostrare quello che c'è dentro, contando solo ciò che si può vedere. */
function strati(n: Nodo, intero: number, livello = 0): number {
  if (livello === STRATI_MASSIMI || !n.haFigli || (n.peso / intero) * GIRO < STRETTO) return livello;
  return Math.max(livello + 1, ...n.figli.map(f => strati(f, intero, livello + 1)));
}

/**
 * Divide il giro tra le voci di `radice`, nell'ordine dell'elenco. `intero` è il peso che vale tutto il giro: per il disco
 * è la capienza, così la parte che resta vuota è lo spazio libero.
 */
export function disponi(radice: Nodo, intero = radice.peso): { strati: number; pezzi: Pezzo[] } {
  const pezzi: Pezzo[] = [];
  if (!(radice.peso > 0 && intero > 0)) return { strati: 2.3, pezzi };
  const quanti = Math.max(2.3, strati({ ...radice, haFigli: true }, intero));
  const giu = (n: Nodo, inizio: number, livello: number) => {
    if (livello > STRATI_MASSIMI || !(n.haFigli || n.figli.length)) return;
    const largo = (quota: number) => quota * GIRO * raggio(livello + 1, quanti);
    const piccoli: Nodo[] = [];
    let da = inizio;
    n.figli.forEach((f, i) => {
      const quota = f.peso / intero;
      if (largo(quota) < STRETTO) return void piccoli.push(f);
      pezzi.push({ nodo: f, da, quota, livello, tono: Math.min(4, livello - 1 + (i % 2)) });
      giu(f, da, livello + 1);
      da += quota;
    });
    // I pezzi troppo piccoli, e quelli che il motore non ha mandato, diventano un blocco solo.
    const resto = Math.max(0, inizio + n.peso / intero - da);
    if (largo(resto) < 0.01 && livello > 1) return;
    if (resto > 1e-9) pezzi.push({ nodo: n === radice ? insieme(n, piccoli, resto * intero) : n, da, quota: resto, livello, tono: Math.min(4, livello - 1) });
  };
  giu(radice, 0, 1);
  return { strati: quanti, pezzi };
}
