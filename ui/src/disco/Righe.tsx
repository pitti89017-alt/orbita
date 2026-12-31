import type { ReactNode } from 'react';

export type Riga = [nome: string, valore: ReactNode, nota?: string];

/** Nomi e valori. `stretta`, o in una finestra piccola: ogni nome sta sopra il suo valore. */
export const Righe = ({ righe, stretta }: { righe: Riga[]; stretta?: boolean }) => (
  <dl className={`grid gap-x-4 ${stretta ? 'gap-y-2.5 pb-1' : 'gap-y-2.5 min-[480px]:grid-cols-[auto_minmax(0,1fr)] min-[480px]:gap-y-1.5'}`}>
    {righe.map(([nome, valore, nota]) => (
      <div key={nome} className={stretta ? '' : 'min-[480px]:col-span-2 min-[480px]:grid min-[480px]:grid-cols-subgrid'}>
        <dt className="text-tenue">{nome}</dt>
        <dd className="tabular-nums [overflow-wrap:anywhere] select-text"><bdi>{valore}</bdi>{nota && <span className="block text-[13px] text-tenue">{nota}</span>}</dd>
      </div>
    ))}
  </dl>
);
