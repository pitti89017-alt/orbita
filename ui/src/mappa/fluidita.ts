import { fluidita, type Fluidita } from '../misure';
import type { Disco3D } from './disco3d';
import type { Nodo } from './nodo';

/**
 * Entra ed esce dalle cartelle più grandi e misura ogni fotogramma, compresi quelli in cui il motore risponde e si costruiscono
 * i blocchi. `apri` mostra una cartella come fa la pagina Disco.
 */
export async function provaFluidita(mappa: Disco3D, radice: Nodo, apri: (n: Nodo) => Promise<void>): Promise<Fluidita> {
  const tempi: number[] = [];
  const fotogramma = () => new Promise<number>(requestAnimationFrame);
  const grandi = radice.figli.filter(n => n.haFigli).toSorted((a, b) => b.peso - a.peso);
  const giro = [grandi[0], radice, grandi[1], grandi[1]?.figli.find(n => n.haFigli), grandi[1], radice, grandi[2], radice].filter(n => n !== undefined);
  // Un giro a vuoto: la prima volta la scheda grafica prepara i materiali, e succede una volta sola.
  await apri(radice);
  for (let i = 0; i < 40; i++) await fotogramma();
  let prima = await fotogramma();
  for (const n of giro) {
    let aperta = false;
    const apertura = apri(n).finally(() => (aperta = true));
    // Un errore si guarda dopo il giro di fotogrammi: qui serve solo a non perderlo per strada.
    apertura.catch(() => {});
    const fine = performance.now() + 2000;
    do {
      const ora = await fotogramma();
      tempi.push(ora - prima);
      prima = ora;
    } while ((!aperta || mappa.inMovimento) && performance.now() < fine);
    await apertura;
  }
  return fluidita(tempi);
}
