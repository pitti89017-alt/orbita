/** Tutto quello che l'interfaccia può chiedere al motore. Non riceve e non manda mai percorsi. */
import { Channel, invoke } from '@tauri-apps/api/core';

export type Computer = {
  sistema: string;
  processore: string;
  nuclei: number;
  memoria: number;
  versione: string;
  ottimizzata: boolean;
  /** `null` quando non si può dire, per esempio su Windows, dove questo permesso non esiste. */
  accessoCompleto: boolean | null;
};
export type Consumi = { programma: number; totale: number; processi: number; cpu: number; stima: boolean };
export type Avanzamento = { file: number; cartelle: number; occupata: number; illeggibili: number };
export type Scansione = Avanzamento & { logica: number; soloCloud: number; ms: number; annullata: boolean; lettore: string; thread: number };
export type Passo = [nome: string, ms: number];
export type MappaPronta = { mappaMs: number; passi: Passo[] };
/** Quello che il motore ha tenuto da parte mentre la finestra era chiusa. */
export type Pronta = { avvioMs: number | null; riposo: Consumi | null; tenuto: string | null };

/** I passi segnati con `performance.mark` dall'ultima volta, con l'ora nell'orologio comune a pagina e motore. */
function segnati(altri: Passo[]): Passo[] {
  const passi = performance.getEntriesByType('mark').map((p): Passo => [p.name, performance.timeOrigin + p.startTime]);
  performance.clearMarks();
  return [...passi, ...altri];
}

/** La pagina è visibile. */
export const pronta = () => {
  const adesso = performance.timeOrigin + performance.now();
  return invoke<Pronta>('pronta', { passi: [['Pagina aperta', performance.timeOrigin], ...segnati([['Primo disegno', adesso]])] });
};
/** Anche la mappa è visibile. */
export const mappaPronta = () => invoke<MappaPronta>('mappa_pronta', { passi: segnati([]) });
export const computer = () => invoke<Computer>('computer');
export const consumi = () => invoke<Consumi>('consumi');
export const pausa = (si: boolean) => invoke<void>('pausa', { si });
export const annulla = () => invoke<void>('annulla');
export const tieni = (cosa: string) => invoke<void>('tieni', { cosa });
/** Chiude la finestra, misura e la riapre: la pagina riparte da capo. */
export const riposa = () => invoke<void>('riposa');

export function scansiona(avanza: (a: Avanzamento) => void) {
  const canale = new Channel<Avanzamento>();
  canale.onmessage = avanza;
  return invoke<Scansione>('scansiona', { canale });
}
