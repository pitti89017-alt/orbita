import { useEffect, useState } from 'react';
import { Icona } from '../icone';
import * as motore from '../motore';
import { percheNo } from '../pulizia/testi';

/** Il tasto per la voce che si sta guardando, o perché non c'è. `no` manca finché il motore non ha risposto: intanto non si promette niente. */
export const TastoElimina = ({ no, vai }: { no: motore.Salto | null | undefined; vai: () => void }) =>
  no === undefined ? null
    : no ? <p className="flex min-h-[34px] items-center gap-2 text-[13px] leading-[1.36] text-tenue"><Icona nome="lucchettoPieno" className="size-[18px]" /><span className="max-w-[30ch]">{percheNo(no)}</span></p>
    : <button type="button" className="bottone" onClick={vai}>Elimina…</button>;

/** `analisi` è quando è stata fatta: i numeri delle voci valgono solo per lei. */
export function Elimina({ id, analisi, vai }: { id: number; analisi: number; vai: () => void }) {
  const [no, setNo] = useState<motore.Salto | null>();
  useEffect(() => {
    let vale = true;
    setNo(undefined);
    motore.eliminabile(analisi, id).then(x => vale && setNo(x), () => {});
    return () => void (vale = false);
  }, [id, analisi]);
  return <TastoElimina no={no} vai={vai} />;
}
