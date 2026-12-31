import { useEffect, useRef, useState } from 'react';
import * as motore from '../motore';

const NIENTE: ReadonlySet<number> = new Set();
type Scelta = { elenco: number; id: number };

/** La scheda dell'app aperta: cosa c'è, cosa è spuntato, e com'è andata la rimozione. */
export function useScheda(elenco: number | undefined) {
  const [scelta, setScelta] = useState<Scelta | null>(null);
  const [scheda, setScheda] = useState<motore.Scheda | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const [avviato, setAvviato] = useState(false);
  const [rimasta, setRimasta] = useState<motore.Rimasta | null>(null);
  // I numeri delle app valgono solo per il loro elenco.
  const aperta = scelta && scelta.elenco === elenco ? scelta.id : null;
  // Lo stesso numero in un elenco nuovo è un'altra app: si tiene la scelta, non il numero.
  const questa = aperta === null ? null : scelta;
  const adesso = useRef(questa);
  adesso.current = questa;

  useEffect(() => {
    setScheda(null);
    setErrore(null);
    setScelti(NIENTE);
    setAvviato(false);
    setRimasta(null);
    if (elenco === undefined || aperta === null) return;
    let vale = true;
    motore.appScheda(elenco, aperta).then(
      s => {
        if (!vale) return;
        setScheda(s);
        setScelti(new Set(s.voci.filter(v => v.proposto).map(v => v.n)));
      },
      e => vale && setErrore(String(e)),
    );
    return () => void (vale = false);
  }, [elenco, aperta]);

  /** Chiede qualcosa dell'app aperta: se intanto se n'è aperta un'altra, la risposta non vale. */
  const chiedi = <T,>(cosa: (elenco: number, id: number) => Promise<T>, poi: (r: T) => void) => {
    if (elenco === undefined || aperta === null) return;
    setErrore(null);
    cosa(elenco, aperta).then(
      r => adesso.current === questa && poi(r),
      e => adesso.current === questa && setErrore(String(e)),
    );
  };

  return {
    aperta,
    scheda,
    errore,
    scelti,
    avviato,
    rimasta,
    apri: (id: number) => setScelta(s => (elenco === undefined || (s?.elenco === elenco && s.id === id) ? null : { elenco, id })),
    scegli: (n: number, si: boolean) => setScelti(s => {
      const nuovi = new Set(s);
      si ? nuovi.add(n) : nuovi.delete(n);
      return nuovi;
    }),
    mostra: () => chiedi(motore.appMostra, () => {}),
    rimuovi: () => chiedi(motore.appRimozione, () => setAvviato(true)),
    controlla: () => chiedi(motore.appControlla, r => {
      setRimasta(r);
      // Di quello che resta si spunta quello che si proponeva prima.
      if (r.rimossa) setScelti(new Set(scheda?.voci.filter(v => v.proposto && r.restano.includes(v.n)).map(v => v.n)));
    }),
  };
}
