/** Le parole della pagina App. */
import type { CosaApp } from '../motore';
import { quandoFu } from '../pulizia/testi';

export const COSE_APP: Record<CosaApp, [nome: string, perche: string]> = {
  app: ['L’app', 'Il programma vero e proprio.'],
  cache: ['Cache', 'File temporanei: se la reinstalli, li rifà.'],
  registri: ['Registri', 'Note che l’app scrive su quello che fa.'],
  finestre: ['Finestre salvate', 'Com’erano le sue finestre l’ultima volta.'],
  dati: ['Dati', 'Quello che l’app ha salvato, a volte anche lavori tuoi. Spuntalo solo se non ti serve più.'],
  impostazioni: ['Impostazioni', 'Le tue preferenze: senza, se la reinstalli riparte da capo.'],
  contenitore: ['Contenitore', 'La cartella riservata dell’app, con dati e impostazioni. Spuntalo solo se non ti serve più.'],
  web: ['Dati web', 'Quello che ha salvato navigando, accessi compresi.'],
  avvio: ['Avvio automatico', 'Fa partire un suo pezzo quando accendi il Mac.'],
};

/** Quando è stata aperta l'ultima volta, se il sistema lo sa. */
export const aperta = (usata: number | null, ora = Date.now()) => (usata === null ? null : quandoFu(Math.max(0, Math.floor((ora / 1000 - usata) / 86_400))));
