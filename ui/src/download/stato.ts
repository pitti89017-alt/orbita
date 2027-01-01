import { useCallback, useEffect, useState } from 'react';
import * as motore from '../motore';
import { unite, type Voce } from './elenco';

const NIENTE: ReadonlySet<number> = new Set();
type Letto = Omit<motore.ElencoDownload, 'voci'> & { voci: Voce[] };

/** La cartella Download si rilegge a ogni apertura della pagina: cambia spesso, e da fuori. */
export function useDownload(aperta: boolean) {
  const [letto, setLetto] = useState<Letto | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const [giro, setGiro] = useState(0);

  useEffect(() => {
    if (!aperta) return;
    let vale = true;
    setErrore(null);
    motore.download().then(
      l => {
        // Senza risposta ne è stata chiesta un'altra: arriverà quella.
        if (!vale || !l) return;
        setLetto({ ...l, voci: unite(l.voci) });
        // I numeri delle voci valgono solo per il loro elenco.
        setScelti(NIENTE);
      },
      e => vale && setErrore(String(e)),
    );
    return () => void (vale = false);
  }, [aperta, giro]);

  return {
    letto,
    errore,
    scelti,
    scegli: useCallback((id: number, si: boolean) => setScelti(s => {
      const nuovi = new Set(s);
      si ? nuovi.add(id) : nuovi.delete(id);
      return nuovi;
    }), []),
    deseleziona: useCallback(() => setScelti(NIENTE), []),
    rileggi: useCallback(() => setGiro(g => g + 1), []),
  };
}
export type StatoDownload = ReturnType<typeof useDownload>;
