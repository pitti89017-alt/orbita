/** Tutto quello che l'interfaccia può chiedere al motore. Per indicare un file manda un numero, mai un percorso. */
import { Channel, invoke } from '@tauri-apps/api/core';

export type Computer = {
  sistema: string;
  processore: string;
  nuclei: number;
  memoria: number;
  versione: string;
  ottimizzata: boolean;
};
export type Consumi = {
  programma: number;
  totale: number;
  processi: number;
  cpu: number;
  cpuProgramma: number;
  stima: boolean;
  /** Quante volte al secondo il programma si è svegliato, dove il sistema lo dice. */
  risvegli: number | null;
  /** Le parti del programma che hanno lavorato, dalla più occupata, in percentuale di un nucleo. */
  fili: [nome: string, cpu: number][];
};
export type Avanzamento = { file: number; cartelle: number; occupata: number; illeggibili: number; dove: string; gruppi: [chiave: string, peso: number][] };

export type Conto = {
  usati: number;
  file: number;
  sistema: number;
  servizio: number;
  /** Quello che manca per arrivare a `usati`; negativo se le righe pesano di più. */
  scarto: number;
  cambiato: number;
  istantanee: number | null;
  liberabili: number | null;
};
export type LetteMale = {
  chiuse: number;
  inParte: number;
  protette: number;
  /** Quelle protette dentro la cartella personale: se è zero, il permesso c'è già. */
  protettePersonali: number;
};
export type Analisi = {
  /** Secondi dal 1970. */
  quando: number;
  radice: number;
  capienza: number;
  liberi: number;
  conto: Conto;
  file: number;
  cartelle: number;
  soloCloud: number;
  letteMale: LetteMale;
};
export type Situazione = {
  sistema: string;
  nome: string;
  capienza: number;
  liberi: number;
  usati: number;
  analisi: Analisi | null;
  avviso: 'rovinato' | 'versione-nuova' | 'non-salvata' | null;
};
/** Quanto è tranquillo toglierlo: si ricrea da solo, va guardato, è dell'utente, non si tocca. */
export type Livello = 'verde' | 'giallo' | 'rosso' | 'bloccato';
export type VoceVista = {
  /** Manca se la voce non si può aprire né indicare. */
  id: number | null;
  genere: 'disco' | 'gruppo' | 'cartella' | 'file' | 'altri-file' | 'altri-elementi' | 'volume' | 'non-spiegato';
  chiave: string | null;
  nome: string;
  /** Byte occupati sul disco. */
  peso: number;
  /** Somma delle dimensioni dei file. */
  logica: number;
  condivisa: number;
  file: number;
  cartelle: number;
  soloCloud: number;
  modificata: number | null;
  lettura: 'completa' | 'in-parte' | 'chiusa' | 'protetta' | 'solo-cloud' | null;
  /** Manca se dentro ci sono voci di livello diverso. */
  livello: Livello | null;
  /** Byte che si ricreano da soli, tra quelli che pesa. */
  verdi: number;
  /** Byte da controllare uno per uno. */
  gialli: number;
  elementi: number;
  haFigli: boolean;
  figli: VoceVista[];
};
export type Ramo = { strada: { id: number; chiave: string | null; nome: string }[]; nodo: VoceVista };
/** Cosa conviene fare di una voce. Lo decide il motore; `guarda`: non può dirlo lui. */
export type Consiglio = { cosa: 'togli' | 'tieni' | 'guarda'; perche: 'si-ricrea' | 'pesa-poco' | 'senza-app' | 'fermo' | 'usato' | 'dubbio' | 'non-si-sa' };
export type Pulizia = {
  /** Secondi dal 1970. Va rimandato insieme alle voci scelte: i loro numeri valgono solo per questa analisi. */
  analisi: number;
  /** L'ha fatta una Orbita che non segnava tutte le date. */
  incompleta: boolean;
  regole: { nome: string; chi: string; seTolgo: string; livello: 'verde' | 'giallo'; /** Perché va guardato prima, quando il consiglio è di guardarlo. */ dubbio: string | null; /** Sta dentro un progetto, ed è il progetto a essere fermo. */ progetto: boolean }[];
  /** Dalla più pesante. `nome` manca se basta quello della regola. */
  voci: { id: number; regola: number; nome: string | null; via: string; peso: number; modificata: number; /** Da quanti giorni non cambia niente. */ fermo: number | null; consiglio: Consiglio }[];
};
export type Salto = { perche: 'app-aperta'; app: string } | { perche: 'cambiato' | 'sparito' | 'sincronizzato' | 'vietato' | 'in-uso' | 'senza-permesso' };
/** Cosa succederebbe a una voce togliendola adesso. */
export type VoceAnteprima = { id: number; peso: number; libera: number; trattenuti: number; salto: Salto | null };
export type Scansione = Omit<Avanzamento, 'dove' | 'gruppi'> & { logica: number; soloCloud: number; riservate: number; ms: number; annullata: boolean; lettore: string; thread: number };
export type Passo = [nome: string, ms: number];
/** Quello che il motore ha tenuto da parte mentre la finestra era chiusa. */
export type Pronta = { avvioMs: number | null; passi: Passo[]; riposo: Consumi[]; tenuto: string | null };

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
export const situazione = () => invoke<Situazione>('situazione');
export const ramo = (id: number, strati: number) => invoke<Ramo>('ramo', { id, strati });
export const pulizia = () => invoke<Pulizia | null>('pulizia');
/** Riguarda sul disco le voci scelte, senza toccarle. Risponde `null` se è stata annullata. */
export const anteprima = (analisi: number, scelti: number[]) => invoke<VoceAnteprima[] | null>('anteprima', { analisi, scelti });
export const via = (id: number) => invoke<string | null>('via', { id });
export const computer = () => invoke<Computer>('computer');
export const consumi = () => invoke<Consumi>('consumi');
export const pausa = (si: boolean) => invoke<void>('pausa', { si });
export const annulla = () => invoke<void>('annulla');
export const tieni = (cosa: string) => invoke<void>('tieni', { cosa });
/** Chiude la finestra, misura e la riapre: la pagina riparte da capo. */
export const riposa = () => invoke<void>('riposa');

/** Legge tutto il disco. Risponde `null` se è stata annullata. */
export function analizzaDisco(avanza: (a: Avanzamento) => void) {
  const canale = new Channel<Avanzamento>();
  canale.onmessage = avanza;
  return invoke<Analisi | null>('analizza_disco', { canale });
}

/** Le prove tecniche leggono solo la cartella personale, e non salvano niente. */
export function scansiona(avanza: (a: Avanzamento) => void) {
  const canale = new Channel<Avanzamento>();
  canale.onmessage = avanza;
  return invoke<Scansione>('scansiona', { canale });
}
