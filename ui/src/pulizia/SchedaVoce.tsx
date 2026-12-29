import { Righe } from '../disco/Righe';
import { data } from '../disco/testi';
import { peso } from '../misure';
import type { Voce } from './elenco';
import { Livello } from './Livello';
import { seSiToglie } from './testi';

/** Cos'è, chi l'ha creata, quanto pesa, quando è cambiata, cosa succede se si toglie e se si recupera. `dentro`: sta sotto la sua riga, che dice già nome e peso. */
export const SchedaVoce = ({ voce: v, dentro }: { voce: Voce; dentro?: boolean }) => (
  <div className="grid gap-2.5">
    {!dentro && <div>
      <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{v.nome}</bdi></h3>
      <p className="text-tenue tabular-nums">{peso(v.peso)}</p>
    </div>}
    <Livello quale={v.livello} />
    <Righe
      stretta={!dentro}
      righe={[
        ...(v.cosa ? [['Cos’è', v.cosa] as [string, string]] : []),
        ['Creato da', v.chi],
        ...seSiToglie(v),
        ['Modificato', data(v.modificata)],
        ['Dove si trova', v.via],
      ]}
    />
  </div>
);
