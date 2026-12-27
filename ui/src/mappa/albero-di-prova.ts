import type { Nodo } from './nodo';

/** Un disco inventato, sempre uguale: serve solo a misurare la fluidità della mappa, e la pagina lo dice. */
export function alberoDiProva(): Nodo {
  let seme = 7;
  const caso = () => (seme = (seme * 48271) % 2147483647) / 2147483647;
  const crea = (id: string, peso: number, profondo: number, su: Nodo | null): Nodo => {
    const nodo: Nodo = { id, nome: `Cartella ${id}`, peso, accende: profondo > 1 && caso() < 0.13 ? 'g' : null, figli: [], su, profondo };
    if (profondo === 5) return nodo;
    const pesi = Array.from({ length: 9 - profondo }, () => caso() ** 2 + 0.05);
    const somma = pesi.reduce((s, x) => s + x, 0);
    nodo.figli = pesi.map((x, i) => crea(`${id}.${i + 1}`, (peso * x) / somma, profondo + 1, nodo));
    return nodo;
  };
  return crea('1', 400, 0, null);
}
