import { fluidita, type Fluidita } from '../misure';
import type { Disco3D } from './disco3d';
import type { Nodo } from './nodo';

/** Entra ed esce dalle cartelle più grandi e misura ogni fotogramma, compreso quello in cui si costruiscono i blocchi. */
export async function provaFluidita(mappa: Disco3D, radice: Nodo): Promise<Fluidita> {
  const tempi: number[] = [];
  const fotogramma = () => new Promise<number>(requestAnimationFrame);
  const grandi = radice.figli.toSorted((a, b) => b.peso - a.peso);
  const giro = [grandi[0], radice, grandi[1], grandi[1]?.figli[0], grandi[1], radice, grandi[2], radice].filter(n => n !== undefined);
  // Un giro a vuoto: la prima volta la scheda grafica prepara i materiali, e succede una volta sola.
  mappa.vai(radice);
  for (let i = 0; i < 40; i++) await fotogramma();
  let prima = await fotogramma();
  for (const n of giro) {
    mappa.vai(n);
    const fine = performance.now() + 2000;
    do {
      const ora = await fotogramma();
      tempi.push(ora - prima);
      prima = ora;
    } while (mappa.inMovimento && performance.now() < fine);
  }
  return fluidita(tempi);
}
