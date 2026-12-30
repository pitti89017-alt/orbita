/** L'ultima Orbita pubblicata e i suoi file. Si chiede a GitHub dal server del sito, mai dal computer di chi visita. */

const RILASCI = 'https://github.com/pitti89017-alt/orbita/releases';
/** Dove mandare chi scarica quando l'ultima versione non si riesce a sapere. */
export const PAGINA_RILASCI = `${RILASCI}/latest`;
/** Per quanti secondi vale una risposta di GitHub. */
export const VALE = 300;

export const SISTEMI = ['mac', 'windows'] as const;
export type Sistema = (typeof SISTEMI)[number];

/** `null` se GitHub non risponde o risponde qualcosa che non è un numero di versione. */
export async function ultimaVersione(): Promise<string | null> {
  try {
    // Lo stesso file da cui l'app sa se c'è un aggiornamento.
    const r = await fetch(`${RILASCI}/latest/download/latest.json`, { next: { revalidate: VALE }, signal: AbortSignal.timeout(6000) });
    if (!r.ok) return null;
    const { version } = (await r.json()) as { version?: unknown };
    return typeof version === 'string' && /^\d{1,4}\.\d{1,4}\.\d{1,4}$/.test(version) ? version : null;
  } catch {
    return null;
  }
}

export const indirizzo = (sistema: Sistema, versione: string) =>
  `${RILASCI}/download/v${versione}/Orbita_${versione}${sistema === 'mac' ? '.dmg' : '-setup.exe'}`;

/** L'indirizzo del file da scaricare, o la pagina dei rilasci se il file non c'è. */
export async function daScaricare(sistema: Sistema): Promise<string> {
  const versione = await ultimaVersione();
  if (!versione) return PAGINA_RILASCI;
  const file = indirizzo(sistema, versione);
  try {
    // Se il file c'è GitHub rimanda altrove (302), se non c'è risponde 404. Non serve seguirlo.
    const r = await fetch(file, { method: 'HEAD', redirect: 'manual', cache: 'no-store', signal: AbortSignal.timeout(6000) });
    return r.status === 404 ? PAGINA_RILASCI : file;
  } catch {
    return file;
  }
}

/** Quello che fa solo una versione recente si scrive solo se è già uscita. */
export function almeno(versione: string | null, minima: string): boolean {
  if (!versione) return false;
  const [a, b] = [versione, minima].map(v => v.split('.').map(Number));
  for (let i = 0; i < 3; i++) if (a![i] !== b![i]) return a![i]! > b![i]!;
  return true;
}
