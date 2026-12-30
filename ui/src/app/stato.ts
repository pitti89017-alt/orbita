import { useCallback, useEffect, useMemo, useState } from 'react';
import * as motore from '../motore';
import { ordina, unisci } from './elenco';

const NESSUNA: ReadonlyMap<number, motore.Pesata> = new Map();

/** Le app si cercano la prima volta che si apre la pagina, e di nuovo quando il disco è cambiato (`quando`). */
export function useInstallate(aperta: boolean, quando: number | undefined) {
  const [serve, setServe] = useState(false);
  useEffect(() => {
    if (aperta) setServe(true);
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
  }, [serve, giro, quando]);

  return {
    letto,
    errore,
    righe: useMemo(() => ordina(unisci(letto?.app ?? [], pesate), pesando), [letto, pesate, pesando]),
    pesate: pesate.size,
    pesando,
    rileggi: useCallback(() => setGiro(g => g + 1), []),
  };
}
export type StatoInstallate = ReturnType<typeof useInstallate>;
