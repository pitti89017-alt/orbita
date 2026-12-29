import { expect, test } from 'vitest';
import { PULIZIA } from '../disco/finti';
import { righe, testo, type Risultati } from './risultati';

const pieni: Risultati = {
  computer: { sistema: 'macOS 26.2', processore: 'Apple M3', nuclei: 8, memoria: 17_179_869_184, versione: '0.0.1', ottimizzata: true },
  grafica: 'Apple GPU',
  avvioMs: 640,
  mappaMs: 1240,
  passi: [['Programma partito', 35], ['Primo disegno', 640], ['Mappa: prima immagine', 1240]],
  fluidita: { alSecondo: 59.8, peggiore: 21, lenti: 0.01 },
  discoVero: true,
  aperta: { programma: 40e6, totale: 210e6, processi: 4, cpu: 0.4, cpuProgramma: 0.1, stima: true, risvegli: null, fili: [] },
  riposo: [
    { programma: 140e6, totale: 164e6, processi: 3, cpu: 1.6, cpuProgramma: 1.5, stima: true, risvegli: 90, fili: [['CVDisplayLink', 1.4]] },
    { programma: 38e6, totale: 38e6, processi: 1, cpu: 0.4, cpuProgramma: 0.3, stima: true, risvegli: 61.4, fili: [['principale', 0.21], ['CVDisplayLink', 0.09]] },
  ],
  scansioni: [
    { file: 812_000, cartelle: 96_000, logica: 240e9, occupata: 231e9, soloCloud: 1200, illeggibili: 14, riservate: 11, ms: 9400, annullata: false, lettore: 'a blocchi', thread: 8 },
    { file: 812_000, cartelle: 96_000, logica: 240e9, occupata: 231e9, soloCloud: 1200, illeggibili: 14, riservate: 11, ms: 5000, annullata: false, lettore: 'a blocchi', thread: 8 },
  ],
};
const riga = (r: Risultati, nome: string) => righe(r).find(x => x.nome === nome)!;

test('confronta ogni misura con il limite scritto nella specifica', () => {
  expect(riga(pieni, 'Avvio')).toMatchObject({ valore: '640 ms', esito: 'bene' });
  expect(riga(pieni, 'Memoria a finestra chiusa')).toMatchObject({ valore: '38 MB', esito: 'bene' });
  expect(riga({ ...pieni, avvioMs: 1300 }, 'Avvio').esito).toBe('oltre');
  expect(riga({ ...pieni, riposo: [{ ...pieni.riposo[1]!, totale: 180e6 }] }, 'Memoria a finestra chiusa').esito).toBe('oltre');
});

test('la mappa è fluida solo se non ha scatti', () => {
  expect(riga(pieni, 'Mappa 3D').esito).toBe('bene');
  expect(riga({ ...pieni, fluidita: { alSecondo: 59, peggiore: 180, lenti: 0.12 } }, 'Mappa 3D').esito).toBe('oltre');
  expect(riga({ ...pieni, fluidita: { alSecondo: 31, peggiore: 40, lenti: 0 } }, 'Mappa 3D').esito).toBe('oltre');
});

test('quello che non è stato misurato resta senza valore', () => {
  const vuoti = righe({ computer: null, grafica: null, avvioMs: null, mappaMs: null, passi: [], fluidita: null, discoVero: false, aperta: null, riposo: [], scansioni: [] });
  expect(vuoti.length).toBeGreaterThan(5);
  for (const r of vuoti) expect(r).toMatchObject({ valore: null, esito: null });
});

test('una scansione annullata non diventa una velocità', () => {
  const r = { ...pieni, scansioni: [{ ...pieni.scansioni[0]!, annullata: true }] };
  expect(riga(r, 'Prima scansione').valore).toBe('Annullata');
});

test('il testo da copiare ha tutte le misure e dice se la prova non è valida', () => {
  const t = testo(pieni);
  for (const pezzo of ['macOS 26.2', 'Apple M3', '16 GB di memoria', 'Programma partito 35 ms, Primo disegno 640 ms, Mappa: prima immagine 1240 ms', '640 ms', '38 MB', '9,4 s', '96.596 al secondo', '14 cartelle non leggibili', '11 protette da macOS']) expect(t).toContain(pezzo);
  expect(t).not.toContain('versione di sviluppo');
  expect(testo({ ...pieni, computer: { ...pieni.computer!, ottimizzata: false } })).toContain('versione di sviluppo');
});

test('a finestra chiusa vale l’ultima misura, ma si dice anche la prima', () => {
  expect(riga(pieni, 'Memoria a finestra chiusa').nota).toBe('Dopo 45 secondi. Appena chiusa: 164 MB. Limite: 150 MB');
  expect(riga(pieni, 'Processore a finestra chiusa')).toMatchObject({ valore: '0,4%', esito: 'bene' });
  expect(riga(pieni, 'Processore a finestra chiusa').nota).toContain('Appena chiusa: 1,6%');
});

test('il testo dice quali parti di Orbita lavorano a riposo', () => {
  expect(testo(pieni)).toContain('Appena chiusa: 90 risvegli al secondo, lavorano CVDisplayLink 1,4%');
  expect(testo(pieni)).toContain('A riposo: 61,4 risvegli al secondo, lavorano principale 0,2%, CVDisplayLink 0,1%');
  expect(testo({ ...pieni, riposo: [{ ...pieni.riposo[1]!, fili: [] }] })).toContain('A riposo: 61,4 risvegli al secondo, non lavora nessuna parte di Orbita');
  expect(testo({ ...pieni, riposo: [{ ...pieni.riposo[1]!, risvegli: null, fili: [] }] })).not.toContain('A riposo:');
});

test('si dice se la mappa misurata è quella del disco vero', () => {
  expect(riga(pieni, 'Mappa 3D').nota).toContain('con il tuo disco');
  expect(riga({ ...pieni, discoVero: false }, 'Mappa 3D').nota).toContain('con un disco inventato');
});

test('il tempo della mappa è una riga a parte: non si nasconde dentro l’avvio', () => {
  expect(riga(pieni, 'Comparsa della mappa')).toMatchObject({ valore: '1,2 s', esito: null });
});

test('le cartelle protette da macOS si dicono solo quando ci sono', () => {
  const con = (riservate: number) => ({ ...pieni, scansioni: [{ ...pieni.scansioni[0]!, riservate }] });
  expect(riga(con(11), 'Prima scansione').nota).toContain('14 cartelle non leggibili, di cui 11 protette da macOS');
  expect(riga(con(0), 'Prima scansione').nota).not.toContain('protette');
});

test('a finestra chiusa si vede quanta parte del processore è di Orbita', () => {
  expect(riga(pieni, 'Processore a finestra chiusa').nota).toBe('Di un solo nucleo, di cui 0,3% di Orbita. Appena chiusa: 1,6%, di cui 1,5% di Orbita. Limite: 1%');
});

test('per ogni regola quanti elementi e quanti GB, mai nomi né percorsi', () => {
  const [prima, seconda, terza] = PULIZIA.voci;
  const t = testo(pieni, { ...PULIZIA, voci: [prima!, seconda!, { ...terza!, consiglio: { cosa: 'guarda', perche: 'non-si-sa' } }, { ...prima!, id: 99, nome: 'Il diario di Anna', via: '/Users/anna/diario', peso: 0.5e9 }] });
  expect(t.slice(t.indexOf('Pulizia'))).toBe(
    [
      'Pulizia: 4 elementi, 6,1 GB, di cui 4,0 GB si ricreano da soli',
      'Consigli: da togliere 3 elementi, 5,7 GB; da guardare 1 elemento, 400 MB; da tenere niente',
      'Cache di Chrome, si ricrea da solo: 2 elementi, 3,6 GB',
      'Pacchetti di un progetto, da controllare: 1 elemento, 2,1 GB',
      'File temporanei, si ricrea da solo: 1 elemento, 400 MB',
    ].join('\n'),
  );
  for (const segreto of ['anna', 'Anna', 'diario', 'negozio', '/']) expect(t.slice(t.indexOf('Pulizia'))).not.toContain(segreto);
});

test('senza elenco si dice perché', () => {
  expect(testo(pieni, null)).toContain('Pulizia: nessuna analisi');
  expect(testo(pieni)).toContain('Pulizia: elenco non letto');
  expect(testo(pieni, { ...PULIZIA, voci: [] })).toContain('Pulizia: niente da togliere');
  expect(testo(pieni, { ...PULIZIA, incompleta: true })).toContain('Attenzione: analisi di una versione precedente, nell’elenco può mancare qualcosa');
});
