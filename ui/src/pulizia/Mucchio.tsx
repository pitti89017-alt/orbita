import type { ReactNode } from 'react';
import { Icona } from '../icone';
import { peso } from '../misure';
import { useStretto } from '../stretto';
import { Lunga } from './Lunga';

export type Cosa = { id: number; nome: string; peso: number; /** Perché è rimasta dov'è. */ perche?: string };

/** Un elenco dentro un foglio: il nome, quanto pesa e, se serve, perché. */
export function Mucchio({ voci, nome }: { voci: Cosa[]; nome: string }) {
  const piccola = useStretto(560);
  if (!voci.length) return null;
  // Tutte alte uguali: quanto serve al motivo più lungo, che va a capo fino a due righe, o tre in una finestra piccola.
  const lungo = Math.max(...voci.map(v => v.perche?.length ?? 0));
  const alta = 36 + 18 * Math.min(piccola ? 3 : 2, Math.ceil(lungo / (piccola ? 32 : 62)));
  return (
    <div role="group" tabIndex={0} aria-label={nome} className="mucchio">
      <Lunga
        voci={voci}
        alta={alta}
        riga={(v, posto) => (
          <li key={v.id} {...posto} className="grid grid-cols-1 content-center px-3.5 leading-[1.36]" style={{ height: alta }}>
            <span className="flex gap-3">
              <bdi className="min-w-0 flex-1 truncate">{v.nome}</bdi>
              <span className="text-tenue tabular-nums">{peso(v.peso)}</span>
            </span>
            {v.perche && <span className="line-clamp-2 text-[13px] text-tenue max-[559px]:line-clamp-3">{v.perche}</span>}
          </li>
        )}
      />
    </div>
  );
}

/** Il titolo di un foglio. Il fuoco ci va a ogni passo: chi ascolta sente cosa è cambiato. */
export const Titolo = ({ children }: { children: ReactNode }) => <h2 id="foglio" tabIndex={-1} className="titolo outline-none">{children}</h2>;

/** Chi è rimasto indietro, e perché. */
export const Rimasti = ({ titolo, voci }: { titolo: string; voci: Cosa[] }) =>
  titolo ? (
    <>
      <h3 className="mt-1 flex items-center gap-2 font-medium"><Icona nome="avviso" className="size-[18px] text-attento" />{titolo}</h3>
      <Mucchio voci={voci} nome={titolo} />
    </>
  ) : null;
