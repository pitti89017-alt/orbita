/**
 * Chi risponde del sito: serve alla pagina sulla privacy. Il repository è pubblico, quindi nome e contatto non si scrivono qui:
 * arrivano da ORBITA_NOME e ORBITA_CONTATTO, nelle impostazioni di dove il sito è ospitato. Finché mancano, la pagina mostra
 * il posto vuoto e la pubblicazione vera si ferma (vedi next.config.ts).
 */
const nome = process.env.ORBITA_NOME?.trim();
const contatto = process.env.ORBITA_CONTATTO?.trim();
export const TITOLARE = nome && contatto ? { nome, contatto } : null;

/** L'indirizzo del sito. Su Vercel è quello di produzione, senza doverlo scrivere. */
export const SITO = process.env.VERCEL_PROJECT_PRODUCTION_URL ? `https://${process.env.VERCEL_PROJECT_PRODUCTION_URL}` : 'http://localhost:3000';
