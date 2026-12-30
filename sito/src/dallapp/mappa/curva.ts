// Copiato da ui/src con «npm run mappa»: non modificare qui.
export const tra = (a: number, b: number, k: number) => a + (b - a) * k;

/** Una curva di movimento, come `cubic-bezier` nei fogli di stile. */
export const curva = (x1: number, y1: number, x2: number, y2: number) => (x: number) => {
  if (x <= 0) return 0;
  if (x >= 1) return 1;
  const punto = (p: number, q: number, s: number) => 3 * p * s * (1 - s) ** 2 + 3 * q * s * s * (1 - s) + s ** 3;
  let [giu, su] = [0, 1];
  for (let i = 0; i < 22; i++) {
    const mezzo = (giu + su) / 2;
    if (punto(x1, x2, mezzo) < x) giu = mezzo;
    else su = mezzo;
  }
  return punto(y1, y2, giu);
};
