import type { AppRiga, Pesata } from '../motore';

export type Riga = { id: number; nome: string; versione: string; editore: string; peso: number | null; parziale: boolean; usata: number | null; icona: string | null };

/** L'elenco del sistema, con quello che si è saputo guardando ogni app. */
export const unisci = (app: AppRiga[], pesate: ReadonlyMap<number, Pesata>): Riga[] =>
  app.map(({ id, nome, versione, editore, peso }) => {
    const p = pesate.get(id);
    return { id, nome, versione, editore: p?.editore || editore, peso: p?.peso ?? peso, parziale: !!p?.parziale, usata: p?.usata ?? null, icona: p?.icona ?? null };
  });

/** Dalla più pesante. Finché si misura resta per nome: le righe non saltano sotto il dito. */
export const ordina = (righe: Riga[], misurando: boolean) => righe.toSorted((a, b) => (misurando ? 0 : (b.peso ?? -1) - (a.peso ?? -1)) || a.nome.localeCompare(b.nome, 'it'));

export function cerca(righe: Riga[], cercato: string) {
  const t = cercato.trim().toLocaleLowerCase('it');
  return t ? righe.filter(r => `${r.nome} ${r.editore}`.toLocaleLowerCase('it').includes(t)) : righe;
}
