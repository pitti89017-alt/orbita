import { useCallback, useEffect, useMemo, useState } from 'react';
import * as motore from '../motore';
import { daTogliere, inBlocco, type Scelti, somma, unite, type Voce } from './elenco';

const NIENTE: Scelti = new Set();
type Letto = { analisi: number; incompleta: boolean; voci: Voce[] };

/** Cosa si può togliere secondo l'ultima analisi, e cosa è stato scelto. Sta fuori dalle pagine: cambiando pagina le scelte restano. */
export function usePulizia(analisi: motore.Analisi | null) {
  const [letto, setLetto] = useState<Letto | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const [giro, setGiro] = useState(0);

  // I numeri delle voci valgono solo per la loro analisi: quando ne arriva un'altra non resta scelto niente.
  useEffect(() => {
    setLetto(null);
    setErrore(null);
    setScelti(NIENTE);
    if (!analisi) return;
    let vale = true;
    motore.pulizia().then(
      p => vale && p && setLetto({ analisi: p.analisi, incompleta: p.incompleta, voci: unite(p) }),
      e => vale && setErrore(String(e)),
    );
    return () => void (vale = false);
  }, [analisi, giro]);

  const voci = letto?.voci;
  const conviene = useMemo(() => somma(daTogliere(voci ?? [])), [voci]);
  const trova = useMemo(() => new Map(voci?.map(v => [v.id, v])), [voci]);
  return {
    letto,
    errore,
    conviene,
    trova,
    scelti,
    riprova: useCallback(() => setGiro(g => g + 1), []),
    scegli: useCallback((id: number, si: boolean) => setScelti(s => {
      const nuovi = new Set(s);
      si ? nuovi.add(id) : nuovi.delete(id);
      return nuovi;
    }), []),
    scegliInsieme: useCallback((mostrate: Voce[], si: boolean) => setScelti(s => inBlocco(s, mostrate, si)), []),
    deseleziona: useCallback(() => setScelti(NIENTE), []),
  };
}
export type StatoPulizia = ReturnType<typeof usePulizia>;
