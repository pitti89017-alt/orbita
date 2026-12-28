import { expect, test } from 'vitest';
import { righe, testo, type Risultati } from './risultati';

const pieni: Risultati = {
  computer: { sistema: 'macOS 26.2', processore: 'Apple M3', nuclei: 8, memoria: 17_179_869_184, versione: '0.0.1', ottimizzata: true, accessoCompleto: false },
  grafica: 'Apple GPU',
  avvioMs: 640,
  mappaMs: 1240,
  passi: [['Programma partito', 35], ['Primo disegno', 640], ['Mappa: prima immagine', 1240]],
  fluidita: { alSecondo: 59.8, peggiore: 21, lenti: 0.01 },
  aperta: { programma: 40e6, totale: 210e6, processi: 4, cpu: 0.4, stima: true },
  riposo: { programma: 38e6, totale: 38e6, processi: 1, cpu: 0, stima: true },
  scansioni: [
    { file: 812_000, cartelle: 96_000, logica: 240e9, occupata: 231e9, soloCloud: 1200, illeggibili: 14, ms: 9400, annullata: false, lettore: 'a blocchi', thread: 8 },
    { file: 812_000, cartelle: 96_000, logica: 240e9, occupata: 231e9, soloCloud: 1200, illeggibili: 14, ms: 5000, annullata: false, lettore: 'a blocchi', thread: 8 },
  ],
};
const riga = (r: Risultati, nome: string) => righe(r).find(x => x.nome === nome)!;

test('confronta ogni misura con il limite scritto nella specifica', () => {
  expect(riga(pieni, 'Avvio')).toMatchObject({ valore: '640 ms', esito: 'bene' });
  expect(riga(pieni, 'Memoria a finestra chiusa')).toMatchObject({ valore: '38 MB', esito: 'bene' });
  expect(riga({ ...pieni, avvioMs: 1300 }, 'Avvio').esito).toBe('oltre');
  expect(riga({ ...pieni, riposo: { ...pieni.riposo!, totale: 180e6 } }, 'Memoria a finestra chiusa').esito).toBe('oltre');
});

test('la mappa è fluida solo se non ha scatti', () => {
  expect(riga(pieni, 'Mappa 3D').esito).toBe('bene');
  expect(riga({ ...pieni, fluidita: { alSecondo: 59, peggiore: 180, lenti: 0.12 } }, 'Mappa 3D').esito).toBe('oltre');
  expect(riga({ ...pieni, fluidita: { alSecondo: 31, peggiore: 40, lenti: 0 } }, 'Mappa 3D').esito).toBe('oltre');
});

test('quello che non è stato misurato resta senza valore', () => {
  const vuoti = righe({ computer: null, grafica: null, avvioMs: null, mappaMs: null, passi: [], fluidita: null, aperta: null, riposo: null, scansioni: [] });
  expect(vuoti.length).toBeGreaterThan(5);
  for (const r of vuoti) expect(r).toMatchObject({ valore: null, esito: null });
});

test('una scansione annullata non diventa una velocità', () => {
  const r = { ...pieni, scansioni: [{ ...pieni.scansioni[0]!, annullata: true }] };
  expect(riga(r, 'Prima scansione').valore).toBe('Annullata');
});

test('il testo da copiare ha tutte le misure e dice se la prova non è valida', () => {
  const t = testo(pieni);
  for (const pezzo of ['macOS 26.2', 'Apple M3', '16 GB di memoria', 'Programma partito 35 ms, Primo disegno 640 ms, Mappa: prima immagine 1240 ms', '640 ms', '38 MB', '9,4 s', '96.596 al secondo', '14 cartelle non leggibili', 'Accesso completo al disco: no']) expect(t).toContain(pezzo);
  expect(t).not.toContain('versione di sviluppo');
  expect(testo({ ...pieni, computer: { ...pieni.computer!, ottimizzata: false } })).toContain('versione di sviluppo');
});

test('il tempo della mappa è una riga a parte: non si nasconde dentro l’avvio', () => {
  expect(riga(pieni, 'Comparsa della mappa')).toMatchObject({ valore: '1,2 s', esito: null });
});

test('su Mac un permesso che non si riesce a riconoscere si dice; su Windows non esiste', () => {
  const con = (sistema: string) => testo({ ...pieni, computer: { ...pieni.computer!, sistema, accessoCompleto: null } });
  expect(con('macOS 27.2.1')).toContain('Accesso completo al disco: non riconosciuto');
  expect(con('Windows 11')).not.toContain('Accesso completo');
});
