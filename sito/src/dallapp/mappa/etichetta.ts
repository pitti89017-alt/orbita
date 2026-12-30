// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { peso } from '../misure';
import { calmo } from './disegno';
import type { Nodo } from './nodo';

const SVG = 'http://www.w3.org/2000/svg';
type Punto = { x: number; y: number };
type Verso = -1 | 1;
/** In alto si lascia il posto all'intestazione, in basso alla frase. */
const [SOPRA, SOTTO] = [44, 58];

/** In quale angolo mettere l'etichetta: [sinistra o destra, alto o basso]. Cambia solo quando il blocco ha passato davvero la metà. */
export function angolo({ x, y }: Punto, largo: number, alto: number, prima: [Verso, Verso] | null): [Verso, Verso] {
  const lato = (dove: number, mezzo: number, qui: Verso | undefined): Verso => (qui && Math.abs(dove - mezzo) <= 26 ? qui : dove < mezzo ? -1 : 1);
  return [lato(x, largo / 2, prima?.[0]), lato(y, alto * 0.47, prima?.[1])];
}

/** La linea dal blocco all'etichetta. Se il blocco è di fianco piega una volta sola; se è sopra o sotto scende dritta sul bordo. */
export function tracciato(b: Punto, { x, y, w, h }: Punto & { w: number; h: number }, sinistra: boolean): string {
  const lato = sinistra ? x + w : x;
  if (sinistra ? b.x > lato + 24 : b.x < lato - 24) return `M${b.x} ${b.y}L${sinistra ? lato + 16 : lato - 16} ${y + h / 2}L${lato} ${y + h / 2}`;
  const [qui, bordo, giu] = [Math.max(x + 14, Math.min(b.x, x + w - 14)), b.y > y ? y + h : y, b.y > y ? 1 : -1];
  return `M${b.x} ${b.y}L${qui} ${bordo + giu * Math.min(14, Math.abs(b.y - bordo) / 2)}L${qui} ${bordo}`;
}

/**
 * Il nome del blocco indicato, in un angolo fermo e collegato al blocco da una linea. Segue il blocco con un po' di ritardo
 * e si ferma appena è arrivata: da ferma non consuma niente. Chi ascolta la pagina ha le stesse voci nell'elenco.
 */
export class Etichetta {
  /** Un bordo del colore del foglio, perché la linea si veda sia sulla pietra sia sullo sfondo. */
  private readonly alone = document.createElementNS(SVG, 'path');
  private readonly linea = document.createElementNS(SVG, 'path');
  private readonly punto = document.createElementNS(SVG, 'circle');
  private readonly targa = document.createElement('div');
  private readonly dove: HTMLElement;
  private nodo: Nodo | null = null;
  private meta: { b: Punto; e: Punto } | null = null;
  private ora: { b: Punto; e: Punto } | null = null;
  private lato: [Verso, Verso] | null = null;
  /** Quanta linea si vede. */
  private cresce = 0;
  private giro = 0;
  /** Quando è stato l'ultimo fotogramma. */
  private prima: number | null = null;
  private misura = { w: 0, h: 0 };

  constructor(dove: HTMLElement) {
    this.dove = dove;
    this.targa.className = 'targa';
    this.alone.setAttribute('class', 'alone');
    this.punto.setAttribute('r', '3');
    const svg = document.createElementNS(SVG, 'svg');
    svg.append(this.alone, this.linea, this.punto);
    dove.replaceChildren(svg, this.targa);
  }

  chiudi() {
    cancelAnimationFrame(this.giro);
    this.dove.replaceChildren();
    this.dove.toggleAttribute('data-vista', false);
  }

  /** `x` e `y`: dove sta il blocco. Senza voce l'etichetta sparisce. */
  segna(n: Nodo | null, x = 0, y = 0) {
    if (!n) {
      this.nodo = this.lato = null;
      this.dove.toggleAttribute('data-vista', false);
      return;
    }
    const nuova = this.lato === null;
    if (n !== this.nodo) this.scrivi(n);
    const [largo, alto, { w, h }] = [this.dove.clientWidth, this.dove.clientHeight, this.misura];
    this.lato = angolo({ x, y }, largo, alto, this.lato);
    this.meta = { b: { x, y }, e: { x: this.lato[0] < 0 ? 20 : largo - w - 8, y: this.lato[1] < 0 ? SOPRA : alto - h - SOTTO } };
    if (nuova || calmo()) {
      this.ora = structuredClone(this.meta);
      this.cresce = calmo() ? 1 : 0;
      this.dove.toggleAttribute('data-vista', true);
    }
    this.disegna();
    if (this.giro) return;
    this.prima = null;
    this.giro = requestAnimationFrame(this.passo);
  }

  private scrivi(n: Nodo) {
    this.nodo = n;
    const scritta = (che: string, testo: string, classe = '') => Object.assign(document.createElement(che), { textContent: testo, className: classe });
    this.targa.replaceChildren(scritta('bdi', n.nome), scritta('b', peso(n.peso)));
    if (n.accende) this.targa.append(scritta('span', n.accende === 'g' ? 'Si ricrea da solo' : 'Da controllare', n.accende));
    this.dove.style.setProperty('--segno', n.accende === 'g' ? 'var(--luce)' : n.accende === 'y' ? 'var(--liv-y)' : '');
    this.misura = { w: this.targa.offsetWidth, h: this.targa.offsetHeight };
  }

  private passo = (t: number) => {
    this.giro = 0;
    // Le quote valgono per un sessantesimo di secondo: così la velocità è la stessa su ogni schermo.
    const quanti = this.prima === null ? 1 : Math.min(8, Math.max(0, t - this.prima) / (1000 / 60));
    this.prima = t;
    const quota = (q: number) => 1 - (1 - q) ** quanti;
    const { ora, meta } = this;
    if (!ora || !meta || !this.nodo) return;
    let lontano = 1 - this.cresce;
    this.cresce = lontano < 0.01 ? 1 : this.cresce + lontano * quota(0.26);
    for (const p of ['b', 'e'] as const)
      for (const q of ['x', 'y'] as const) {
        const d = meta[p][q] - ora[p][q];
        // Il punto resta sul blocco quasi subito, la targa arriva con calma.
        ora[p][q] = Math.abs(d) < 0.3 ? meta[p][q] : ora[p][q] + d * quota(p === 'b' ? 0.42 : 0.24);
        lontano = Math.max(lontano, Math.abs(meta[p][q] - ora[p][q]));
      }
    this.disegna();
    if (lontano > 0.01) this.giro = requestAnimationFrame(this.passo);
  };

  private disegna() {
    if (!this.ora || !this.lato) return;
    const { b, e } = this.ora;
    this.targa.style.transform = `translate(${e.x}px, ${e.y}px)`;
    this.punto.setAttribute('cx', `${b.x}`);
    this.punto.setAttribute('cy', `${b.y}`);
    const d = tracciato(b, { ...e, ...this.misura }, this.lato[0] < 0);
    this.linea.setAttribute('d', d);
    this.alone.setAttribute('d', d);
    const lunga = this.linea.getTotalLength();
    for (const l of [this.linea, this.alone]) l.style.strokeDasharray = `${lunga * this.cresce} ${lunga}`;
  }
}
