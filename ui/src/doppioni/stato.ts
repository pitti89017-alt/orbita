import { useCallback, useEffect, useRef, useState } from 'react';
import * as motore from '../motore';
import { type Elenco, unite } from './elenco';

const NIENTE: ReadonlySet<number> = new Set();
export type Corsa = motore.Letti & { pausa: boolean };

/** I doppioni dell'ultima ricerca. Cercare costa, perché si leggono i file: parte solo quando lo si chiede. */
export function useDoppioni(aperta: boolean) {
  /** `undefined`: non ancora chiesto. `null`: non si è mai cercato. */
  const [letto, setLetto] = useState<Elenco | null | undefined>(undefined);
  const [corsa, setCorsa] = useState<Corsa | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const cercando = useRef(false);

  const arriva = useCallback((l: motore.ElencoDoppioni | null) => {
    setLetto(l && unite(l));
    // I numeri delle copie valgono solo per la loro ricerca.
    setScelti(NIENTE);
  }, []);
  /** Senza rileggere il contenuto dei file: toglie dall'elenco quello che non c'è più. */
  const aggiorna = useCallback(() => {
    motore.doppioniElenco().then(l => {
      // Un errore di prima non copre più quello che c'è.
      setErrore(null);
      arriva(l);
    }, e => setErrore(String(e)));
  }, [arriva]);
  // La ricerca continua anche se intanto si guarda un'altra pagina.
  useEffect(() => {
    if (aperta && !cercando.current) aggiorna();
  }, [aperta, aggiorna]);

  const cerca = useCallback(async () => {
    if (cercando.current) return;
    cercando.current = true;
    setErrore(null);
    setCorsa({ letti: 0, daLeggere: 0, pausa: false });
    try {
      const l = await motore.doppioniCerca(a => setCorsa(c => c && { ...c, ...a }));
      // Senza un'analisi non torna niente: la pagina chiede di farla.
      if (l) arriva(l);
    } catch (e) {
      setErrore(String(e));
    } finally {
      cercando.current = false;
      setCorsa(null);
    }
  }, [arriva]);

  return {
    letto,
    corsa,
    errore,
    scelti,
    scegli: useCallback((id: number, si: boolean) => setScelti(s => {
      const nuovi = new Set(s);
      si ? nuovi.add(id) : nuovi.delete(id);
      return nuovi;
    }), []),
    scegliTutte: useCallback((ids: number[]) => setScelti(new Set(ids)), []),
    deseleziona: useCallback(() => setScelti(NIENTE), []),
    cerca: (): void => void cerca(),
    aggiorna,
    pausa: () => {
      if (!corsa) return;
      void motore.pausa(!corsa.pausa);
      setCorsa(c => c && { ...c, pausa: !corsa.pausa });
    },
    annulla: (): void => void motore.annulla(),
  };
}
export type StatoDoppioni = ReturnType<typeof useDoppioni>;
