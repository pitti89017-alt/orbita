import { Icona } from '../icone';
import type { Livello as Quale } from '../motore';
import { LIVELLI } from './testi';

/** Quanto è tranquillo togliere una voce: con un disegno e una parola, non solo con il colore. */
export const Livello = ({ quale }: { quale: Quale }) => {
  const { nome, icona, colore } = LIVELLI[quale];
  return <p className="flex items-center gap-1.5"><Icona nome={icona} className={`size-4 ${colore}`} />{nome}</p>;
};
