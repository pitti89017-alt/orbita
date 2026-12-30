// Copiato da ui/src con «npm run mappa»: non modificare qui.
/** Conti e testi delle prove. Un valore `null` vuol dire «non misurato»: non si riempie mai con un numero finto. */

export type Fluidita = { alSecondo: number | null; peggiore: number | null; lenti: number | null };

/** `tempi`: millisecondi tra un fotogramma e il successivo. */
export function fluidita(tempi: number[]): Fluidita {
  if (!tempi.length) return { alSecondo: null, peggiore: null, lenti: null };
  const ordinati = tempi.toSorted((a, b) => a - b);
  // Il ritmo dello schermo è il tempo più comune; è lento un fotogramma che dura una volta e mezza tanto.
  const ritmo = ordinati[Math.floor(ordinati.length / 2)]!;
  return {
    alSecondo: (1000 * tempi.length) / tempi.reduce((s, t) => s + t, 0),
    peggiore: ordinati.at(-1)!,
    lenti: tempi.filter(t => t > ritmo * 1.5).length / tempi.length,
  };
}

const numero = (n: number, decimali: number) =>
  n.toLocaleString('it-IT', { minimumFractionDigits: decimali, maximumFractionDigits: decimali });

/** Unità decimali, come il Finder: 1 GB = 1.000.000.000 byte. */
export function peso(byte: number): string {
  if (byte >= 1e12) return `${numero(byte / 1e12, 2)} TB`;
  if (byte >= 1e9) return `${numero(byte / 1e9, 1)} GB`;
  if (byte >= 1e6) return `${numero(byte / 1e6, 0)} MB`;
  if (byte >= 1e3) return `${numero(byte / 1e3, 0)} KB`;
  return `${byte} byte`;
}

export function durata(ms: number): string {
  if (ms < 1000) return `${Math.round(ms)} ms`;
  if (ms < 60_000) return `${numero(ms / 1000, 1)} s`;
  return `${Math.floor(ms / 60_000)} min ${Math.round((ms % 60_000) / 1000)} s`;
}
