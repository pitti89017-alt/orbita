/**
 * Chi risponde del sito: serve alla pagina sulla privacy. Il repository è pubblico, quindi si scrive solo quello che deve
 * comparire sul sito. Finché manca, la pagina mostra il posto vuoto e la pubblicazione vera si ferma (vedi next.config.ts).
 */
export const TITOLARE: { nome: string; contatto: string } | null = null;

/** L'indirizzo del sito. Su Vercel è quello di produzione, senza doverlo scrivere. */
export const SITO = process.env.VERCEL_PROJECT_PRODUCTION_URL ? `https://${process.env.VERCEL_PROJECT_PRODUCTION_URL}` : 'http://localhost:3000';
