import { useCallback, useEffect, useRef, useState } from 'react';
import * as motore from '../motore';

/** Cosa hanno gli strumenti dei sistemi. Si chiede quando si apre la pagina, e di nuovo dopo ogni analisi: prima non serve a nessuno. */
export function useStrumenti(analisi: motore.Analisi | null, aperta: boolean) {
  const [letti, setLetti] = useState<motore.Strumenti | null>(null);
  const [errore, setErrore] = useState(false);
  const [legge, setLegge] = useState(false);
  const giro = useRef(0);
  const rileggi = useCallback(async () => {
    const mio = ++giro.current;
    setLegge(true);
    try {
      const nuovi = await motore.strumenti();
      // Due letture insieme possono finire in disordine: vale l'ultima che il motore ha fatto.
      setLetti(l => (l && l.lettura > nuovi.lettura ? l : nuovi));
      setErrore(false);
    } catch {
      setErrore(true);
    } finally {
      if (mio === giro.current) setLegge(false);
    }
  }, []);
  useEffect(() => {
    if (aperta && analisi) void rileggi();
  }, [aperta, analisi, rileggi]);
  return { letti, legge, prima: !letti && !errore, rileggi };
}
export type StatoStrumenti = ReturnType<typeof useStrumenti>;

/** Cosa ha tolto Orbita con gli strumenti. Si rilegge ogni volta che si apre il Registro: intanto può essersi chiarito com'è finita. */
export function useStoria(aperta: boolean) {
  const [letta, setLetta] = useState<motore.StoriaStrumenti | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  useEffect(() => {
    if (!aperta) return;
    motore.storiaStrumenti().then(s => { setLetta(s); setErrore(null); }, e => setErrore(String(e)));
  }, [aperta]);
  return { letta, errore };
}
export type StatoStoria = ReturnType<typeof useStoria>;
