import { type KeyboardEvent, type Ref } from 'react';
import { Icona, type NomeIcona } from '../icone';
import { peso } from '../misure';
import type { VoceVista } from '../motore';
import { type Luce, nomeVoce } from './testi';

const ICONE: Partial<Record<VoceVista['genere'], NomeIcona>> = { cartella: 'cartella', file: 'file', 'altri-file': 'fileInsieme', 'altri-elementi': 'fileInsieme', volume: 'disco' };

type Props = {
  nodo: Pick<VoceVista, 'genere' | 'chiave' | 'nome' | 'figli'>;
  sistema: string;
  scelto: number | null;
  scegli: (v: VoceVista) => void;
  /** Lo spazio libero, da scrivere in fondo solo quando si guarda tutto il disco. */
  liberi: number | null;
  /** Quale livello è acceso nella mappa: le barre ne mostrano la stessa parte. */
  luce?: Luce;
  ref?: Ref<HTMLUListElement>;
};

/** Cosa c'è nella cartella aperta, dal più pesante. Al massimo 501 righe: quelle fuori dallo schermo il browser non le disegna. */
export function Elenco({ nodo, sistema, scelto, scegli, liberi, luce = 'g', ref }: Props) {
  const massimo = nodo.figli[0]?.peso || 1;
  return (
    <>
      <h2 className="sr-only">Contenuto di {nomeVoce(nodo, sistema)}</h2>
      {!nodo.figli.length && <p className="px-3 py-2 text-tenue">Questa cartella è vuota.</p>}
      <ul role="list" ref={ref} onKeyDown={frecce}>
        {nodo.figli.map(v => {
          const nome = nomeVoce(v, sistema);
          const accesi = luce === 'g' ? v.verdi : v.gialli;
          const icona = nodo.genere === 'disco' ? undefined : ICONE[v.genere];
          const dentro = (
            <>
              {icona && <Icona nome={icona} className="row-span-2 size-[22px] text-tenue" />}
              <bdi className="truncate" title={nome}>{nome}</bdi>
              <span className="tabular-nums">{peso(v.peso)}{accesi > 0 && <span className="sr-only">, di cui {peso(accesi)} {luce === 'g' ? 'che si ricreano da soli' : 'da controllare'}</span>}</span>
              {v.haFigli ? <Icona nome="avanti" className="size-[14px] text-tenue" /> : <i />}
              <span aria-hidden="true" className={`mt-[7px] h-[3px] ${icona ? 'col-start-2' : 'col-start-1'} -col-end-2`}>
                <i className={`flex h-full min-w-[3px] justify-end overflow-hidden rounded-[2px] ${v.genere === 'non-spiegato' ? 'tratteggio' : 'bg-asta'}`} style={{ width: `${(v.peso / massimo) * 100}%` }}>
                  {accesi > 0 && <i className={`h-full ${luce === 'g' ? 'bg-luce' : 'bg-attento'}`} style={{ width: `${(accesi / v.peso) * 100}%` }} />}
                </i>
              </span>
            </>
          );
          const forma = `grid w-full items-center gap-x-2 rounded-[10px] py-2 pr-2 pl-3 text-left -outline-offset-2 ${icona ? 'grid-cols-[24px_minmax(0,1fr)_auto_14px]' : 'grid-cols-[minmax(0,1fr)_auto_14px]'}`;
          return (
            <li key={v.id ?? v.chiave ?? v.genere} className="riga-pigra">
              {v.id == null
                ? <div className={forma}>{dentro}</div>
                : <button type="button" data-voce={v.id} aria-current={scelto === v.id || undefined} onClick={() => scegli(v)} className={`${forma} hover:bg-passa data-[sopra]:bg-passa aria-[current]:bg-scelta`}>{dentro}</button>}
            </li>
          );
        })}
      </ul>
      {liberi !== null && <p className="mt-2.5 mr-2 ml-3 flex justify-between border-t border-riga py-3 pr-[22px] text-tenue"><span>Spazio libero</span><span className="tabular-nums">{peso(liberi)}</span></p>}
    </>
  );
}

function frecce(e: KeyboardEvent<HTMLUListElement>) {
  const passo = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (!passo) return;
  e.preventDefault();
  const tutti = [...e.currentTarget.querySelectorAll('button')];
  tutti[tutti.indexOf(e.target as HTMLButtonElement) + passo]?.focus();
}
