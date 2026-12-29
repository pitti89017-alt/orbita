import { useCallback, useEffect, useMemo, useState } from 'react';
import * as motore from '../motore';
import { somma } from './elenco';

const con = (...stati: motore.VoceRegistro['stato'][]) => (o: motore.Operazione) => o.voci.filter(v => stati.includes(v.stato));
export const siRimette = con('nel-cestino');
/** Anche quello rimasto a metà di un'eliminazione: si può solo finire. */
export const siElimina = con('nel-cestino', 'elimino');

export const nelCestino = (operazioni: motore.Operazione[]) => somma(operazioni.flatMap(siRimette));

/** Dopo questa analisi si è mosso qualcosa che c'era dentro. */
export const superata = (operazioni: motore.Operazione[], analisi: motore.Analisi | null) =>
  !!analisi && operazioni.some(o => o.voci.some(v => v.stato !== 'saltato' && v.stato !== 'svuotato' && v.quando > analisi.quando));

/** Quello che Orbita ha spostato, e dov'è adesso. Sta fuori dalle pagine: quanto c'è nel Cestino si vede ovunque. */
export function useRegistro(analisi: motore.Analisi | null) {
  const [letto, setLetto] = useState<motore.Registro | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const rileggi = useCallback(async () => {
    try {
      setLetto(await motore.registro());
      setErrore(null);
    } catch (e) {
      setErrore(String(e));
    }
  }, []);
  useEffect(() => void rileggi(), [rileggi]);

  const dentro = useMemo(() => nelCestino(letto?.operazioni ?? []), [letto]);
  // Il Cestino lo può svuotare chiunque: quando si torna a guardare Orbita, si ricontrolla.
  useEffect(() => {
    if (!dentro) return;
    addEventListener('focus', rileggi);
    return () => removeEventListener('focus', rileggi);
  }, [dentro > 0, rileggi]);

  return { letto, errore, nelCestino: dentro, superata: useMemo(() => superata(letto?.operazioni ?? [], analisi), [letto, analisi]), rileggi };
}
export type StatoRegistro = ReturnType<typeof useRegistro>;
