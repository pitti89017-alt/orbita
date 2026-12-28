/** Dati per i test. Non entrano mai nell'app. */
import type { Analisi, Situazione, VoceVista } from '../motore';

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
  id: 1, genere: 'cartella', chiave: null, nome: 'Documenti', peso: 1e9, logica: 1e9, condivisa: 0, file: 10, cartelle: 2, soloCloud: 0, modificata: null, lettura: 'completa', elementi: 0, haFigli: true, figli: [], ...v,
});
