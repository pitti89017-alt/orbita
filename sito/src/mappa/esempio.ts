import { albero, type Nodo } from '../dallapp/mappa/nodo';
import type { VoceVista } from '../dallapp/motore';

/** Un disco inventato, con le stesse parti che mostra l'app. Ogni volta che si vede, il sito scrive che è un esempio. */
export const CAPIENZA = 494.4e9;

type V = [nome: string, giga: number, figli?: V[] | 'verde' | 'giallo'];
const DISCO: V[] = [
  ['Cartella personale', 241.1, [
    ['Filmati', 74.2, [['Vacanze', 31.8, [['Mare', 14.1], ['Montagna', 9.6], ['Droni', 8.1]]], ['Montaggi', 24.6, [['Matrimonio', 11.2], ['Saggio', 7.9], ['Bozze', 5.5]]], ['Schermo', 17.8, [['Lezioni', 10.3], ['Partite', 7.5]]]]],
    ['Immagini', 52.4, [['Libreria foto', 41.7, [['Originali', 33.9], ['Anteprime', 7.8]]], ['Scansioni', 6.3], ['Sfondi', 4.4]]],
    ['Libreria', 47.9, [['Cache', 18.6, [['Chrome', 6.8, 'verde'], ['Homebrew', 4.9, 'verde'], ['pip', 3.8, 'verde'], ['Firefox', 3.1, 'verde']]], ['Dati delle app', 21.4, [['Musica', 8.7], ['Messaggi', 7.6], ['Posta', 5.1]]], ['Contenitori', 7.9]]],
    ['Progetti', 28.3, [['negozio', 11.9, [['node_modules', 7.4, 'giallo'], ['foto', 4.5]]], ['sito vecchio', 9.2, [['node_modules', 6.1, 'giallo'], ['sorgenti', 3.1]]], ['prove', 7.2]]],
    ['Download', 17.6, [['Programmi', 8.9], ['Documenti', 5.2], ['Musica', 3.5]]],
    ['Documenti', 12.2, [['Lavoro', 6.9], ['Casa', 5.3]]],
    ['Pacchetti di npm', 8.5, 'verde'],
  ]],
  ['Applicazioni', 54.8, [['Editor video', 17.9], ['Giochi', 15.2, [['Avventura', 9.1], ['Corse', 6.1]]], ['Ufficio', 11.3], ['Strumenti', 10.4]]],
  ['macOS', 21.6, [['Sistema', 13.2], ['Servizi', 8.4]]],
  ['Altro', 13.1, [['Condivisi', 7.4], ['File temporanei', 5.7, 'verde']]],
  ['Non spiegato', 11.7],
];

let numero = 0;
function voce([nome, giga, dentro]: V, genere: VoceVista['genere']): VoceVista {
  const peso = Math.round(giga * 1e9);
  const figli = Array.isArray(dentro) ? dentro.map(f => voce(f, 'cartella')) : [];
  const livello = typeof dentro === 'string' ? dentro : null;
  const somma = (cosa: 'verdi' | 'gialli') => figli.reduce((s, f) => s + f[cosa], 0);
  return {
    id: ++numero, genere: nome === 'Non spiegato' ? 'non-spiegato' : genere, chiave: null, nome, peso, logica: peso, condivisa: 0, file: 0, cartelle: 0, soloCloud: 0,
    modificata: null, lettura: 'completa', livello, verdi: livello === 'verde' ? peso : somma('verdi'), gialli: livello === 'giallo' ? peso : somma('gialli'),
    elementi: 0, haFigli: figli.length > 0, figli,
  };
}

const usati = DISCO.reduce((s, [, giga]) => s + giga, 0);
const intero = voce(['Disco di esempio', usati, DISCO], 'disco');
export const ESEMPIO: Nodo = albero(intero, v => v.nome);
export const USATI = intero.peso;
/** Quanto si ricrea da solo, in tutto il disco. */
export const VERDI = intero.verdi;

export const verdi = (n: Nodo): number => (n.figli.length ? n.figli.reduce((s, f) => s + verdi(f), 0) : n.accende === 'g' ? n.peso : 0);
