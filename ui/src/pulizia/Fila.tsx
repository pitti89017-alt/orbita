import { type KeyboardEvent, type ReactNode, useId } from 'react';
import { data } from '../disco/testi';
import { peso } from '../misure';

/** Alta sempre uguale, a parte quando si apre: da qui l'elenco sa quali righe si vedono. */
export const ALTA = 52;

export type Posto = { 'aria-setsize': number; 'aria-posinset': number; 'data-riga': number };
/** Quello che serve a ogni riga di un elenco, qualunque cosa mostri. */
export type PropsRiga<V> = Posto & {
  voce: V;
  scelta: boolean;
  aperta: boolean;
  spunta: (id: number, si: boolean) => void;
  apri: (id: number) => void;
  /** La scheda, quando a fianco non c'è posto. */
  children?: ReactNode;
};

type Voce = { id: number; nome: string; peso: number; modificata: number; chi?: string };
/** Una riga che si può scegliere e aprire. `sotto`: la scritta piccola sotto il nome. */
export function Fila({ voce: v, sotto, ferma, detto, scelta, aperta, spunta, apri, children, ...posto }: PropsRiga<Voce> & { sotto: ReactNode; /** Non si può scegliere. */ ferma?: boolean; /** Per chi ascolta, quando il nome da solo non distingue la riga. */ detto?: string }) {
  // Una casella ferma non si disattiva: le frecce ci passano, e chi ascolta ne sente il motivo.
  const motivo = useId();
  return (
    <li {...posto} className="riga">
      <label className="casella"><input type="checkbox" checked={scelta} aria-disabled={ferma || undefined} aria-describedby={ferma ? motivo : undefined} onChange={e => ferma || spunta(v.id, e.target.checked)} aria-label={`Seleziona ${detto ?? v.nome}`} /></label>
      <button type="button" aria-expanded={aperta} onClick={() => apri(v.id)}>
        <span className="grid min-w-0 flex-1 leading-[1.36]">
          <bdi className="truncate">{v.nome}</bdi>
          <span id={ferma ? motivo : undefined} className="truncate text-[13px] text-tenue">{sotto}</span>
        </span>
        {v.chi !== undefined && <bdi className="col-chi truncate">{v.chi}</bdi>}
        <span className="col-quando truncate">{v.modificata ? data(v.modificata) : '—'}</span>
        <span className="col-peso">{peso(v.peso)}</span>
      </button>
      {children}
    </li>
  );
}

export const Colonne = ({ chi, quando = 'Modificato' }: { chi?: boolean; quando?: string }) => (
  <div className="colonne" aria-hidden="true"><span className="flex-1 pl-[44px]">Nome</span>{chi && <span className="col-chi">Creato da</span>}<span className="col-quando">{quando}</span><span className="col-peso">Dimensione</span></div>
);

/** Su e giù passano alla riga vicina, restando sulla casella o sul nome. */
export function frecce(e: KeyboardEvent<HTMLElement>) {
  const passo = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  const qui = e.target as HTMLElement;
  const riga = qui.closest('.riga');
  if (!passo || !riga) return;
  e.preventDefault();
  const tutte = [...e.currentTarget.querySelectorAll('.riga')];
  tutte[tutte.indexOf(riga) + passo]?.querySelector<HTMLElement>(qui.matches('input') ? 'input' : 'button')?.focus();
}
