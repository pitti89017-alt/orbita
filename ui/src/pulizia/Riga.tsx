import { memo, type ReactNode } from 'react';
import { data } from '../disco/testi';
import { peso } from '../misure';
import type { Voce } from './elenco';
import { consiglio } from './testi';

/** Alta sempre uguale, a parte quando si apre: da qui l'elenco sa quali righe si vedono. */
export const ALTA = 52;

type Props = {
  voce: Voce;
  scelta: boolean;
  aperta: boolean;
  spunta: (id: number, si: boolean) => void;
  apri: (id: number) => void;
  /** La scheda, quando a fianco non c'è posto. */
  children?: ReactNode;
  'aria-setsize': number;
  'aria-posinset': number;
  'data-riga': number;
};

export const Riga = memo(function Riga({ voce: v, scelta, aperta, spunta, apri, children, ...posto }: Props) {
  const c = consiglio(v);
  return (
    <li {...posto} className="riga">
      <label className="casella"><input type="checkbox" checked={scelta} onChange={e => spunta(v.id, e.target.checked)} aria-label={`Seleziona ${v.nome}`} /></label>
      <button type="button" aria-expanded={aperta} onClick={() => apri(v.id)}>
        <span className="grid min-w-0 flex-1 leading-[1.36]">
          <bdi className="truncate">{v.nome}</bdi>
          <span className="truncate text-[13px] text-tenue"><span className={c.scritta}>{c.verbo}</span>{c.corto && `: ${c.corto}`}</span>
        </span>
        <bdi className="col-chi truncate">{v.chi}</bdi>
        <span className="col-quando truncate">{data(v.modificata)}</span>
        <span className="col-peso">{peso(v.peso)}</span>
      </button>
      {children}
    </li>
  );
});
