// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { type Pezzo, raggio } from './anelli';
import { type Nodo, resto, sotto } from './nodo';
import type { Forma } from './settore';

/** Un blocco com'è adesso, anche a metà di un movimento. */
export type Stato = { chiave: string; nodo: Nodo; livello: number; forma: Forma };
type Veduta = { radice: Nodo; strati: number };

/** Come si passa da una cartella a un'altra: da dove parte e dove arriva ogni blocco. */
export type Passaggio = {
  /** I blocchi della cartella nuova, nell'ordine dei suoi pezzi. `resta`: c'era già, e da lì parte. */
  entrano: { chiave: string; da: Forma; a: Forma; resta: boolean }[];
  /** Quelli che non servono più. `stacca`: è la voce tolta, che non si stringe ma se ne va intera. */
  escono: { chiave: string; a: Forma; stacca: boolean }[];
};

export const altezza = (livello: number) => [0.13, 0.13, 0.092, 0.064, 0.046, 0.034][livello] ?? 0.03;
/** Il raggio interno di un livello, anche di quelli che non ci stanno: finiscono nel foro o sul bordo, senza spessore. */
const cerchio = (livello: number, strati: number) => (livello < 1 ? raggio(1, strati) : Math.min(1, raggio(livello, strati)));
/** Lo spazio non spiegato è una lastra sottile: si riconosce anche senza vedere i colori. */
export const formaDi = ({ nodo, da, quota, livello }: Pezzo, strati: number): Forma =>
  [da, da + quota, cerchio(livello, strati), cerchio(livello + 1, strati), altezza(livello) * (nodo.ignoto ? 0.4 : 1)];

/** Il nome di ogni blocco, lo stesso in tutte le vedute. Una cartella può averne due: il suo, e quello con il resto del suo contenuto. */
export function chiavi(pezzi: Pezzo[]): string[] {
  const visti = new Set<string>();
  return pezzi.map(({ nodo }) => {
    let chiave = nodo.chiave;
    if (visti.has(chiave)) chiave = resto(chiave);
    // Nel gruppo «Altro» due cartelle di posti diversi possono avere lo stesso nome.
    while (visti.has(chiave)) chiave += '\x02';
    visti.add(chiave);
    return chiave;
  });
}

const stringe = ([a, b, ...altro]: Forma): Forma => [(a + b) / 2, (a + b) / 2, ...altro];

/**
 * La strada da una veduta a un'altra che la contiene, o che ne è una parte. `null` se non hanno niente in comune.
 * Aprendo una cartella il suo blocco si allarga fino a fare tutto il giro, e trascina con sé gli altri; tornando su, il contrario.
 * `via` è la voce tolta.
 */
export function passaggio(ora: Stato[], prima: Veduta, dopo: Veduta & { pezzi: Pezzo[] }, via: string | null): Passaggio | null {
  const nomi = chiavi(dopo.pezzi);
  const cera = new Map(ora.map(s => [s.chiave, s]));
  let verso: 'dentro' | 'fuori' | 'pari' = 'pari';
  /** Il blocco che si apre o si richiude: a quale livello sta, dove comincia e quanto è largo. */
  let [livello, inizio, largo] = [0, 0, 1];
  if (dopo.radice.chiave !== prima.radice.chiave) {
    const aperto = cera.get(dopo.radice.chiave);
    const chiuso = dopo.pezzi[nomi.indexOf(prima.radice.chiave)];
    if (aperto) [verso, livello, inizio, largo] = ['dentro', aperto.livello, aperto.forma[0], aperto.forma[1] - aperto.forma[0]];
    else if (chiuso) [verso, livello, inizio, largo] = ['fuori', chiuso.livello, chiuso.da, chiuso.quota];
    else return null;
    if (largo <= 0) return null;
  }
  const lim = (x: number) => Math.min(1, Math.max(0, x));
  const sposta = (f: Forma, l: number, apre: boolean, strati: number): Forma => {
    const [giro, qui] = apre ? [(x: number) => lim((x - inizio) / largo), l - livello] as const : [(x: number) => inizio + x * largo, l + livello] as const;
    return [giro(f[0]), giro(f[1]), cerchio(qui, strati), cerchio(qui + 1, strati), qui < 1 ? 0.004 : altezza(qui)];
  };

  const entrano = dopo.pezzi.map((p, i): Passaggio['entrano'][number] => {
    const [chiave, a] = [nomi[i]!, formaDi(p, dopo.strati)];
    const qui = cera.get(chiave);
    cera.delete(chiave);
    return { chiave, a, resta: !!qui, da: qui?.forma ?? (verso === 'pari' ? stringe(a) : sposta(a, p.livello, verso === 'fuori', prima.strati)) };
  });
  const escono = [...cera.values()].map(({ chiave, livello: l, forma }): Passaggio['escono'][number] => {
    const stacca = via !== null && (sotto(chiave, via) || sotto(chiave, resto(via)));
    return { chiave, stacca, a: stacca ? forma : verso === 'pari' ? stringe(forma) : sposta(forma, l, verso === 'dentro', dopo.strati) };
  });
  return { entrano, escono };
}
