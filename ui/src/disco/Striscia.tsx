import type { ReactNode } from 'react';
import { Icona } from '../icone';

/** Un avviso sopra quello che si sta guardando, con quello che si può fare. */
export const Striscia = ({ testo, children }: { testo: string; children?: ReactNode }) => (
  <div className="relative z-2 mx-[18px] mb-2 flex flex-none flex-wrap items-center gap-3 rounded-xl bg-passa py-2.5 pr-2.5 pl-4 inset-ring inset-ring-riga">
    <Icona nome="avviso" className="size-[18px] text-attento" />
    <p className="min-w-[200px] flex-1">{testo}</p>
    {children}
  </div>
);
