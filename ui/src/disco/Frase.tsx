import type { ReactNode } from 'react';
import { peso } from '../misure';
import type { Avanzamento } from '../motore';
import { type Frase as Testo, nomeVisibile, quanti } from './testi';

/** La frase grande della pagina, con i pulsanti che servono in quel momento. */
export const Frase = ({ testo, children }: { testo: Testo; children?: ReactNode }) => (
  <div className="min-w-0 [&>*]:pointer-events-auto">
    <p className="max-w-[30ch] text-[32px] leading-[1.14] font-[450] tracking-[-0.03em] [overflow-wrap:anywhere] max-[1279px]:text-[27px]">
      {testo.forte} <span className="line-clamp-3 text-tenue">{testo.piano}</span>
    </p>
    {testo.nota && <p className="mt-3 max-w-[62ch] text-tenue select-text">{testo.nota}</p>}
    {children && <div className="mt-[14px] flex flex-wrap gap-2">{children}</div>}
  </div>
);

/** Quanto si è letto finora. La barra si ferma prima della fine: il resto è lo spazio che non si può leggere. */
export function Avanza({ a, usati }: { a: Avanzamento | null; usati: number }) {
  const letti = a?.occupata ?? 0;
  return (
    <div className="pointer-events-auto grid w-full max-w-[460px] gap-[7px] text-[13px] text-tenue">
      <progress max={usati} value={Math.min(letti, usati)} aria-label="Spazio letto finora" className="sottile" />
      <p className="tabular-nums">{peso(letti)} letti, {quanti(a?.file ?? 0, 'file', 'file')}</p>
      <p className="h-5 truncate"><bdi>{a && nomeVisibile(a.dove)}</bdi></p>
    </div>
  );
}
