import { Fragment } from 'react';
import { Icona } from '../icone';
import type { Ramo } from '../motore';
import { nomeVoce } from './testi';

export const Percorso = ({ strada, sistema, vai }: { strada: Ramo['strada']; sistema: string; vai: (id: number) => void }) => (
  <nav aria-label="Percorso" className="-ml-[7px] min-w-0 flex-1 overflow-x-auto">
    <ol role="list" className="flex items-center">
      {strada.map((p, i) => {
        const nome = nomeVoce(p, sistema);
        const qui = i === strada.length - 1;
        return (
          <Fragment key={p.id}>
            {i > 0 && <li aria-hidden="true"><Icona nome="avanti" className="size-[14px] text-tenue" /></li>}
            <li>
              <button type="button" title={nome} aria-current={qui ? 'location' : undefined} onClick={() => vai(p.id)} className={`block h-8 max-w-[220px] truncate rounded-[8px] px-[7px] -outline-offset-2 hover:text-testo ${qui ? 'font-medium' : 'text-tenue'}`}>
                <bdi>{nome}</bdi>
              </button>
            </li>
          </Fragment>
        );
      })}
    </ol>
  </nav>
);
