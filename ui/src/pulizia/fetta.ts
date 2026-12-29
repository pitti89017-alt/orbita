/** Righe disegnate in più, sopra e sotto quelle che si vedono: chi scorre veloce non trova il vuoto. */
const MARGINE = 12;

type Dove = {
  n: number;
  /** Quanto è alta ogni riga, in pixel. */
  alta: number;
  /** Quanto dell'elenco è già passato sopra: negativo se comincia più in basso. */
  scorso: number;
  /** Quanto è alta la parte che si vede. */
  visto: number;
  /** La riga aperta, e quanto è più alta delle altre. */
  aperta: number | null;
  extra: number;
};

/** Le righe da disegnare: dalla prima, compresa, all'ultima, esclusa. */
export function fetta({ n, alta, scorso, visto, aperta, extra }: Dove): [da: number, a: number] {
  const riga = (y: number) => Math.floor((aperta === null || y < (aperta + 1) * alta ? y : Math.max((aperta + 1) * alta - 1, y - extra)) / alta);
  const dentro = (i: number, minimo: number, massimo: number) => Math.min(Math.max(i, minimo), massimo);
  return [dentro(riga(scorso) - MARGINE, 0, Math.max(0, n - MARGINE)), dentro(riga(scorso + visto) + 1 + MARGINE, Math.min(n, MARGINE), n)];
}
