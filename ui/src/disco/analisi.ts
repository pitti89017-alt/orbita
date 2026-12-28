import { useCallback, useEffect, useRef, useState } from 'react';
import * as motore from '../motore';

export type Corsa = { avanza: motore.Avanzamento | null; pausa: boolean };
export type Esito = 'annullata' | { errore: string } | null;

/** L'analisi in corso e l'ultima finita. Sta fuori dalle pagine: cambiando pagina l'analisi va avanti. */
export function useAnalisi() {
  const [situazione, setSituazione] = useState<motore.Situazione | null>(null);
  const [corsa, setCorsa] = useState<Corsa | null>(null);
  const [esito, setEsito] = useState<Esito>(null);
  const ferma = useRef(false);

  const rileggi = useCallback(async () => {
    try {
      setSituazione(await motore.situazione());
      setEsito(null);
    } catch (e) {
      setEsito({ errore: String(e) });
    }
  }, []);
  useEffect(() => void rileggi(), [rileggi]);

  const analizza = useCallback(async () => {
    ferma.current = false;
    setEsito(null);
    setCorsa({ avanza: null, pausa: false });
    try {
      const fatta = await motore.analizzaDisco(avanza => setCorsa(c => c && { ...c, avanza }));
      if (fatta) await rileggi();
      else setEsito('annullata');
    } catch (e) {
      setEsito({ errore: String(e) });
    } finally {
      setCorsa(null);
    }
  }, [rileggi]);

  const pausa = useCallback(() => {
    ferma.current = !ferma.current;
    setCorsa(c => c && { ...c, pausa: ferma.current });
    void motore.pausa(ferma.current);
  }, []);

  return { situazione, corsa, esito, rileggi, analizza, pausa, annulla: motore.annulla };
}
export type StatoAnalisi = ReturnType<typeof useAnalisi>;
