import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import * as motore from '../motore';
import { ordina, unisci } from './elenco';

const NESSUNA: ReadonlyMap<number, motore.Pesata> = new Map();

/**
 * Le app si cercano la prima volta che si apre la pagina. Se intanto il disco è cambiato (`quando`), o un'app se n'è andata
 * con il suo programma, si cercano di nuovo alla prossima apertura: non mentre la si guarda.
 */
export function useInstallate(aperta: boolean, quando: number | undefined) {
  const [serve, setServe] = useState(false);
  const vecchio = useRef(false);
  useEffect(() => void (vecchio.current = true), [quando]);
  useEffect(() => {
    if (!aperta) return;
    setServe(true);
    if (vecchio.current) setGiro(g => g + 1);
    vecchio.current = false;
  }, [aperta]);
  const [letto, setLetto] = useState<motore.ElencoApp | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [pesate, setPesate] = useState(NESSUNA);
  const [pesando, setPesando] = useState(false);
  const [giro, setGiro] = useState(0);

  useEffect(() => {
    if (!serve) return;
    let vale = true;
    setErrore(null);
    void (async () => {
      let elenco: motore.ElencoApp;
      try {
        elenco = await motore.appElenco();
      } catch (e) {
        if (vale) setErrore(String(e));
        return;
      }
      if (!vale) return;
      setLetto(elenco);
      setPesate(NESSUNA);
      setPesando(true);
      // Se il conto si ferma, le app si vedono lo stesso: senza peso.
      await motore.appPesa(elenco.elenco, p => vale && setPesate(m => new Map(m).set(p.id, p))).catch(() => {});
      if (vale) setPesando(false);
    })();
    return () => void (vale = false);
  }, [serve, giro]);

  return {
    letto,
    errore,
    righe: useMemo(() => ordina(unisci(letto?.app ?? [], pesate), pesando), [letto, pesate, pesando]),
    pesate: pesate.size,
    pesando,
    rileggi: useCallback(() => setGiro(g => g + 1), []),
    scaduto: useCallback((): void => {
      vecchio.current = true;
    }, []),
  };
}
export type StatoInstallate = ReturnType<typeof useInstallate>;
