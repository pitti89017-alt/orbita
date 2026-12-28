import { useEffect, useRef } from 'react';
import type { Analisi, VoceVista } from '../motore';
import { Conto } from './Conto';
import { Scheda } from './Scheda';
import { nomeVoce } from './testi';

/** Tutti i numeri di quello che si sta guardando: per il disco il conto riga per riga, per una cartella la sua scheda. */
export function Dettagli({ voce, analisi, sistema, permesso, chiudi }: { voce: VoceVista | null; analisi: Analisi; sistema: string; permesso: (() => void) | null; chiudi: () => void }) {
  const foglio = useRef<HTMLDialogElement>(null);
  useEffect(() => foglio.current?.showModal(), []);
  return (
    <dialog ref={foglio} onClose={chiudi} aria-labelledby="dettagli" className="foglio overflow-y-auto">
      <h2 id="dettagli" className="text-2xl leading-[1.18] font-[450] tracking-[-0.035em] [overflow-wrap:anywhere]">{voce ? <bdi>{nomeVoce(voce, sistema)}</bdi> : 'Dove va lo spazio'}</h2>
      {voce ? <Scheda voce={voce} analisi={analisi} sistema={sistema} /> : <Conto analisi={analisi} sistema={sistema} permesso={permesso} />}
      <form method="dialog" className="mt-2 flex justify-end"><button className="bottone" autoFocus>Chiudi</button></form>
    </dialog>
  );
}
