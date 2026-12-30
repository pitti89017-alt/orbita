import { useEffect, useRef } from 'react';
import type { Analisi, VoceVista } from '../motore';
import type { Voce } from '../pulizia/elenco';
import { Conto } from './Conto';
import { Scheda } from './Scheda';
import { nomeVoce } from './testi';

/** Tutti i numeri di quello che si sta guardando: per il disco il conto riga per riga, per una cartella la sua scheda. */
export function Dettagli({ voce, di, pulizia, analisi, sistema, permesso, chiudi }: { voce: VoceVista | null; di: number; pulizia?: Voce; analisi: Analisi; sistema: string; permesso: (() => void) | null; chiudi: () => void }) {
  const foglio = useRef<HTMLDialogElement>(null);
  useEffect(() => foglio.current?.showModal(), []);
  return (
    <dialog ref={foglio} onClose={chiudi} aria-labelledby="dettagli" className="foglio overflow-y-auto">
      <h2 id="dettagli" className="titolo [overflow-wrap:anywhere]">{voce ? <bdi>{nomeVoce(voce, sistema)}</bdi> : 'Dove va lo spazio'}</h2>
      {voce ? <Scheda voce={voce} di={di} pulizia={pulizia} analisi={analisi} sistema={sistema} /> : <Conto analisi={analisi} sistema={sistema} permesso={permesso} />}
      <form method="dialog" className="mt-2 flex justify-end"><button className="bottone" autoFocus>Chiudi</button></form>
    </dialog>
  );
}
