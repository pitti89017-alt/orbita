import { Icona } from '../icone';
import type { Consiglio as Cosa } from '../motore';
import type { Voce } from './elenco';
import { consiglio, COSE } from './testi';

/** Cosa conviene farne, e perché. `detto`: se le parole di sempre non vanno bene. */
export const Riquadro = ({ cosa, perche, detto }: { cosa: Cosa['cosa']; perche: string; detto?: string }) => {
  const c = COSE[cosa];
  return (
    <div className="rounded-xl bg-passa px-3 py-2.5">
      <p className="flex items-center gap-1.5 font-medium"><Icona nome={c.icona} className={`size-4 ${c.colore}`} />{detto ?? c.nome}</p>
      <p className="mt-0.5 text-tenue">{perche}</p>
    </div>
  );
};

/** Lo stesso, per una voce dell'elenco: lo decide il motore. */
export const Consiglio = ({ voce }: { voce: Voce }) => <Riquadro cosa={voce.consiglio.cosa} perche={consiglio(voce).perche} />;
