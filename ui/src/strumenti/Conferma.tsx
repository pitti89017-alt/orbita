import type { MouseEvent, ReactNode, Ref } from 'react';
import type { Andata, RigaStrumento } from '../motore';
import { Titolo } from '../pulizia/Mucchio';
import { Sale } from '../pulizia/Riepilogo';
import { nomeRiga } from './righe';
import { andata as racconta, domanda, quantoPesa } from './testi';

const Tasti = ({ children }: { children: ReactNode }) => <div className="mt-2 flex flex-none flex-wrap items-center justify-end gap-2">{children}</div>;

/** La cosa di cui si parla, con quanto pesa. */
const Questa = ({ riga: r }: { riga: RigaStrumento }) => (
  <div className="flex gap-3 rounded-xl bg-passa px-3.5 py-3">
    <bdi className="line-clamp-3 min-w-0 flex-1 [overflow-wrap:anywhere]">{nomeRiga(r)}</bdi>
    {r.peso !== null && <span className="text-tenue tabular-nums">{quantoPesa(r)}</span>}
  </div>
);

/** Per sempre: la sua conferma, con cosa si perde. Con `prova` si guarda soltanto. */
export function Chiedo({ riga, prova, no, annulla, vai }: { riga: RigaStrumento; prova: boolean; no: Ref<HTMLButtonElement>; annulla: () => void; vai: (e: MouseEvent) => void }) {
  const d = domanda(riga);
  return (
    <>
      <Titolo>{prova ? d.prova : d.titolo}</Titolo>
      <p id="foglio-testo">{d.testo}</p>
      <Questa riga={riga} />
      <Tasti>
        {prova && <p className="flex-1 basis-[200px] text-tenue">Modalità prova: Orbita non tocca nulla.</p>}
        <button type="button" ref={no} className="bottone" aria-describedby="foglio foglio-testo" onClick={annulla}>{prova ? 'Chiudi' : 'Annulla'}</button>
        {!prova && <button type="button" className="bottone-rosso" onClick={vai}>{d.tasto}</button>}
      </Tasti>
    </>
  );
}

/** `lento`: ci mette più del solito, e si può smettere di guardare. */
export function Lavoro({ riga, lento, children }: { riga: RigaStrumento; lento: boolean; children: ReactNode }) {
  const d = domanda(riga);
  return (
    <>
      <Titolo>{d.faccio}</Titolo>
      <progress aria-label={d.faccio} className="sottile" />
      <p role="status" className="text-tenue">{lento ? d.lento : d.intanto}</p>
      {lento && <Tasti>{children}</Tasti>}
    </>
  );
}

export function Finito({ riga, andata, ora, children }: { riga: RigaStrumento; andata: Andata; ora: { sistema: string; liberi: number; capienza: number } | null; children?: ReactNode }) {
  const r = racconta(riga, andata, ora);
  return (
    <>
      <Titolo>{r.liberato ? <><span className="sr-only">{r.titolo}</span><span aria-hidden="true">Hai liberato <Sale byte={r.liberato} />.</span></> : r.titolo}</Titolo>
      {r.testo && <p className="[overflow-wrap:anywhere]">{r.testo}</p>}
      <Tasti>{children}</Tasti>
    </>
  );
}
