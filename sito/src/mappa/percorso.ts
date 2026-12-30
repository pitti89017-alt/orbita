/** I conti del racconto: dove siamo con lo scorrimento e dove sta ogni pezzo. Niente 3D: si provano da soli. */

export const lim = (x: number, da = 0, a = 1) => Math.min(a, Math.max(da, x));
export const dolce = (x: number) => { const t = lim(x); return t * t * t * (t * (6 * t - 15) + 10); };
export const mescola = (a: number, b: number, k: number) => a * (1 - k) + b * k;

/** Il passo del racconto, con la virgola: 0 è l'inizio, 1 quando il secondo riquadro ha riempito la finestra. `cime`: dove comincia ogni riquadro. */
export const passo = (cime: number[], alto: number) => cime.slice(1).reduce((s, cima) => s + lim((alto - cima) / alto), 0);

/** Quanto è accesa una scritta che vale da un passo a un altro. */
export const acceso = (p: number, da: number, a: number) => lim((p - da + 0.35) / 0.3) * lim((a + 0.35 - p) / 0.3);

/** Quanto è uscito il pezzo `i` di `n`: escono uno dopo l'altro al passo 3 e rientrano al 4, nell'ordine contrario. */
export function uscita(p: number, i: number, n: number): number {
  const k = p <= 3 ? lim((p - 2.1) / 0.9) : lim((4 - p) / 0.9);
  const attesa = n > 1 ? (i / (n - 1)) * 0.45 : 0;
  return lim((k - attesa) / 0.55);
}

/** Il posto in fila nel Cestino, davanti al disco: l'angolo sullo schermo, in senso orario da mezzogiorno. */
export const nelCestino = (i: number, n: number) => Math.PI + (i - (n - 1) / 2) * 0.54;

/** Prima si alza sopra agli altri, poi va verso l'esterno e si posa. */
export function strada(k: number): { fuori: number; su: number } {
  return { fuori: dolce((k - 0.22) / 0.78), su: dolce(k / 0.4) * (1 - dolce((k - 0.6) / 0.4)) };
}

export type Posa = { /** Gradi sopra il piano del disco. */ alta: number; giro: number; /** Diametro, in parti dello spazio. */ grande: number; x: number; y: number };
/** Una posa per passo, sullo schermo largo e su quello stretto. */
export const POSE: Record<'largo' | 'stretto', Posa[]> = {
  largo: [
    { alta: 40, giro: -0.15, grande: 1.3, x: 0.2, y: -0.03 },
    { alta: 66, giro: 0, grande: 0.94, x: 0.19, y: 0.01 },
    { alta: 46, giro: 0.6, grande: 1.06, x: 0.19, y: 0 },
    { alta: 50, giro: 0.8, grande: 0.76, x: 0.19, y: -0.07 },
    { alta: 60, giro: 0.3, grande: 0.96, x: 0.19, y: 0.01 },
  ],
  stretto: [
    { alta: 42, giro: -0.15, grande: 1.04, x: 0.03, y: -0.255 },
    { alta: 66, giro: 0, grande: 0.93, x: 0, y: -0.18 },
    { alta: 50, giro: 0.6, grande: 0.98, x: 0, y: -0.18 },
    { alta: 52, giro: 0.8, grande: 0.72, x: 0, y: -0.25 },
    { alta: 60, giro: 0.3, grande: 0.93, x: 0, y: -0.18 },
  ],
};
export function posa(p: number, forma: 'largo' | 'stretto'): Posa {
  const pose = POSE[forma];
  const i = Math.min(pose.length - 2, Math.floor(p));
  const [a, b, k] = [pose[i]!, pose[i + 1]!, dolce(p - i)];
  return { alta: mescola(a.alta, b.alta, k), giro: mescola(a.giro, b.giro, k), grande: mescola(a.grande, b.grande, k), x: mescola(a.x, b.x, k), y: mescola(a.y, b.y, k) };
}
