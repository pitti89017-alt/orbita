/** Le voci che si possono togliere e quelle scelte. Qui non c'è niente di grafico: si prova da solo. */
import { nomeVisibile } from '../disco/testi';
import type { Pulizia } from '../motore';

export type Voce = {
  id: number;
  nome: string;
  /** Cos'è, se il nome non lo dice già. */
  cosa: string | null;
  chi: string;
  seTolgo: string;
  livello: 'verde' | 'giallo';
  via: string;
  peso: number;
  modificata: number;
};
export type Scelti = ReadonlySet<number>;

export const unite = ({ regole, voci }: Pulizia): Voce[] =>
  voci.map(({ regola, nome, via, ...v }) => {
    const { nome: cosa, ...r } = regole[regola]!;
    return { ...v, ...r, nome: nome === null ? cosa : nomeVisibile(nome), cosa: nome === null ? null : cosa, via: nomeVisibile(via) };
  });

export function cerca(voci: Voce[], testo: string): Voce[] {
  const q = testo.trim().toLowerCase();
  return q ? voci.filter(v => `${v.nome}\n${v.chi}\n${v.cosa ?? ''}\n${v.via}`.toLowerCase().includes(q)) : voci;
}

export const aGruppi = (voci: Voce[]) => ({ verdi: voci.filter(v => v.livello === 'verde'), gialli: voci.filter(v => v.livello === 'giallo') });

/** Mette o toglie insieme le voci mostrate. Quelle da controllare si scelgono solo una per una: qui non passano mai. */
export function inBlocco(scelti: Scelti, mostrate: Voce[], si: boolean): Scelti {
  const nuovi = new Set(scelti);
  for (const v of aGruppi(mostrate).verdi) si ? nuovi.add(v.id) : nuovi.delete(v.id);
  return nuovi;
}

export function quantiScelti(voci: Voce[], scelti: Scelti): 'nessuno' | 'alcuni' | 'tutti' {
  const n = voci.filter(v => scelti.has(v.id)).length;
  return n === 0 ? 'nessuno' : n === voci.length ? 'tutti' : 'alcuni';
}

export const somma = (voci: { peso: number }[]) => voci.reduce((s, v) => s + v.peso, 0);
