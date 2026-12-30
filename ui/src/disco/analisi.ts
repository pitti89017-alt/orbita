import { useCallback, useEffect, useRef, useState } from 'react';
import * as motore from '../motore';
import type { Tolta } from './tolte';

export type Corsa = { avanza: motore.Avanzamento | null; pausa: boolean };
export type Esito = 'annullata' | { errore: string } | null;

/** Quello che c'è adesso. Se l'analisi è la stessa di prima resta lo stesso oggetto: chi ne ha preso un elenco non deve ricominciare. */
export const aggiorna = (prima: motore.Situazione | null, ora: motore.Situazione): motore.Situazione =>
  prima?.analisi && prima.analisi.quando === ora.analisi?.quando ? { ...ora, analisi: prima.analisi } : ora;

/**
 * Una lettura mentre si continua a usare la pagina. Il motore fa una cosa per volta: chi ne ha bisogno la ferma con `lascia`,
 * e quando ha finito la fa ripartire. `leggi` risponde se è arrivata in fondo.
 */
export function sottofondo(leggi: (ferma: AbortSignal) => Promise<boolean>, annulla: () => void) {
  let ora: Promise<boolean> | null = null;
  let ferma = new AbortController();
  return {
    avvia() {
      if (ora) return ora;
      ferma = new AbortController();
      return (ora = leggi(ferma.signal).finally(() => (ora = null)));
    },
    /** Il motore è libero. `finita`: la lettura è arrivata in fondo lo stesso, e i numeri delle voci sono cambiati. */
    async lascia(): Promise<'libero' | 'fermata' | 'finita'> {
      if (!ora) return 'libero';
      ferma.abort();
      annulla();
      // Se il motore non aveva ancora cominciato, la prima richiesta non l'ha sentita nessuno.
      const insisti = setInterval(annulla, 60);
      try {
        return (await ora) ? 'finita' : 'fermata';
      } finally {
        clearInterval(insisti);
      }
    },
  };
}

/** L'analisi in corso e l'ultima finita. Sta fuori dalle pagine: cambiando pagina l'analisi va avanti. */
export function useAnalisi() {
  const [situazione, setSituazione] = useState<motore.Situazione | null>(null);
  const [corsa, setCorsa] = useState<Corsa | null>(null);
  const [esito, setEsito] = useState<Esito>(null);
  const ferma = useRef(false);
  /** Il disco si sta rileggendo sotto la mappa, che resta aperta. */
  const [rilegge, setRilegge] = useState(false);
  /** L'analisi arrivata così: la pagina la segue da dov'è, senza ricominciare dal disco. */
  const [seguita, setSeguita] = useState<number | null>(null);
  /** Le voci eliminate dopo l'ultima analisi. Quando ne arriva una nuova non contano più, ma restano finché la mappa mostra la vecchia. */
  const [tolte, setTolte] = useState<Tolta[]>([]);

  const rileggi = useCallback(async () => {
    try {
      const ora = await motore.situazione();
      setSituazione(prima => aggiorna(prima, ora));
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

  const [sotto] = useState(() => sottofondo(async ferma => {
    setRilegge(true);
    try {
      // La lettura prende tutto il processore: prima la mappa finisce di muoversi.
      await new Promise<void>(r => {
        const poi = setTimeout(r, 1200);
        ferma.addEventListener('abort', () => (clearTimeout(poi), r()));
      });
      if (ferma.aborted) return false;
      if (!(await motore.analizzaDisco(() => {}))) return false;
      const ora = await motore.situazione();
      // Tutto insieme: la pagina non deve vedere i numeri nuovi senza sapere da dove vengono.
      setSituazione(ora);
      setSeguita(ora.analisi?.quando ?? null);
      setEsito(null);
      return true;
    } catch (e) {
      setEsito({ errore: String(e) });
      return false;
    } finally {
      setRilegge(false);
    }
  }, () => void motore.annulla()));
  const segnaTolta = useCallback((t: Tolta) => setTolte(prima => [...prima.filter(p => p.analisi === t.analisi), t]), []);

  const pausa = useCallback(() => {
    ferma.current = !ferma.current;
    setCorsa(c => c && { ...c, pausa: ferma.current });
    void motore.pausa(ferma.current);
  }, []);

  return { situazione, corsa, esito, rilegge, seguita, tolte, segnaTolta, rinfresca: sotto.avvia, lascia: sotto.lascia, rileggi, analizza, pausa, annulla: motore.annulla };
}
export type StatoAnalisi = ReturnType<typeof useAnalisi>;
