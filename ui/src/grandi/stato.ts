import { useEffect, useState } from 'react';
import * as motore from '../motore';
import { useElenco } from '../pulizia/stato';
import { unite, type Voce } from './elenco';

type Letto = { analisi: number; voci: Voce[]; sincronizzati: motore.Grandi['sincronizzati'] };
const leggi = async (): Promise<Letto | null> => {
  const g = await motore.grandi();
  return g && { analisi: g.analisi, voci: unite(g), sincronizzati: g.sincronizzati };
};

/** I file grandi si cercano la prima volta che si apre la pagina: prima non servono a nessuno. */
export function useGrandi(analisi: motore.Analisi | null, aperta: boolean) {
  const [serve, setServe] = useState(false);
  useEffect(() => {
    if (aperta) setServe(true);
  }, [aperta]);
  return useElenco(analisi, serve ? leggi : null);
}
export type StatoGrandi = ReturnType<typeof useGrandi>;
