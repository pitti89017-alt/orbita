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
export type Cambio = {
  /** Manca se la cartella non c'è più. */
  id: number | null;
  /** Vuota: differenze sparse per il disco. */
  via: string;
  delta: number;
  peso: number;
  /** Le cartelle che contiene hanno già le loro righe. */
  resto: boolean;
};
export type Cambiamenti = {
  /** Quando è stata fatta l'analisi con cui si confronta, in secondi dal 1970. */
  da: number;
  righe: Cambio[];
  /** Spazio libero giorno per giorno: secondi dal 1970 e byte. */
  liberi: [number, number][];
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
/** Perché una voce resta dov'è. */
export type Salto =
  | { perche: 'app-aperta'; app: string }
  | { perche: 'app-rimasta' | 'cambiato' | 'sparito' | 'sincronizzato' | 'vietato' | 'contiene-protetti' | 'altro-disco' | 'in-uso' | 'senza-permesso' | 'occupato' | 'non-ci-sta' | 'non-riuscito' | 'senza-registro' | 'senza-cestino' | 'copia-cambiata' | 'ultima-copia' | 'interrotto' | 'non-so' };
/** Cosa succederebbe a una voce togliendola adesso, o com'è andata. */
export type VoceAnteprima = { id: number; peso: number; libera: number; trattenuti: number; salto: Salto | null; /** Un doppione di cui resta solo una copia sincronizzata. */ soloSincronizzata?: boolean };
export type Anteprima = {
  /** Il numero da rimandare per eseguirla. Vale per dieci minuti e una volta sola. */
  piano: number;
  /** Orbita può guardare nel Cestino? Se no non ci sposta niente. */
  pronto: boolean;
  /** Quanti, tra quelli che si sposterebbero, sono file dell'utente. */
  tuoi: number;
  voci: VoceAnteprima[];
};
/** `operazione` manca se non si è provato a spostare niente. */
export type Fatte = { operazione: number | null; voci: VoceAnteprima[] };
/** Perché una voce non è tornata a posto, o non è stata eliminata. */
export type Resta = 'posto-occupato' | 'senza-cartella' | 'svuotato' | 'occupato' | 'senza-permesso' | 'altro-disco' | 'non-riuscito' | 'senza-registro' | 'interrotto';
export type Tornate = {
  voci: { id: number; nome: string; peso: number; resta: Resta | null }[];
  /** I byte liberi in più, misurati. Manca se non si sa. */
  liberati: number | null;
};
export type VoceRegistro = {
  id: number;
  nome: string;
  /** Dove stava. */
  via: string;
  /** Nessuna regola la riconosce: è dell'utente. */
  tua: boolean;
  /** Tolta disinstallando quest'app. */
  app?: string | null;
  peso: number;
  stato: 'nel-cestino' | 'saltato' | 'rimesso' | 'elimino' | 'eliminato' | 'svuotato' | 'non-so';
  salto: Salto | null;
  /** Secondi dal 1970, dell'ultimo cambiamento. */
  quando: number;
};
export type Operazione = { numero: number; quando: number; voci: VoceRegistro[] };
/** Dalla più recente. `ricominciato`: quello di prima era rovinato, ed è stato messo da parte. */
export type Registro = { ricominciato: boolean; operazioni: Operazione[]; /** Le voci all'avvio spente e riaccese. */ avvio: CambioAvvio[] };
export type CambioAvvio = { numero: number; quando: number; nome: string; etichetta: string; /** È stata riaccesa. */ accesa: boolean; riaccendibile: boolean };
export type VoceAvvio = {
  id: number;
  /** L'app di cui è, o il nome con cui il sistema la conosce. */
  nome: string;
  etichetta: string;
  da: 'tua' | 'di-tutti' | 'sistema';
  /** `null`: non si sa. */
  accesa: boolean | null;
  spegnibile: boolean;
  dove: string;
};
export type ElencoAvvio = { /** Va rimandato con ogni richiesta. */ elenco: number; sistema: string; voci: VoceAvvio[] };
export type Grandi = {
  analisi: number;
  voci: { id: number; nome: string; via: string; peso: number; modificata: number }[];
  sincronizzati: [quanti: number, peso: number];
};
/** Cosa si può togliere con lo strumento di chi l'ha fatto: non passa dal Cestino. */
export type Toglie = 'simulatore' | 'sistema' | 'immagine' | 'cache';
type Stima = 'almeno' | 'fino-a' | null;
export type RigaStrumento = {
  id: number;
  regola: string;
  /** Cosa toglie il tasto. Manca se si vede e basta. */
  toglie: Toglie | null;
  /** Perché una cosa che di solito si può togliere adesso non si può. */
  nota: 'acceso' | 'piu-nomi' | null;
  livello: 'verde' | 'giallo' | 'rosso';
  /** Manca se basta `cosa`. */
  nome: string | null;
  cosa: string;
  chi: string;
  seTolgo: string;
  consiglio: Consiglio['cosa'];
  perche: string;
  /** Quante cose ci sono in questa riga. Zero se non si sa. */
  quante: number;
  /** Manca se non si sa. */
  peso: number | null;
  /** Il peso è il minimo, o il massimo. Manca se è esatto. */
  stima: Stima;
  quando: number | null;
};
export type Strumenti = {
  /** Va rimandata insieme alla riga: vale una volta sola. */
  lettura: number;
  gruppi: { chi: string; stato: 'letto' | 'spento' | 'non-risponde'; /** Quelle dello strumento, se non risponde. */ parole: string; righe: RigaStrumento[] }[];
};
/** Perché lo strumento non l'ha tolta. */
export type Rifiuto = 'in-uso' | 'sparita' | 'cambiata' | 'spento' | 'non-risponde' | 'resta' | 'lento' | 'altro' | 'interrotta';
export type Andata = { esito: 'tolta' | 'rimasta' | 'non-so'; perche: Rifiuto | null; parole: string; /** Misurati. Manca se non si sa. */ liberati: number | null };
export type VoceStrumento = { numero: number; quando: number; toglie: Toglie; nome: string; chi: string; peso: number | null; stima: Stima; stato: Andata['esito']; perche: Rifiuto | null; parole: string; liberati: number | null };
/** Dalla più recente. */
export type StoriaStrumenti = { ricominciato: boolean; voci: VoceStrumento[] };
/** Come vanno gli aggiornamenti: l'unica cosa per cui Orbita usa la rete. */
export type Aggiornamenti = {
  versione: string;
  daSola: boolean;
  passo:
    | { fa: 'assente' | 'fermo' | 'cerca' }
    | { fa: 'trovata' | 'scarica' | 'pronta'; nuova: string }
    | { fa: 'non-riuscito'; perche: 'rete' | 'firma' | 'cartella' | 'installazione' | 'smesso' };
  /** Secondi dal 1970. Manca se non è ancora riuscito, da quando l'app è aperta. */
  controllato: number | null;
};
export type Scansione = Omit<Avanzamento, 'dove' | 'gruppi'> & { logica: number; soloCloud: number; riservate: number; ms: number; annullata: boolean; lettore: string; thread: number };
export type Passo = [nome: string, ms: number];
/** Quello che il motore ha tenuto da parte mentre la finestra era chiusa. */
export type Pronta = { avvioMs: number | null; passi: Passo[]; riposo: Consumi[]; tenuto: string | null };

/** Un'app installata. `peso` lo dice subito Windows; sul Mac arriva con [`Pesata`]. */
export type AppRiga = { id: number; nome: string; versione: string; editore: string; peso: number | null };
export type ElencoApp = { /** Va rimandato con ogni richiesta. */ elenco: number; sistema: string; app: AppRiga[] };
/** Quello che di un'app si sa solo guardandola. */
export type Pesata = { id: number; peso: number | null; /** Pesa almeno così. */ parziale: boolean; /** Secondi dal 1970. */ usata: number | null; editore: string | null; /** PNG in base64. */ icona: string | null };
export type CosaApp = 'app' | 'cache' | 'registri' | 'finestre' | 'dati' | 'impostazioni' | 'contenitore' | 'web' | 'avvio';
export type Scheda = {
  nome: string;
  via: string;
  /** Sul Mac: l'app (`n` zero) e quello che ha lasciato. */
  voci: { n: number; cosa: CosaApp; via: string; peso: number; parziale: boolean; proposto: boolean }[];
  /** Altre copie della stessa app: finché ci sono, i file restano. */
  altre: string[];
  /** Sul Mac: il programma di rimozione che l'app porta con sé. */
  disinstallatore: string | null;
  /** Su Windows: il comando che verrà avviato. */
  comando: string | null;
};
/** Com'è andata dopo il programma di rimozione. */
export type Rimasta = { rimossa: boolean; /** Windows: la cartella di installazione, se c'è ancora. */ cartella: string | null; /** Orbita può spostare nel Cestino quello che è rimasto. */ si_puo: boolean; /** Sul Mac: le voci della scheda che ci sono ancora. */ restano: number[] };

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
/** `analisi` è quando è stata fatta: se intanto ce n'è una più nuova la risposta è un errore, mai un'altra cartella. */
export const ramo = (analisi: number, id: number, strati: number) => invoke<Ramo>('ramo', { analisi, id, strati });
export const cambiamenti = (analisi: number) => invoke<Cambiamenti | null>('cambiamenti', { analisi });
export const pulizia = () => invoke<Pulizia | null>('pulizia');
/** Perché questa voce non si può eliminare, o `null` se si può. Subito: cosa contiene lo guarda l'anteprima. */
export const eliminabile = (analisi: number, id: number) => invoke<Salto | null>('eliminabile', { analisi, id });
/** Riguarda sul disco le voci scelte, senza toccarle. Risponde `null` se è stata annullata. */
export const anteprima = (analisi: number, scelti: number[]) => invoke<Anteprima | null>('anteprima', { analisi, scelti });
/** I file grandi dell'utente: nessuna regola li riconosce. */
export const grandi = () => invoke<Grandi | null>('grandi');
export const registro = () => invoke<Registro>('registro');
export const apriCestino = () => invoke<void>('apri_cestino');
/** Cosa hanno Docker, Xcode e il Finder. Può metterci qualche secondo. */
export const strumenti = () => invoke<Strumenti>('strumenti');
/** Toglie per sempre una riga di quella lettura. Una volta cominciato non si interrompe. */
export const usaStrumento = (lettura: number, riga: number) => invoke<Andata>('usa_strumento', { lettura, riga });
/** `chiarisci`: prima chiede com'è finito quello che era rimasto a metà, e può metterci. */
export const storiaStrumenti = (chiarisci: boolean) => invoke<StoriaStrumenti>('storia_strumenti', { chiarisci });
export const apriBackup = () => invoke<void>('apri_backup');
export const via = (analisi: number, id: number) => invoke<string | null>('via', { analisi, id });
export const computer = () => invoke<Computer>('computer');
export const consumi = () => invoke<Consumi>('consumi');
export const pausa = (si: boolean) => invoke<void>('pausa', { si });
export const annulla = () => invoke<void>('annulla');
export const tieni = (cosa: string) => invoke<void>('tieni', { cosa });
/** Chiude la finestra, misura e la riapre: la pagina riparte da capo. */
export const riposa = () => invoke<void>('riposa');

/** `cambia` riceve lo stato di adesso, e poi ogni cambiamento. */
export function seguiAggiornamenti(cambia: (a: Aggiornamenti) => void) {
  const canale = new Channel<Aggiornamenti>();
  canale.onmessage = cambia;
  return invoke<void>('aggiornamenti', { canale });
}
export const aggiornaDaSola = (si: boolean) => invoke<void>('aggiorna_da_sola', { si });
/** Cerca e, se c'è, scarica: a interruttore spento solo se è `voluta`. Non installa. */
export const cercaAggiornamenti = (voluta: boolean) => invoke<void>('cerca_aggiornamenti', { voluta });
/** Chiude l'app, installa la versione già scaricata e la riapre. */
export const aggiornaAdesso = () => invoke<void>('aggiorna_adesso');

export const avvioElenco = () => invoke<ElencoAvvio>('avvio_elenco');
/** Spegne o riaccende, dal prossimo accesso. */
export const avvioCambia = (elenco: number, id: number, accesa: boolean) => invoke<void>('avvio_cambia', { elenco, id, accesa });
/** `numero` è quello di un cambio del Registro. */
export const avvioRiaccendi = (numero: number) => invoke<void>('avvio_riaccendi', { numero });
export const avvioImpostazioni = () => invoke<void>('avvio_impostazioni');

export const appElenco = () => invoke<ElencoApp>('app_elenco');
/** Pesa le app una alla volta; finisce quando le ha viste tutte, o quando si chiede un elenco nuovo. */
export function appPesa(elenco: number, arrivata: (p: Pesata) => void) {
  const canale = new Channel<Pesata>();
  canale.onmessage = arrivata;
  return invoke<void>('app_pesa', { elenco, canale });
}
export const appScheda = (elenco: number, id: number) => invoke<Scheda>('app_scheda', { elenco, id });
/** Come `anteprima`: si conferma con `esegui`. `scelti` sono i numeri delle voci della scheda. */
export const appAnteprima = (elenco: number, id: number, scelti: number[]) => invoke<Anteprima | null>('app_anteprima', { elenco, id, scelti });
export const appMostra = (elenco: number, id: number) => invoke<void>('app_mostra', { elenco, id });
export const appRimozione = (elenco: number, id: number) => invoke<void>('app_rimozione', { elenco, id });
export const appControlla = (elenco: number, id: number) => invoke<Rimasta>('app_controlla', { elenco, id });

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

/** `avanza` riceve quante voci sono fatte. `annulla` ferma il lavoro alla fine di quella in corso. */
function lavora<T>(comando: string, cosa: Record<string, number>, avanza: (fatte: number) => void) {
  const canale = new Channel<number>();
  canale.onmessage = avanza;
  return invoke<T>(comando, { ...cosa, canale });
}
export type TipoDownload = 'cartella' | 'installer' | 'archivio' | 'documento' | 'immagine' | 'video' | 'audio' | 'altro';
export type VoceDownload = {
  id: number;
  nome: string;
  via: string;
  tipo: TipoDownload;
  peso: number;
  /** Non si è potuto pesare tutto. */
  parziale: boolean;
  /** Secondi dal 1970, zero se non si sa. */
  arrivato: number;
  sito: string | null;
  /** L'app installata di cui sembra l'installer. */
  installerDi: string | null;
  /** Perché da qui non si toglie. */
  fermo: Salto | null;
  /** C'è un file identico da un'altra parte, secondo l'ultima ricerca di doppioni. */
  haUnaCopia?: boolean;
};
export type ElencoDownload = {
  /** Da rimandare con l'anteprima: i numeri delle voci valgono solo per questo elenco. */
  elenco: number;
  cartella: string;
  /** Il sistema non lascia leggere la cartella. */
  negato: boolean;
  incompleto: boolean;
  voci: VoceDownload[];
};
/** Cosa c'è in Download, dal più pesante. `null` se intanto è stata chiesta un'altra lettura. */
export const download = () => invoke<ElencoDownload | null>('download_elenco');
/** La pagina è stata lasciata: il motore smette di leggere. */
export const downloadBasta = () => invoke<void>('download_basta').catch(() => {});
/** Come `anteprima`: si conferma con `esegui`. */
export const downloadAnteprima = (elenco: number, scelti: number[]) => invoke<Anteprima | null>('download_anteprima', { elenco, scelti });
export type CopiaDoppione = {
  id: number;
  nome: string;
  via: string;
  cartella: string;
  /** Secondi dal 1970. */
  modificata: number;
  inDownload: boolean;
  sincronizzata: boolean;
  /** Occupa spazio una volta sola insieme a un'altra copia del gruppo. */
  condivide: boolean;
};
export type ElencoDoppioni = {
  /** Da rimandare con l'anteprima: i numeri delle copie valgono solo per questa ricerca. */
  elenco: number;
  /** La ricerca è stata fermata prima della fine. */
  annullata: boolean;
  /** Cartelle dove non si è potuto guardare. */
  nonViste: string[];
  /** Quante cartelle e file non si sono lasciati leggere. */
  nonLetti: number;
  /** Dal gruppo che libera di più; in ognuno le copie dalla più vecchia. */
  gruppi: { peso: number; copie: CopiaDoppione[] }[];
};
export type Letti = { letti: number; daLeggere: number };
/** `null` se non c'è un'analisi da cui prendere i file. Si ferma con `pausa` e `annulla`. */
export function doppioniCerca(avanza: (a: Letti) => void) {
  const canale = new Channel<Letti>();
  canale.onmessage = avanza;
  return invoke<ElencoDoppioni | null>('doppioni_cerca', { canale });
}
/** L'ultima ricerca senza quello che non c'è più, o `null` se non si è mai cercato. */
export const doppioniElenco = () => invoke<ElencoDoppioni | null>('doppioni_elenco');
/** Come `anteprima`: si conferma con `esegui`. */
export const doppioniAnteprima = (elenco: number, scelti: number[]) => invoke<Anteprima | null>('doppioni_anteprima', { elenco, scelti });
/** Porta nel Cestino quello che c'era in questa anteprima, e nient'altro. */
export const esegui = (piano: number, avanza: (fatte: number) => void) => lavora<Fatte>('esegui', { piano }, avanza);
export const rimetti = (operazione: number, avanza: (fatte: number) => void) => lavora<Tornate>('rimetti', { operazione }, avanza);
/** Per sempre, e solo quello che questa operazione ha messo nel Cestino. */
export const elimina = (operazione: number, avanza: (fatte: number) => void) => lavora<Tornate>('elimina', { operazione }, avanza);
