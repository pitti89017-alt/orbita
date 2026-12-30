import { expect, test } from 'vitest';
import { peso } from '../misure';
import { cause, frase, mancaPermesso, nomeVisibile, nomeVoce, quando, rispettoA } from './testi';
import type { VoceVista } from '../motore';
import { ANALISI, SITUAZIONE, voce } from './finti';

const ORA = new Date(2026, 11, 28, 16, 0);
const secondi = (...d: [number, number, number, number, number]) => new Date(...d).getTime() / 1000;

const DISCO = voce({ genere: 'disco', chiave: 'disco', peso: 308e9 });

test('la_data_dell_analisi_si_vede', () => {
  expect(quando(secondi(2026, 11, 28, 14, 32), ORA)).toBe('oggi alle 14:32');
  expect(quando(secondi(2026, 11, 27, 9, 5), ORA)).toBe('ieri alle 09:05');
  expect(quando(secondi(2026, 11, 3, 18, 4), ORA)).toBe('il 3 dicembre alle 18:04');
  expect(quando(secondi(2025, 5, 1, 18, 4), ORA)).toBe('il 1º giugno 2025 alle 18:04');
  // L'orologio del computer è andato indietro: niente «tra tre giorni», si scrive la data.
  expect(quando(secondi(2026, 11, 31, 8, 0), ORA)).toBe('il 31 dicembre alle 08:00');

  const f = frase({ situazione: { ...SITUAZIONE, analisi: { ...ANALISI, quando: secondi(2026, 11, 27, 9, 5) } }, corsa: null, esito: null, qui: DISCO, luce: 'g' }, ORA);
  expect([f.forte, f.piano]).toEqual(['186,4 GB liberi.', 'Analisi fatta ieri alle 09:05.']);
});

test('ogni stato ha la sua frase', () => {
  const base = { situazione: { ...SITUAZIONE, analisi: null }, corsa: null, esito: null, qui: null, luce: 'g' as const };
  const dice = (x: object) => Object.values(frase({ ...base, ...x }, ORA)).filter(Boolean).join(' ');
  expect(dice({})).toBe('Cosa occupa il disco? 308,0 GB ancora da leggere. Orbita legge nomi e dimensioni dei file, non il contenuto. Non tocca niente senza chiedertelo.');
  expect(dice({ corsa: { avanza: null, pausa: false } })).toBe('Leggo il disco. Non tocco niente.');
  expect(dice({ corsa: { avanza: null, pausa: true } })).toBe('In pausa. Riprendi quando vuoi.');
  expect(dice({ esito: 'annullata' })).toContain('Analisi annullata.');
  expect(dice({ esito: { errore: 'Permission denied' } })).toBe('L’analisi non è riuscita. Il sistema ha risposto: Permission denied');
  expect(dice({ situazione: null, esito: { errore: 'Permission denied' } })).toBe('Non riesco a misurare il disco. Il sistema ha risposto: Permission denied');
  expect(dice({ situazione: SITUAZIONE, qui: voce({ nome: 'Scaricati', peso: 48.2e9, file: 1234, cartelle: 1 }) })).toBe('48,2 GB in Scaricati. 1.234 file in 1 cartella.');
});

test('la frase dice quanto si può liberare, con i numeri veri', () => {
  const dice = (qui: Partial<VoceVista>, luce: 'g' | 'y' = 'g') => {
    const f = frase({ situazione: { ...SITUAZIONE, analisi: { ...ANALISI, quando: secondi(2026, 11, 27, 9, 5) } }, corsa: null, esito: null, luce, qui: voce({ ...DISCO, ...qui }) }, ORA);
    return [f.forte, f.piano, f.nota];
  };
  const cartella = { genere: 'cartella', chiave: null, nome: 'Caches', peso: 5e9, file: 9, cartelle: 0 } as const;
  // La data dell'analisi non sparisce: si sposta sotto.
  expect(dice({ verdi: 32.7e9, gialli: 4e9 })).toEqual(['32,7 GB si ricreano da soli.', 'Il resto resta dov’è.', 'Analisi fatta ieri alle 09:05.']);
  expect(dice({ ...cartella, verdi: 2e9 })).toEqual(['2,0 GB si ricreano da soli.', 'Il resto resta dov’è.', '9 file.']);
  expect(dice({ ...cartella, verdi: 5e9 })).toEqual(['5,0 GB si ricreano da soli.', 'Le app li rifanno quando servono.', '9 file.']);
  expect(dice({ verdi: 32.7e9, gialli: 4e9 }, 'y')).toEqual(['4,0 GB da controllare.', 'Decidi tu, uno per uno.', 'Analisi fatta ieri alle 09:05.']);
  expect(dice({ verdi: 32.7e9 }, 'y')).toEqual(['Qui non c’è niente da controllare.', '', 'Analisi fatta ieri alle 09:05.']);
  // Dove non c'è niente che si ricrei da solo resta la frase di sempre.
  expect(dice({ gialli: 4e9 })).toEqual(['186,4 GB liberi.', 'Analisi fatta ieri alle 09:05.', '']);
  expect(dice({ ...cartella, gialli: 5e9 })[0]).toBe('5,0 GB');
});

test('di una cartella letta a metà si dice che pesa più di così', () => {
  const nota = (x: object) => frase({ situazione: SITUAZIONE, corsa: null, esito: null, luce: 'g', qui: voce({ file: 3, cartelle: 0, ...x }) }, ORA).nota;
  expect(nota({})).toBe('3 file.');
  expect(nota({ lettura: 'in-parte' })).toBe('3 file. Letta solo in parte: pesa più di così.');
  // Di una parte protetta del disco si sa solo il peso: niente «0 file».
  expect(nota({ genere: 'volume', file: 0 })).toBe('');
});

test('annullando resta l’analisi di prima, e si dice', () => {
  expect(frase({ situazione: SITUAZIONE, corsa: null, esito: 'annullata', qui: DISCO, luce: 'g' }, ORA).nota).toBe('Nuova analisi annullata. Questa è quella di prima.');
});

test('se il disco è cambiato dopo l’analisi si dice di quanto', () => {
  const dopo = { ...SITUAZIONE, liberi: SITUAZIONE.liberi - 9e9, usati: SITUAZIONE.usati + 9e9 };
  expect(frase({ situazione: dopo, corsa: null, esito: null, qui: DISCO, luce: 'g' }, ORA).nota).toBe('Da allora lo spazio usato è aumentato di 9,0 GB. Analizza di nuovo per vedere dove.');
});

test('i nomi difficili si vedono e non cambiano il testo intorno', () => {
  expect(nomeVisibile('a\nb\tc\u007f')).toBe('a␊b␉c␡');
  // Con questo carattere «fattura‮fdp.exe» sembrerebbe «fatturaexe.pdf».
  expect(nomeVisibile('fattura\u202efdp.exe')).toBe('fattura[U+202E]fdp.exe');
  expect(nomeVisibile('\u200bvuoto\u2028')).toBe('[U+200B]vuoto[U+2028]');
  expect(nomeVisibile('   ')).toBe('␠␠␠');
  // Le famiglie di emoji, l'arabo e gli accenti restano come sono.
  for (const n of ['👨‍👩‍👧 foto', 'صور العائلة', 'perché', '<img src=x>.txt']) expect(nomeVisibile(n)).toBe(n);
});

test('i gruppi hanno il nome che si usa su quel sistema', () => {
  const g = (chiave: string, sistema: string) => nomeVoce(voce({ genere: 'gruppo', chiave }), sistema);
  expect(['personale', 'applicazioni', 'altri-utenti', 'sistema', 'altro', 'non-spiegato'].map(c => g(c, 'macos'))).toEqual(['Cartella personale', 'Applicazioni', 'Altri utenti', 'macOS', 'Altro', 'Non spiegato']);
  expect([g('applicazioni', 'windows'), g('sistema', 'windows')]).toEqual(['Programmi', 'Windows']);
  expect(nomeVoce(voce({ genere: 'altri-file', elementi: 1234 }), 'macos')).toBe('1.234 file più piccoli');
  expect(nomeVoce(voce({ genere: 'altri-file', elementi: 1 }), 'macos')).toBe('1 file più piccolo');
  expect(nomeVoce(voce({ genere: 'altri-elementi', elementi: 3201 }), 'macos')).toBe('Altri 3.201 elementi');
});

test('le cause dello spazio non spiegato sono solo quelle vere', () => {
  const conto = { ...ANALISI.conto, scarto: 9e9, istantanee: 2 };
  const tutte = cause(conto, { chiuse: 3, inParte: 1, protette: 14, protettePersonali: 9 }, 'macos').join(' ');
  expect(tutte).toContain('14 cartelle protette da macOS');
  expect(tutte).toContain('4 cartelle che il tuo utente non può leggere');
  expect(tutte).toContain('2 istantanee locali');
  const nessuna = cause({ ...conto, istantanee: 0 }, { chiuse: 0, inParte: 0, protette: 0, protettePersonali: 0 }, 'macos').join(' ');
  const conPermesso = cause(conto, { chiuse: 0, inParte: 0, protette: 57, protettePersonali: 0 }, 'macos').join(' ');
  expect(conPermesso).toContain('57 cartelle che macOS tiene chiuse anche con il permesso');
  expect(nessuna).not.toMatch(/\d/);
  expect(nessuna).toContain('dati che il sistema tiene per sé');
});

test('il permesso si chiede solo se manca', () => {
  const con = (protettePersonali: number, sistema = 'macos') => mancaPermesso({ ...ANALISI.letteMale, protette: 57, protettePersonali }, sistema);
  expect([con(9), con(0), con(9, 'windows')]).toEqual([true, false, false]);
});

test('i dischi grandi si leggono in TB', () => {
  expect([999.9e9, 1e12, 1.996e12].map(peso)).toEqual(['999,9 GB', '1,00 TB', '2,00 TB']);
});

test('quello che aspetta nel Cestino si dice prima, ma solo guardando tutto il disco', () => {
  const dice = (qui: Partial<VoceVista>, nelCestino: number, luce: 'g' | 'y' = 'g') => {
    const f = frase({ situazione: SITUAZIONE, corsa: null, esito: null, luce, nelCestino, qui: voce({ ...DISCO, verdi: 3e9, gialli: 1e9, ...qui }) }, ORA);
    return `${f.forte} ${f.piano}`;
  };
  expect(dice({}, 5.2e9)).toBe('5,2 GB nel Cestino. Occupano ancora spazio.');
  expect(dice({}, 0)).toMatch(/^3,0 GB si ricreano da soli\./);
  expect(dice({}, 4000)).toMatch(/^3,0 GB si ricreano da soli\./);
  expect(dice({}, 5.2e9, 'y')).toMatch(/^1,0 GB da controllare\./);
  expect(dice({ genere: 'cartella', chiave: null }, 5.2e9)).toMatch(/^3,0 GB si ricreano da soli\./);
});

test('rispetto a quando', () => {
  const ora = new Date(2026, 11, 30, 18, 0);
  const il = (giorno: number, h: number) => new Date(2026, 11, giorno, h, 5).getTime() / 1000;
  expect(rispettoA(il(30, 9), ora)).toBe('Rispetto a oggi alle 09:05.');
  expect(rispettoA(il(29, 23), ora)).toBe('Rispetto a ieri alle 23:05.');
  expect(rispettoA(il(27, 10), ora)).toBe('Rispetto a 3 giorni fa, il 27 dicembre.');
  // L’ora del computer è stata spostata: non si inventano giorni.
  expect(rispettoA(il(31, 10), ora)).toBe('Rispetto all’analisi di prima.');
});
