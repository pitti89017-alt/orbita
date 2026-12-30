// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { BufferGeometry, Float32BufferAttribute } from 'three';

export const GIRO = Math.PI * 2;
/** Un pezzo di anello: [inizio, fine, raggio interno, raggio esterno, altezza]. Inizio e fine sono parti del giro, in senso orario da mezzogiorno. */
export type Forma = [number, number, number, number, number];
/** In quanti tratti dritti dividere l'arco perché sembri curvo. */
export const passiPer = (quota: number) => Math.max(1, Math.ceil((quota * GIRO) / 0.05));

/** Settore di anello con gli spigoli smussati, dall'angolo `a0` ad `a1`, tra i raggi `r0` e `r1`, alto `h`. `null` se non si vedrebbe. */
export function settore(a0: number, a1: number, r0: number, r1: number, h: number): BufferGeometry | null {
  const g = vivo(passiPer((a1 - a0) / GIRO));
  return piega(g, [a0 / GIRO, a1 / GIRO, r0, r1, h], true) ? g : null;
}

/**
 * I triangoli di un blocco, senza ancora una forma: la dà `piega`, anche a ogni fotogramma. Gruppo 0: la faccia di pietra.
 * Gruppo 1: i fianchi di metallo.
 */
export function vivo(passi: number): BufferGeometry {
  const quanti = 2 * passi + 6;
  const indici: number[] = [];
  for (let i = 0; i < passi; i++) {
    const opposto = 2 * passi + 3 - i;
    indici.push(i, opposto, i + 1, i + 1, opposto, opposto - 1);
  }
  const faccia = indici.length;
  for (let giro = 1; giro < 4; giro++)
    for (let i = 0; i < quanti; i++) {
      const j = (i + 1) % quanti;
      const [a, b] = [giro * quanti + i, giro * quanti + j];
      indici.push(a, b, a + quanti, b, b + quanti, a + quanti);
    }
  const g = new BufferGeometry();
  for (const [nome, n] of [['position', 3], ['normal', 3], ['uv', 2]] as const) g.setAttribute(nome, new Float32BufferAttribute(new Float32Array(quanti * 5 * n), n));
  g.setIndex(indici);
  g.addGroup(0, faccia, 0);
  g.addGroup(faccia, indici.length - faccia, 1);
  g.userData.passi = passi;
  return g;
}

/** Dà al blocco questa forma. Falso, senza toccarlo, se è così stretto che non si vedrebbe. Con `trama` anche il disegno della pietra si adatta. */
export function piega(g: BufferGeometry, [inizio, fine, r0, r1, h]: Forma, trama: boolean): boolean {
  const passi = g.userData.passi as number;
  const [a0, a1, spesso] = [inizio * GIRO, fine * GIRO, r1 - r0];
  const largo = (a1 - a0) * r1;
  if (spesso < 0.003 || largo < 0.002) return false;
  const aria = Math.min(0.0042, spesso * 0.15);
  const smusso = Math.max(0.0008, Math.min(0.0105, largo * 0.16, spesso * 0.12));
  const margine = Math.min(aria, largo * 0.12) + smusso;
  const fuori: [number, number] = [a0 + margine / r1, a1 - margine / r1];
  const dentro: [number, number] = [a0 + margine / r0, a1 - margine / r0];
  if (fuori[1] <= fuori[0]) return false;
  if (dentro[1] < dentro[0]) dentro[0] = dentro[1] = (a0 + a1) / 2;

  const [P, N, U] = (['position', 'normal', 'uv'] as const).map(nome => g.getAttribute(nome).array as Float32Array) as [Float32Array, Float32Array, Float32Array];
  const quanti = 2 * passi + 6;
  const q = Math.SQRT1_2;
  let i = 0;
  // Ogni punto del contorno, con la direzione verso l'esterno: una volta sulla faccia, poi giù fino al fondo. Lo smusso in due passi, poi il fianco dritto.
  const punto = (r: number, a: number, nx: number, ny: number) => {
    const [x, y] = [r * Math.sin(a), r * Math.cos(a)];
    const metti = (giro: number, sporge: number, z: number, lato: number, su: number) => {
      const v = (giro * quanti + i) * 3;
      P[v] = x + nx * smusso * sporge;
      P[v + 1] = y + ny * smusso * sporge;
      P[v + 2] = z;
      N[v] = nx * lato;
      N[v + 1] = ny * lato;
      N[v + 2] = su;
      if (!trama) return;
      U[(giro * quanti + i) * 2] = x;
      U[(giro * quanti + i) * 2 + 1] = y;
    };
    metti(0, 0, h, 0, 1);
    metti(1, 0, h, 0.35, 0.94);
    metti(2, q, h - smusso * (1 - q), q, q);
    metti(3, 1, h - smusso, 1, 0);
    metti(4, 1, 0, 1, 0);
    i++;
  };
  const rFuori = r1 - aria - smusso;
  const rDentro = r0 + aria + smusso;
  for (let k = 0; k <= passi; k++) {
    const a = fuori[0] + ((fuori[1] - fuori[0]) * k) / passi;
    punto(rFuori, a, Math.sin(a), Math.cos(a));
  }
  punto(rFuori, fuori[1], Math.cos(a1), -Math.sin(a1));
  punto(rDentro, dentro[1], Math.cos(a1), -Math.sin(a1));
  for (let k = passi; k >= 0; k--) {
    const a = dentro[0] + ((dentro[1] - dentro[0]) * k) / passi;
    punto(rDentro, a, -Math.sin(a), -Math.cos(a));
  }
  punto(rDentro, dentro[0], -Math.cos(a0), Math.sin(a0));
  punto(rFuori, fuori[0], -Math.cos(a0), Math.sin(a0));
  for (const nome of trama ? ['position', 'normal', 'uv'] : ['position', 'normal']) g.getAttribute(nome).needsUpdate = true;
  return true;
}
