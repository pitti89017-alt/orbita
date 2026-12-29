import { useEffect, useRef, useState } from 'react';
import { Icona } from '../icone';
import * as motore from '../motore';
import { racconto, voceNav } from './testi';

/** La versione, in fondo alla barra. Aprendola si vede come vanno gli aggiornamenti. */
export function Aggiornamenti() {
  const [stato, setStato] = useState<motore.Aggiornamenti | null>(null);
  const [aperto, setAperto] = useState(false);
  useEffect(() => void motore.seguiAggiornamenti(setStato).catch(() => {}), []);
  if (!stato) return null;
  const { testo, luce } = voceNav(stato);
  return (
    <>
      <button
        type="button"
        title={testo}
        aria-haspopup="dialog"
        onClick={() => setAperto(true)}
        className={`-mx-2.5 mt-2 flex h-[30px] items-center gap-2 rounded-[8px] px-2.5 text-[13px] whitespace-nowrap hover:text-testo max-[999px]:mx-0 max-[999px]:h-[38px] max-[999px]:w-full max-[999px]:justify-center max-[999px]:px-0 ${luce ? 'text-luce-testo' : 'text-tenue'}`}
      >
        <Icona nome="aggiorna" className={`size-[18px] min-[1000px]:size-[15px] ${luce ? '' : 'min-[1000px]:hidden'}`} />
        <span className="max-[999px]:sr-only">{testo}</span>
      </button>
      {/* Chi ascolta lo viene a sapere anche senza passarci sopra. */}
      <span role="status" className="sr-only">{luce ? racconto(stato) : ''}</span>
      {aperto && <Foglio stato={stato} chiudi={() => setAperto(false)} />}
    </>
  );
}

function Foglio({ stato, chiudi }: { stato: motore.Aggiornamenti; chiudi: () => void }) {
  const foglio = useRef<HTMLDialogElement>(null);
  const [errore, setErrore] = useState<string | null>(null);
  useEffect(() => {
    foglio.current?.showModal();
    foglio.current?.querySelector('h2')?.focus();
  }, []);
  // Un pulsante che lascia il posto a un altro si porta via il fuoco: chi usa la tastiera riparte dal titolo.
  useEffect(() => {
    if (!foglio.current?.contains(document.activeElement)) foglio.current?.querySelector('h2')?.focus();
  }, [stato.passo.fa]);
  const prova = (cosa: Promise<void>) => {
    setErrore(null);
    cosa.catch(e => setErrore(String(e)));
  };
  return (
    <dialog ref={foglio} onClose={chiudi} aria-labelledby="aggiornamenti" className="foglio overflow-y-auto">
      <Dentro
        stato={stato}
        errore={errore}
        daSola={si => prova(motore.aggiornaDaSola(si))}
        cerca={voluta => prova(motore.cercaAggiornamenti(voluta))}
        adesso={() => prova(motore.aggiornaAdesso())}
      />
    </dialog>
  );
}

type Props = { stato: motore.Aggiornamenti; errore: string | null; daSola: (si: boolean) => void; cerca: (voluta: boolean) => void; adesso: () => void };
export function Dentro({ stato, errore, daSola, cerca, adesso }: Props) {
  const { passo } = stato;
  const { fa } = passo;
  const occupata = fa === 'cerca' || fa === 'scarica';
  return (
    <>
      <h2 id="aggiornamenti" tabIndex={-1} className="titolo outline-none">Orbita {stato.versione}</h2>
      <p role="status">{racconto(stato)}</p>
      {fa !== 'assente' && (
        <>
          <button type="button" role="switch" aria-checked={stato.daSola} onClick={() => daSola(!stato.daSola)} className="interruttore -ml-2 self-start"><i />Aggiorna Orbita da sola</button>
          <p className="text-[13px] text-tenue">
            Si collega a GitHub, dove sono pubblicate le versioni. È l’unica volta che Orbita usa Internet: non manda niente di quello che c’è sul computer. Come ogni sito, GitHub vede l’indirizzo da cui ti colleghi.
          </p>
        </>
      )}
      {errore && <p role="alert">{errore}</p>}
      <div className="mt-2 flex flex-none flex-wrap items-center justify-end gap-2">
        <form method="dialog"><button className="bottone">Chiudi</button></form>
        {/* Le chiavi: chi preme due volte «Controlla adesso» non deve ritrovarsi a premere «Riavvia». */}
        {fa === 'pronta' ? <button key="riavvia" type="button" className="bottone-primo" onClick={adesso}>Riavvia e aggiorna</button>
          : fa === 'trovata' ? <button key="scarica" type="button" className="bottone-primo" onClick={() => cerca(true)}>Scarica la {passo.nuova}</button>
          : fa === 'non-riuscito' && passo.perche === 'smesso' ? <button key="riprova" type="button" className="bottone" onClick={() => cerca(true)}>Riprova</button>
          : fa !== 'assente' && <button key="controlla" type="button" className="bottone" aria-disabled={occupata} onClick={() => occupata || cerca(false)}>Controlla adesso</button>}
      </div>
    </>
  );
}
