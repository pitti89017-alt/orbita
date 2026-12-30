import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import * as motore from '../motore';
import { diFretta } from '../pulizia/clic';
import { Titolo } from '../pulizia/Mucchio';
import { Chiedo, Finito, Lavoro } from './Conferma';

/** Dopo quanto si può smettere di guardare. Di solito ci mette pochi secondi. */
const PAZIENZA = 20_000;

type Passo = { passo: 'chiedo' } | { passo: 'lavoro' } | { passo: 'finito'; andata: motore.Andata; ora: motore.Situazione | null } | { passo: 'errore'; errore: string };
type Props = { riga: motore.RigaStrumento; lettura: number; prova: boolean; /** `usata`: quella lettura non vale più, va rifatta. */ chiudi: (usata: boolean) => void; /** Ha finito, ma chi guardava aveva già chiuso. */ finita: () => void };

/** Dalla domanda al riepilogo, per una cosa sola. Mentre lo strumento lavora non si interrompe; se ci mette troppo si può chiudere, e lui va avanti. */
export function Foglio({ riga, lettura, prova, chiudi, finita }: Props) {
  const foglio = useRef<HTMLDialogElement>(null);
  const no = useRef<HTMLButtonElement>(null);
  const usata = useRef(false);
  const visti = useRef(0);
  const lasciata = useRef(false);
  const [lento, setLento] = useState(false);
  const [p, setPasso] = useState<Passo>({ passo: 'chiedo' });
  const via = () => foglio.current?.close();

  const togli = async () => {
    usata.current = true;
    setPasso({ passo: 'lavoro' });
    const sveglia = setTimeout(() => setLento(true), PAZIENZA);
    try {
      const andata = await motore.usaStrumento(lettura, riga.id);
      setPasso({ passo: 'finito', andata, ora: await motore.situazione().catch(() => null) });
    } catch (e) {
      setPasso({ passo: 'errore', errore: String(e) });
    } finally {
      clearTimeout(sveglia);
      if (lasciata.current) finita();
    }
  };
  useEffect(() => foglio.current?.showModal(), []);
  useLayoutEffect(() => { visti.current = performance.now(); }, [p.passo]);
  // Prima di togliere per sempre il fuoco va sul no; poi sul titolo, che dice cosa è cambiato.
  useEffect(() => (p.passo === 'chiedo' ? no.current : foglio.current?.querySelector('h2'))?.focus(), [p.passo]);

  const chiuso = () => {
    // Il browser può chiuderlo lo stesso: finché si lavora si riapre.
    if (p.passo === 'lavoro' && !lento) return foglio.current?.showModal();
    lasciata.current = p.passo === 'lavoro';
    chiudi(usata.current);
  };
  const fatto = <button type="button" className="bottone" onClick={via}>{p.passo === 'finito' && p.andata.esito === 'tolta' ? 'Fatto' : 'Chiudi'}</button>;
  return (
    <dialog ref={foglio} aria-labelledby="foglio" className="foglio" onClose={chiuso} onCancel={e => p.passo === 'lavoro' && !lento && e.preventDefault()}>
      {p.passo === 'chiedo' ? <Chiedo riga={riga} prova={prova} no={no} annulla={via} vai={e => { if (!diFretta(e.detail, performance.now() - visti.current)) void togli(); }} />
        : p.passo === 'lavoro' ? <Lavoro riga={riga} lento={lento}>{fatto}</Lavoro>
        : p.passo === 'finito' ? <Finito riga={riga} andata={p.andata} ora={p.ora}>{fatto}</Finito>
        : <><Titolo>Orbita non ha tolto niente</Titolo><p>{p.errore}</p><div className="mt-2 flex justify-end">{fatto}</div></>}
    </dialog>
  );
}
