import { useCallback, useEffect, useState } from 'react';
import * as motore from '../motore';
import { unite, type Voce } from './elenco';

const NIENTE: ReadonlySet<number> = new Set();
type Letto = Omit<motore.ElencoDownload, 'voci'> & { voci: Voce[] };

type Ascolta<L> = { letto: (l: L) => void; errore: (e: string) => void; /** Nessuna risposta, e nessuno l’ha lasciata: va richiesta. */ ancora: () => void };

/** Una lettura dell’elenco. Quello che torna la lascia: la risposta non conta più, e il motore smette di leggere. */
export function lettura<L>(chiedi: () => Promise<L | null>, ferma: () => unknown, { letto, errore, ancora }: Ascolta<L>) {
  let vale = true;
  chiedi().then(
    l => { if (vale) l ? letto(l) : ancora(); },
    e => vale && errore(String(e)),
  );
  return () => {
    vale = false;
    ferma();
  };
}

/** La cartella Download si rilegge a ogni apertura della pagina: cambia spesso, e da fuori. */
export function useDownload(aperta: boolean) {
  const [letto, setLetto] = useState<Letto | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [scelti, setScelti] = useState(NIENTE);
  const [giro, setGiro] = useState(0);
  const rileggi = useCallback(() => setGiro(g => g + 1), []);

  useEffect(() => {
    if (!aperta) return;
    setErrore(null);
    return lettura(motore.download, motore.downloadBasta, {
      letto: l => {
        setLetto({ ...l, voci: unite(l.voci) });
        // I numeri delle voci valgono solo per il loro elenco.
        setScelti(NIENTE);
      },
      errore: setErrore,
      ancora: rileggi,
    });
  }, [aperta, giro, rileggi]);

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
    rileggi,
  };
}
export type StatoDownload = ReturnType<typeof useDownload>;
