/** Le righe degli strumenti, tutte insieme. Qui non c'è niente di grafico: si prova da solo. */
import { nomeVisibile } from '../disco/testi';
import type { RigaStrumento, Strumenti } from '../motore';

const ORDINE = { togli: 0, guarda: 1, tieni: 2 };

/** Prima quelle che conviene togliere; in ogni parte dalla più pesante. */
export const inRighe = (s: Strumenti | null): RigaStrumento[] =>
  (s?.gruppi ?? []).flatMap(g => g.righe)
    .map(r => ({ ...r, nome: r.nome === null ? null : nomeVisibile(r.nome) }))
    .sort((a, b) => ORDINE[a.consiglio] - ORDINE[b.consiglio] || (b.peso ?? 0) - (a.peso ?? 0));

export type Muto = { chi: string; stato: 'spento' | 'non-risponde'; parole: string };
/** Gli strumenti che ci sono, ma non hanno detto cosa hanno. */
export const mute = (s: Strumenti | null): Muto[] =>
  (s?.gruppi ?? []).flatMap(({ chi, stato, parole }) => (stato === 'letto' ? [] : [{ chi, stato, parole }]));

export const nomeRiga = (r: Pick<RigaStrumento, 'nome' | 'cosa'>) => r.nome ?? r.cosa;

export function cercaRighe(righe: RigaStrumento[], testo: string): RigaStrumento[] {
  const q = testo.trim().toLowerCase();
  return q ? righe.filter(r => `${r.nome ?? ''}\n${r.cosa}\n${r.chi}`.toLowerCase().includes(q)) : righe;
}
