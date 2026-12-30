// Copiato da ui/src con «npm run mappa»: non modificare qui.
import { BufferGeometry, Float32BufferAttribute } from 'three';

export const GIRO = Math.PI * 2;

/**
 * Settore di anello con gli spigoli smussati, dall'angolo `a0` ad `a1` (in senso orario da mezzogiorno),
 * tra i raggi `r0` e `r1`, alto `h`. Gruppo 0: la faccia di pietra. Gruppo 1: i fianchi di metallo.
 */
export function settore(a0: number, a1: number, r0: number, r1: number, h: number): BufferGeometry | null {
  const largo = (a1 - a0) * r1;
  const aria = 0.0042;
  const smusso = Math.max(0.0008, Math.min(0.0105, largo * 0.16, (r1 - r0) * 0.12));
  const margine = Math.min(aria, largo * 0.12) + smusso;
  const fuori: [number, number] = [a0 + margine / r1, a1 - margine / r1];
  const dentro: [number, number] = [a0 + margine / r0, a1 - margine / r0];
  if (fuori[1] <= fuori[0]) return null;
  if (dentro[1] < dentro[0]) dentro[0] = dentro[1] = (a0 + a1) / 2;

  // Il contorno: posizione e direzione verso l'esterno di ogni punto.
  const passi = Math.max(1, Math.ceil((a1 - a0) / 0.05));
  const contorno: [x: number, y: number, nx: number, ny: number][] = [];
  const punto = (r: number, a: number, nx: number, ny: number) => contorno.push([r * Math.sin(a), r * Math.cos(a), nx, ny]);
  const rFuori = r1 - aria - smusso;
  const rDentro = r0 + aria + smusso;
  for (let i = 0; i <= passi; i++) {
    const a = fuori[0] + ((fuori[1] - fuori[0]) * i) / passi;
    punto(rFuori, a, Math.sin(a), Math.cos(a));
  }
  punto(rFuori, fuori[1], Math.cos(a1), -Math.sin(a1));
  punto(rDentro, dentro[1], Math.cos(a1), -Math.sin(a1));
  for (let i = passi; i >= 0; i--) {
    const a = dentro[0] + ((dentro[1] - dentro[0]) * i) / passi;
    punto(rDentro, a, -Math.sin(a), -Math.cos(a));
  }
  punto(rDentro, dentro[0], -Math.cos(a0), Math.sin(a0));
  punto(rFuori, fuori[0], -Math.cos(a0), Math.sin(a0));

  const posizioni: number[] = [];
  const normali: number[] = [];
  const uv: number[] = [];
  const indici: number[] = [];
  const quanti = contorno.length;
  for (const [x, y] of contorno) {
    posizioni.push(x, y, h);
    normali.push(0, 0, 1);
    uv.push(x, y);
  }
  for (let i = 0; i < passi; i++) {
    const opposto = 2 * passi + 3 - i;
    indici.push(i, opposto, i + 1, i + 1, opposto, opposto - 1);
  }
  const faccia = indici.length;

  // Dalla faccia al fondo: lo smusso in due passi, poi il fianco dritto. [quanto sporge, quota, normale di lato, normale in su]
  const q = Math.SQRT1_2;
  const giri: [number, number, number, number][] = [[0, h, 0.35, 0.94], [q, h - smusso * (1 - q), q, q], [1, h - smusso, 1, 0], [1, 0, 1, 0]];
  for (const [sporge, z, lato, su] of giri)
    for (const [x, y, nx, ny] of contorno) {
      posizioni.push(x + nx * smusso * sporge, y + ny * smusso * sporge, z);
      normali.push(nx * lato, ny * lato, su);
      uv.push(x, y);
    }
  for (let giro = 1; giro < giri.length; giro++)
    for (let i = 0; i < quanti; i++) {
      const j = (i + 1) % quanti;
      const [a, b] = [giro * quanti + i, giro * quanti + j];
      indici.push(a, b, a + quanti, b, b + quanti, a + quanti);
    }

  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(posizioni, 3));
  g.setAttribute('normal', new Float32BufferAttribute(normali, 3));
  g.setAttribute('uv', new Float32BufferAttribute(uv, 2));
  g.setIndex(indici);
  g.addGroup(0, faccia, 0);
  g.addGroup(faccia, indici.length - faccia, 1);
  return g;
}
