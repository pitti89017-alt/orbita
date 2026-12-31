import { type ReactNode, useEffect, useRef, useState } from 'react';
import { nomeVisibile } from '../disco/testi';
import * as motore from '../motore';
import { Interruttore, Testata, Vuota } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import { cambiaVoce, chiE, sottotitolo, type StatoAllAvvio } from './avvio';

type Props = { avvio: StatoAllAvvio; prova: Prova; /** La scelta tra le parti della pagina. */ parti?: ReactNode; /** Qualcosa è cambiato: il Registro ha una riga in più. */ cambiato?: () => void };

const CHI = { tua: 'Solo per te', 'di-tutti': 'Per tutti gli utenti', sistema: 'Servizio di sistema' };

/** Quello che parte da solo. Sul Mac le voci di chi usa il computer si spengono da qui; il resto dalle Impostazioni. */
export function AllAvvio({ avvio: { letto, errore, rileggi }, prova, parti, cambiato }: Props) {
  const [detto, setDetto] = useState('');
  const [guasto, setGuasto] = useState<string | null>(null);
  const [inCorso, setInCorso] = useState(false);
  /** Lo stesso, ma vale subito: due clic di fila fanno una richiesta sola. */
  const occupato = useRef(false);
  useEffect(() => setDetto(''), [prova.accesa]);

  if (errore || !letto) {
    return (
      <>
        <Testata titolo="App">{parti}</Testata>
        {errore ? <Vuota titolo="L’elenco non è riuscito." testo={errore}><button type="button" className="bottone" onClick={() => void rileggi()}>Riprova</button></Vuota>
          : <Vuota titolo="Guardo cosa parte da solo." testo=""><progress aria-label="Elenco in preparazione" className="sottile" /></Vuota>}
      </>
    );
  }

  const mac = letto.sistema !== 'windows';
  const cambia = async (v: motore.VoceAvvio, accesa: boolean) => {
    if (occupato.current) return;
    occupato.current = true;
    setGuasto(null);
    setInCorso(true);
    try {
      setDetto(await cambiaVoce(v, letto.elenco, accesa, prova.accesa));
    } catch (e) {
      setDetto('');
      setGuasto(String(e));
    }
    // Si mostra com'è adesso, non com'era quando si è premuto. E il Registro può avere una riga in più.
    if (!prova.accesa) {
      cambiato?.();
      await rileggi();
    }
    occupato.current = false;
    setInCorso(false);
  };
  const apri = () => {
    setGuasto(null);
    motore.avvioImpostazioni().catch(e => setGuasto(String(e)));
  };
  return (
    <>
      <Testata titolo="App" sotto={sottotitolo(letto.voci, letto.sistema)}>{parti}</Testata>
      <p role="status" className={detto ? 'mx-6 mb-2' : 'sr-only'}>{detto}</p>
      {guasto && <p role="alert" className="mx-6 mb-2 text-attento">{guasto}</p>}
      {letto.voci.length ? (
        // Senza interruttori dentro, l'elenco si scorre da tastiera solo se può avere il fuoco.
        <ul className="righe flex-1" tabIndex={letto.voci.some(v => v.spegnibile) ? -1 : 0} aria-label="Voci all’avvio">
          {letto.voci.map(v => (
            <li key={`${v.da} ${v.etichetta} ${v.dove}`} className="mx-6 flex items-center gap-3 border-b border-riga last:border-b-0">
              <span className="grid min-h-[56px] min-w-0 flex-1 content-center py-1.5 leading-[1.36]" title={v.dove ? nomeVisibile(v.dove) : undefined}>
                <bdi className="truncate">{nomeVisibile(v.nome)}</bdi>
                <span className="text-[13px] text-tenue [overflow-wrap:anywhere]">
                  {CHI[v.da]}
                  {v.nome !== v.etichetta && <> <bdi>({nomeVisibile(v.etichetta)})</bdi></>}
                  {mac && !v.spegnibile && '. Da qui non si cambia.'}
                </span>
              </span>
              {mac && (
                // Su Windows lo stato non si sa: la colonna non c'è.
                <span className="flex w-[108px] flex-none justify-end">
                  {v.spegnibile && v.accesa !== null ? (
                    <button type="button" role="switch" aria-checked={v.accesa} aria-label={`${chiE(v)} all’avvio`} aria-disabled={inCorso || undefined} onClick={() => void cambia(v, !v.accesa)} className="interruttore w-full">
                      <i /><span aria-hidden="true">{v.accesa ? 'Accesa' : 'Spenta'}</span>
                    </button>
                  ) : <span className="pr-2 text-right text-tenue">{v.accesa === null ? 'Stato non noto' : v.accesa ? 'Accesa' : 'Spenta'}</span>}
                </span>
              )}
            </li>
          ))}
        </ul>
      ) : (
        <Vuota titolo="Nessuna voce" testo={mac ? 'Nelle cartelle di avvio non c’è niente di altri. Qualche app può comunque aprirsi da sola: si vede in Elementi login.' : 'Nelle chiavi e nelle cartelle di avvio non c’è niente.'} />
      )}
      <div className="azioni">
        <p className="flex-1 basis-[240px] text-tenue">{mac ? 'Mancano quelle aggiunte in altri modi, e quello che spegni in Elementi login qui può risultare acceso. Spegnere vale dal prossimo accesso.' : 'Non ci sono tutte, e alcune possono essere già spente: si vede e si cambia nelle Impostazioni.'}</p>
        {mac && <Interruttore prova={prova} />}
        <button type="button" className="bottone" onClick={apri}>{mac ? 'Apri Elementi login' : 'Apri Avvio nelle Impostazioni'}</button>
      </div>
    </>
  );
}
