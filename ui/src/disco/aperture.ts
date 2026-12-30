import type { Ramo } from '../motore';

/** Cosa fare quando il ramo arriva: dove mettere il fuoco della tastiera (una voce o la prima) e quale voce scegliere. */
export type Poi = { fuoco?: number | 'prima'; scegli?: number; /** È la cartella che si stava già guardando, letta di nuovo: la scelta e il fuoco restano. */ segue?: boolean; /** La voce appena eliminata, che da qui si vede andare via. */ via?: number };

/**
 * Chiede al motore una cartella alla volta. Un ramo serve sia alla mappa sia all'elenco: due clic sulla stessa cartella
 * sono una richiesta sola, e la risposta a una richiesta superata non vale più. I numeri valgono per un'analisi sola.
 */
export function aperture<R extends Ramo>(chiedi: (analisi: number, id: number) => Promise<R>, arriva: (r: R, poi: Poi) => void, guasto: (e: string) => void) {
  let attesa: string | null = null;
  let ultima = 0;
  return (analisi: number, id: number, poi: Poi = {}) => {
    const questa = `${analisi} ${id}`;
    if (questa === attesa) return;
    attesa = questa;
    const mia = ++ultima;
    const mentre = (fai: () => void) => {
      if (mia !== ultima) return;
      attesa = null;
      fai();
    };
    chiedi(analisi, id).then(r => mentre(() => arriva(r, poi)), e => mentre(() => guasto(String(e))));
  };
}

/** Dove riaprire la mappa dopo una nuova analisi, che cambia tutti i numeri: si segue la strada per nome, fin dove c'è ancora. */
export async function ritrova(radice: number, strada: Ramo['strada'], chiedi: (id: number) => Promise<Ramo>): Promise<number> {
  let qui = radice;
  try {
    for (const { chiave, nome } of strada.slice(1)) {
      const figlio = (await chiedi(qui)).nodo.figli.find(f => f.haFigli && f.chiave === chiave && f.nome === nome);
      if (figlio?.id == null) break;
      qui = figlio.id;
    }
  } catch {
    return radice;
  }
  return qui;
}

/**
 * Riconosce i clic in più di un doppio clic. Il primo ha già aperto la cartella: il secondo cadrebbe su quello che
 * nel frattempo è comparso sotto il puntatore, e si finirebbe due livelli più giù.
 */
export function clicRipetuto(ora = () => performance.now()) {
  let ultimo = { x: 0, y: 0, quando: -Infinity };
  return ({ clientX: x, clientY: y, detail }: Pick<MouseEvent, 'clientX' | 'clientY' | 'detail'>): boolean => {
    if (detail === 0) return false;
    const adesso = ora();
    const ripetuto = adesso - ultimo.quando < 500 && Math.hypot(x - ultimo.x, y - ultimo.y) < 6;
    ultimo = { x, y, quando: adesso };
    return ripetuto;
  };
}
