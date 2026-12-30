// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { calmo, type Disegno, tocca, type Tocchi } from './disegno';
import { peso } from '../misure';
import { insieme, type Nodo } from './nodo';

export type Posto = { x: number; y: number; w: number; h: number };
/** Un rettangolo sullo schermo. `gruppo`: mostra anche cosa contiene. `dentro`: sta dentro un gruppo. */
export type Riquadro = Posto & { nodo: Nodo; tono: number; gruppo: boolean; dentro: boolean };
type Colore = [number, number, number];

/** Sotto quest'area, in pixel, un rettangolo non si vede: finisce insieme agli altri piccoli. */
const PICCOLO = 90;
const DURATA = 420;

/**
 * Divide un'area in rettangoli grandi quanto il peso di ogni voce, il più possibile vicini al quadrato («squarified treemap»,
 * Bruls, Huizing e van Wijk). Riempie tutto, senza buchi e senza sovrapporsi. Il risultato ha lo stesso ordine dei pesi.
 */
export function dispone(pesi: number[], x: number, y: number, w: number, h: number): Posto[] {
  const posti: Posto[] = pesi.map(() => ({ x, y, w: 0, h: 0 }));
  const ordine = pesi.map((p, i) => [p, i] as const).filter(([p]) => p > 0).sort((a, b) => b[0] - a[0]);
  // Quanto pesa tutto da qui in poi, sommato dai più piccoli: togliendo da un totale enorme i pesi piccoli si perderebbero.
  const resti = ordine.map(([p]) => p);
  for (let k = resti.length - 2; k >= 0; k--) resti[k]! += resti[k + 1]!;
  let i = 0;
  while (i < ordine.length && w > 0 && h > 0) {
    const [lato, scala] = [Math.min(w, h), (w * h) / resti[i]!];
    // Quanto è lontano dal quadrato il peggiore di una fila che pesa `s`: si aggiungono voci finché migliora.
    const peggio = (s: number, fine: number) => Math.max((lato * lato * ordine[i]![0]) / (s * s * scala), (s * s * scala) / (lato * lato * ordine[fine]![0]));
    let [fine, somma] = [i, ordine[i]![0]];
    while (fine + 1 < ordine.length && peggio(somma + ordine[fine + 1]![0], fine + 1) <= peggio(somma, fine)) somma += ordine[++fine]![0];
    const ultima = fine === ordine.length - 1;
    // L'ultima fila prende tutto lo spazio rimasto: gli arrotondamenti non lasciano righe vuote.
    const spesso = ultima ? Math.max(w, h) : (somma * scala) / lato;
    let da = 0;
    for (; i <= fine; i++) {
      const [p, quale] = ordine[i]!;
      const lungo = (p / somma) * lato;
      posti[quale] = w >= h ? { x, y: y + da, w: spesso, h: lungo } : { x: x + da, y, w: lungo, h: spesso };
      da += lungo;
    }
    if (ultima) break;
    if (w >= h) [x, w] = [x + spesso, w - spesso];
    else [y, h] = [y + spesso, h - spesso];
  }
  return posti;
}

/** I rettangoli di una cartella: le sue voci e, dove c'è posto, quello che contengono. */
export function riquadri(radice: Nodo, W: number, H: number): Riquadro[] {
  const esito: Riquadro[] = [];
  const metti = (n: Nodo, x: number, y: number, w: number, h: number, dentro: boolean) => {
    if (!(n.peso > 0 && w > 0 && h > 0)) return;
    const scala = (w * h) / n.peso;
    const grandi = n.figli.filter(f => f.peso * scala >= PICCOLO);
    const resto = n.peso - grandi.reduce((s, f) => s + f.peso, 0);
    // Come negli anelli: i pezzi piccoli, e quelli che il motore non ha mandato, diventano uno solo.
    const voci = resto > n.peso * 1e-9 ? [...grandi, dentro ? n : insieme(n, n.figli.filter(f => f.peso * scala < PICCOLO), resto)] : grandi;
    const posti = dispone(voci.map((v, i) => (i < grandi.length ? v.peso : resto)), x, y, w, h);
    voci.forEach((v, i) => {
      const p = posti[i]!;
      const gruppo = !dentro && v.figli.length > 0 && v.id !== null && p.w > 74 && p.h > 58;
      esito.push({ nodo: v, ...p, tono: Math.min(i, 7), gruppo, dentro });
      if (gruppo) metti(v, p.x + 5, p.y + 25, p.w - 10, p.h - 30, true);
    });
  };
  metti(radice, 0, 0, W, H, false);
  return esito;
}

/** I rettangoli su una tela piatta: per chi li preferisce agli anelli e per i computer senza una scheda grafica adatta. */
export class Rettangoli implements Disegno {
  luce: 'g' | 'y' = 'g';
  readonly tela = document.createElement('canvas');
  private readonly x = this.tela.getContext('2d')!;
  private readonly osserva = new ResizeObserver(() => this.misura());
  private readonly ascolta = new AbortController();
  private largo = 0;
  private alto = 0;
  private radice: Nodo | null = null;
  private quadri: Riquadro[] = [];
  private lettura: { letti: Nodo; usati: number } | null = null;
  private lente: { da: Posto; inizio: number } | null = null;
  private sopra: Nodo | null = null;
  private voluto: Nodo | null = null;
  private giro = 0;
  private c = { fondo: [0, 0, 0] as Colore, testo: [255, 255, 255] as Colore, vuoto: [0, 0, 0] as Colore, pietra: [120, 120, 120] as Colore, luce: [0, 200, 120] as Colore };

  constructor({ punta, scegli }: Tocchi = {}) {
    const { signal } = this.ascolta;
    this.tela.addEventListener('pointermove', e => {
      const n = this.sotto(e);
      this.evidenzia(n);
      this.tela.style.cursor = n?.id != null ? 'pointer' : '';
      punta?.(n, e);
    }, { signal });
    this.tela.addEventListener('pointerleave', () => {
      this.evidenzia(null);
      punta?.(null);
    }, { signal });
    this.tela.addEventListener('click', e => {
      const n = this.sotto(e);
      if (n?.id != null) scegli?.(n);
    }, { signal });
  }

  get scelto() {
    return this.voluto;
  }
  set scelto(n: Nodo | null) {
    this.voluto = n;
    this.chiedi();
  }

  attacca(dove: HTMLElement) {
    dove.prepend(this.tela);
    this.osserva.observe(dove);
    this.tema();
    this.misura();
  }

  chiudi() {
    this.ascolta.abort();
    this.osserva.disconnect();
    cancelAnimationFrame(this.giro);
    this.tela.remove();
  }

  tema() {
    const stile = getComputedStyle(document.documentElement);
    const leggi = (nome: string) => [1, 3, 5].map(i => parseInt(stile.getPropertyValue(nome).trim().slice(i, i + 2), 16)) as Colore;
    this.c = { fondo: leggi('--fondo'), testo: leggi('--testo'), vuoto: leggi('--vuoto'), pietra: leggi('--pietra'), luce: leggi(this.luce === 'y' ? '--liv-y' : '--luce') };
    this.chiedi();
  }

  vai(radice: Nodo) {
    // La cartella si allarga da dov'era il suo rettangolo.
    const da = this.quadri.find(q => q.nodo.id !== null && q.nodo.id === radice.id);
    this.radice = radice;
    this.lettura = null;
    this.sopra = null;
    this.quadri = riquadri(radice, this.largo, this.alto);
    this.lente = da && !calmo() ? { da, inizio: performance.now() } : null;
    this.chiedi();
  }

  leggi(letti: Nodo, usati: number) {
    this.lettura = { letti, usati };
    this.quadri = [];
    this.sopra = null;
    this.chiedi();
  }

  evidenzia(n: Nodo | null) {
    if (n === this.sopra) return;
    this.sopra = n;
    this.chiedi();
  }

  private misura() {
    const dove = this.tela.parentElement;
    if (!dove?.clientWidth || !dove.clientHeight) return;
    const fitto = Math.min(devicePixelRatio || 1, 3);
    this.largo = dove.clientWidth;
    this.alto = dove.clientHeight;
    this.tela.width = Math.round(this.largo * fitto);
    this.tela.height = Math.round(this.alto * fitto);
    this.x.setTransform(fitto, 0, 0, fitto, 0, 0);
    // Durante l'analisi quelli di prima non si vedono: non devono rispondere al mouse.
    if (this.radice && !this.lettura) this.quadri = riquadri(this.radice, this.largo, this.alto);
    // Cambiare misura svuota la tela: si ridisegna subito, senza un lampo vuoto.
    this.disegna(performance.now());
  }

  private chiedi() {
    if (this.giro || !this.tela.isConnected) return;
    this.giro = requestAnimationFrame(t => {
      this.giro = 0;
      this.disegna(t);
    });
  }

  private disegna(t: number) {
    if (!this.largo) return;
    const { x, largo, alto } = this;
    x.clearRect(0, 0, largo, alto);
    if (this.lettura) return this.fasce(this.lettura);
    x.save();
    if (this.lente) {
      const q = Math.min(1, Math.max(0, (t - this.lente.inizio) / DURATA));
      const k = q < 0.5 ? 4 * q ** 3 : 1 - (-2 * q + 2) ** 3 / 2;
      const { da } = this.lente;
      const [a, b, w, h] = [da.x * (1 - k), da.y * (1 - k), da.w + (largo - da.w) * k, da.h + (alto - da.h) * k];
      x.beginPath();
      x.rect(a, b, w, h);
      x.clip();
      x.translate(a, b);
      x.scale(w / largo, h / alto);
      if (q === 1) this.lente = null;
      else this.chiedi();
    }
    for (const q of this.quadri) this.tessera(q);
    x.restore();
  }

  /** Durante l'analisi: una fascia per ogni gruppo, larga quanto i byte letti. Il resto è ancora da leggere. */
  private fasce({ letti, usati }: { letti: Nodo; usati: number }) {
    const intero = Math.max(usati, letti.peso) || 1;
    let da = 0;
    letti.figli.forEach((nodo, i) => {
      const w = (nodo.peso / intero) * this.largo;
      this.tessera({ nodo, x: da, y: 0, w, h: this.alto, tono: i % 3, gruppo: false, dentro: false });
      da += w;
    });
    if (this.largo - da > 1) this.piatto({ x: da, y: 0, w: this.largo - da, h: this.alto }, this.c.vuoto);
  }

  private piatto({ x: a, y: b, w, h }: Posto, colore: Colore) {
    const { x } = this;
    x.fillStyle = `rgb(${colore.join(' ')})`;
    x.beginPath();
    x.roundRect(a + 1, b + 1, Math.max(0, w - 2), Math.max(0, h - 2), Math.min(4, w / 4, h / 4));
    x.fill();
  }

  private tessera(q: Riquadro) {
    const { x, c } = this;
    const { nodo, w, h } = q;
    if (w < 1 || h < 1) return;
    const su = tocca(nodo, this.sopra) || tocca(nodo, this.scelto);
    const pietra = mescola(c.pietra, c.fondo, Math.min(0.72, (q.dentro ? 0.16 : 0) + q.tono * 0.045));
    const acceso = mescola(c.luce, c.fondo, Math.min(0.5, 0.12 + (q.dentro ? 0.08 : 0) + (q.tono % 3) * 0.07));
    const base = nodo.accende === this.luce ? acceso : nodo.ignoto ? mescola(c.pietra, c.fondo, 0.85) : q.gruppo ? mescola(pietra, c.fondo, 0.8) : pietra;
    const colore = su ? mescola(base, c.testo, 0.16) : base;
    this.piatto(q, colore);
    if (nodo.ignoto) this.righe(q, mescola(c.pietra, c.fondo, su ? 0.2 : 0.45));
    if (w < 62 || h < 26) return;
    // Sopra le righe il nome ha un fondo pieno, altrimenti non si legge.
    const scritta = contrasto(colore, [255, 255, 255]) >= 4.5 ? '#fff' : '#161618';
    const { fontFamily } = getComputedStyle(document.body);
    const scrivi = (testo: string, a: number, b: number, massimo: number, peso = 400) => {
      x.font = `${peso} 13px ${fontFamily}`;
      const corto = this.accorcia(testo, massimo);
      if (!corto) return false;
      if (nodo.ignoto) {
        x.fillStyle = `rgb(${colore.join(' ')})`;
        x.beginPath();
        x.roundRect(a - 4, b - 9, x.measureText(corto).width + 8, 18, 4);
        x.fill();
      }
      x.fillStyle = scritta;
      x.fillText(corto, a, b);
      return true;
    };
    x.textBaseline = 'middle';
    x.direction = 'ltr';
    if (q.gruppo) {
      const largo = w > 150;
      scrivi(nodo.nome, q.x + 9, q.y + 14, w - (largo ? 80 : 16), 600);
      if (largo) {
        x.font = `400 13px ${fontFamily}`;
        x.textAlign = 'right';
        x.fillText(peso(nodo.peso), q.x + w - 9, q.y + 14);
        x.textAlign = 'left';
      }
    } else if (scrivi(nodo.nome, q.x + 8, q.y + 15, w - 14) && h > 44) scrivi(peso(nodo.peso), q.x + 8, q.y + 33, w - 14);
  }

  private righe({ x: a, y: b, w, h }: Posto, colore: Colore) {
    const { x } = this;
    x.save();
    x.beginPath();
    x.roundRect(a + 1, b + 1, Math.max(0, w - 2), Math.max(0, h - 2), Math.min(4, w / 4, h / 4));
    x.clip();
    x.strokeStyle = `rgb(${colore.join(' ')})`;
    x.lineWidth = 2;
    x.beginPath();
    for (let i = -h; i < w; i += 7) {
      x.moveTo(a + i, b + h);
      x.lineTo(a + i + h, b);
    }
    x.stroke();
    x.restore();
  }

  /** Il testo che sta in `massimo` pixel, con i puntini se serve. Niente se ne resterebbero meno di tre lettere. */
  private accorcia(testo: string, massimo: number): string {
    if (this.x.measureText(testo).width <= massimo) return testo;
    const lettere = [...testo];
    let [basso, alto] = [0, lettere.length];
    while (basso < alto) {
      const mezzo = Math.ceil((basso + alto) / 2);
      if (this.x.measureText(`${lettere.slice(0, mezzo).join('')}…`).width <= massimo) basso = mezzo;
      else alto = mezzo - 1;
    }
    return basso < 3 ? '' : `${lettere.slice(0, basso).join('').trimEnd()}…`;
  }

  private sotto(e: MouseEvent): Nodo | null {
    const r = this.tela.getBoundingClientRect();
    const [a, b] = [e.clientX - r.left, e.clientY - r.top];
    return this.quadri.findLast(q => a >= q.x && a < q.x + q.w && b >= q.y && b < q.y + q.h)?.nodo ?? null;
  }
}

const mescola = (a: Colore, b: Colore, quanto: number) => a.map((v, i) => Math.round(v + (b[i]! - v) * quanto)) as Colore;
const luminosita = (c: Colore) => {
  const [r, g, b] = c.map(v => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4)) as Colore;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** Quanto si distinguono due colori, come lo misurano le WCAG. */
const contrasto = (a: Colore, b: Colore) => {
  const [x, y] = [luminosita(a), luminosita(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};
