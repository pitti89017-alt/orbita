/** Dati per i test. Non entrano mai nell'app. */
import type { Analisi, Pulizia, Situazione, VoceVista } from '../motore';

export const ANALISI: Analisi = {
  quando: 1798468320,
  radice: 0x8000_0000,
  capienza: 494.4e9,
  liberi: 186.4e9,
  conto: { usati: 308e9, file: 268e9, sistema: 12.4e9, servizio: 7.1e9, scarto: 20.5e9, cambiato: 0, istantanee: 2, liberabili: 21e9 },
  file: 812_345,
  cartelle: 96_012,
  soloCloud: 1200,
  letteMale: { chiuse: 3, inParte: 0, protette: 14, protettePersonali: 9 },
};

export const SITUAZIONE: Situazione = { sistema: 'macos', nome: 'Data', capienza: 494.4e9, liberi: 186.4e9, usati: 308e9, analisi: ANALISI, avviso: null };

export const voce = (v: Partial<VoceVista> = {}): VoceVista => ({
  id: 1, genere: 'cartella', chiave: null, nome: 'Documenti', peso: 1e9, logica: 1e9, condivisa: 0, file: 10, cartelle: 2, soloCloud: 0, modificata: null, lettura: 'completa', livello: 'rosso', verdi: 0, gialli: 0, elementi: 0, haFigli: true, figli: [], ...v,
});

export const PULIZIA: Pulizia = {
  analisi: ANALISI.quando,
  incompleta: false,
  regole: [
    { nome: 'Cache di Chrome', chi: 'Google Chrome', seTolgo: 'Le pagine già viste si ricaricano dalla rete.', livello: 'verde', dubbio: null, progetto: false },
    { nome: 'File temporanei', chi: 'macOS e app', seTolgo: 'Le app li ricreano se servono.', livello: 'verde', dubbio: null, progetto: false },
    { nome: 'Pacchetti di un progetto', chi: 'npm', seTolgo: 'Per riaprire il progetto devi reinstallare i pacchetti.', livello: 'giallo', dubbio: 'Manca il file con le versioni esatte dei pacchetti.', progetto: true },
  ],
  voci: [
    { id: 11, regola: 0, nome: null, via: '/Users/anna/Library/Caches/Google/Chrome/Default/Cache', peso: 3.1e9, modificata: 1798000000, fermo: 5, consiglio: { cosa: 'togli', perche: 'si-ricrea' } },
    { id: 12, regola: 2, nome: 'negozio/node_modules', via: '/Users/anna/Progetti/negozio/node_modules', peso: 2.1e9, modificata: 1770000000, fermo: 329, consiglio: { cosa: 'togli', perche: 'fermo' } },
    { id: 13, regola: 1, nome: 'monta\u202eggio.tmp', via: '/private/var/folders/a/T/monta\u202eggio.tmp', peso: 0.4e9, modificata: 1797000000, fermo: 16, consiglio: { cosa: 'togli', perche: 'si-ricrea' } },
  ],
};
