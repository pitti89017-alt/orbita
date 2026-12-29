import { useCallback, useEffect, useMemo, useState } from 'react';
import * as motore from '../motore';
import { daTogliere, inBlocco, type Scelti, somma, unite, type Voce } from './elenco';

const NIENTE: Scelti = new Set();

/** Un elenco preso da un'analisi, e cosa ne è stato scelto. Sta fuori dalle pagine: cambiando pagina le scelte restano. `leggi` manca finché non serve. */
export function useElenco<L extends { voci: { id: number }[] }>(analisi: motore.Analisi | null, leggi: (() => Promise<L | null>) | null) {
  type V = L['voci'][number];
  const [letto, setLetto] = useState<L | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const [giro, setGiro] = useState(0);

  // I numeri delle voci valgono solo per la loro analisi: quando ne arriva un'altra non resta scelto niente.
  useEffect(() => {
    setLetto(null);
    setErrore(null);
    setScelti(NIENTE);
    if (!analisi || !leggi) return;
    let vale = true;
    leggi().then(
      l => vale && l && setLetto(l),
      e => vale && setErrore(String(e)),
    );
    return () => void (vale = false);
  }, [analisi, leggi, giro]);

  const voci = letto?.voci as V[] | undefined;
  return {
    letto,
    errore,
    scelti,
    setScelti,
    trova: useMemo(() => new Map(voci?.map(v => [v.id, v])), [voci]),
    riprova: useCallback(() => setGiro(g => g + 1), []),
    scegli: useCallback((id: number, si: boolean) => setScelti(s => {
      const nuovi = new Set(s);
      si ? nuovi.add(id) : nuovi.delete(id);
      return nuovi;
    }), []),
    deseleziona: useCallback(() => setScelti(NIENTE), []),
  };
}

type Letto = { analisi: number; incompleta: boolean; voci: Voce[] };
const leggi = async (): Promise<Letto | null> => {
  const p = await motore.pulizia();
  return p && { analisi: p.analisi, incompleta: p.incompleta, voci: unite(p) };
};

/** Cosa si può togliere secondo l'ultima analisi. */
export function usePulizia(analisi: motore.Analisi | null) {
  const { setScelti, ...elenco } = useElenco(analisi, leggi);
  const voci = elenco.letto?.voci;
  return {
    ...elenco,
    conviene: useMemo(() => somma(daTogliere(voci ?? [])), [voci]),
    scegliInsieme: useCallback((mostrate: Voce[], si: boolean) => setScelti(s => inBlocco(s, mostrate, si)), [setScelti]),
  };
}
export type StatoPulizia = ReturnType<typeof usePulizia>;
