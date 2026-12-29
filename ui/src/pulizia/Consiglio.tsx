import { Icona } from '../icone';
import type { Voce } from './elenco';
import { consiglio } from './testi';

/** Cosa conviene farne secondo Orbita, e perché. */
export const Consiglio = ({ voce }: { voce: Voce }) => {
  const c = consiglio(voce);
  return (
    <div className="rounded-xl bg-passa px-3 py-2.5">
      <p className="flex items-center gap-1.5 font-medium"><Icona nome={c.icona} className={`size-4 ${c.colore}`} />{c.nome}</p>
      <p className="mt-0.5 text-tenue">{c.perche}</p>
    </div>
  );
};
