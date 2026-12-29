import { durata, type Fluidita, peso } from '../misure';
import { quanti } from '../disco/testi';
import type { Computer, Consumi, Passo, Pulizia, Scansione } from '../motore';
import { somma } from '../pulizia/elenco';
import { LIVELLI } from '../pulizia/testi';

export type Risultati = {
  computer: Computer | null;
  /** Nome della scheda grafica: se disegna il processore al suo posto, la fluidità misurata non conta. */
  grafica: string | null;
  avvioMs: number | null;
  /** Dall'apertura della pagina delle prove alla prima immagine della mappa 3D. */
  mappaMs: number | null;
  passi: Passo[];
  fluidita: Fluidita | null;
  /** La fluidità è misurata sull'analisi del computer, non su un disco inventato. */
  discoVero: boolean;
  aperta: Consumi | null;
  /** A finestra chiusa, una misura dopo l'altra: conta l'ultima. */
  riposo: Consumi[];
  scansioni: Scansione[];
};

export type Riga = { nome: string; valore: string | null; nota: string; esito: 'bene' | 'oltre' | null };

export const VUOTI: Risultati = { computer: null, grafica: null, avvioMs: null, mappaMs: null, passi: [], fluidita: null, discoVero: false, aperta: null, riposo: [], scansioni: [] };

const intero = (n: number) => Math.round(n).toLocaleString('it-IT', { useGrouping: 'always' });
const cifra = (n: number) => n.toLocaleString('it-IT', { maximumFractionDigits: 1 });
const giudizio = (x: number | null | undefined, limite: number) => (x == null ? null : x <= limite ? 'bene' : 'oltre');

/** I limiti sono quelli della specifica: avvio sotto 1 secondo, a riposo meno di 150 MB e processore quasi fermo, 60 fotogrammi. */
export function righe({ avvioMs, mappaMs, fluidita: f, discoVero, aperta, riposo, scansioni }: Risultati): Riga[] {
  const quieta = riposo.at(-1);
  const appena = riposo.length > 1 ? riposo[0] : null;
  const fluida = f?.alSecondo != null && f.lenti != null ? f.alSecondo >= 55 && f.lenti <= 0.05 : null;
  const scansione = (nome: string, s: Scansione | undefined, nota: string): Riga => ({
    nome,
    valore: !s ? null : s.annullata ? 'Annullata' : durata(s.ms),
    nota: s && !s.annullata
      ? `${intero(s.file)} file e ${intero(s.cartelle)} cartelle, ${intero(((s.file + s.cartelle) * 1000) / s.ms)} al secondo, ${peso(s.occupata)} occupati, ${intero(s.illeggibili)} cartelle non leggibili${s.riservate ? `, di cui ${intero(s.riservate)} protette da macOS` : ''}`
      : nota,
    esito: null,
  });
  return [
    { nome: 'Avvio', valore: avvioMs == null ? null : durata(avvioMs), nota: 'Dal lancio alla pagina visibile. Limite: 1 secondo', esito: giudizio(avvioMs, 1000) },
    { nome: 'Comparsa della mappa', valore: mappaMs == null ? null : durata(mappaMs), nota: 'Da quando si apre questa pagina alla prima immagine 3D', esito: null },
    {
      nome: 'Mappa 3D',
      valore: f?.alSecondo == null ? null : `${intero(f.alSecondo)} al secondo`,
      nota: f?.peggiore == null ? 'Fotogrammi durante gli zoom. Obiettivo: 60' : `Fotogrammi durante gli zoom, con ${discoVero ? 'il tuo disco' : 'un disco inventato'}. Il più lento: ${durata(f.peggiore)}. Obiettivo: 60`,
      esito: fluida === null ? null : fluida ? 'bene' : 'oltre',
    },
    scansione('Prima scansione', scansioni[0], 'La tua cartella personale, letta dal disco'),
    scansione('Seconda scansione', scansioni[1], 'La stessa, quando il sistema la ricorda già'),
    { nome: 'Memoria a finestra aperta', valore: aperta && peso(aperta.totale), nota: 'Nessun limite scritto: serve a saperlo', esito: null },
    { nome: 'Memoria a finestra chiusa', valore: quieta ? peso(quieta.totale) : null, nota: `${appena ? `Dopo 45 secondi. Appena chiusa: ${peso(appena.totale)}. ` : ''}Limite: 150 MB`, esito: giudizio(quieta?.totale, 150e6) },
    { nome: 'Processore a finestra chiusa', valore: quieta ? `${cifra(quieta.cpu)}%` : null, nota: `Di un solo nucleo${quieta ? `, di cui ${cifra(quieta.cpuProgramma)}% di Orbita` : ''}. ${appena ? `Appena chiusa: ${cifra(appena.cpu)}%, di cui ${cifra(appena.cpuProgramma)}% di Orbita. ` : ''}Limite: 1%`, esito: giudizio(quieta?.cpu, 1) },
  ];
}

const chiLavora = (quando: string, { risvegli, fili }: Consumi) =>
  risvegli == null
    ? []
    : [`${quando}: ${cifra(risvegli)} risvegli al secondo, ${fili.length ? `lavorano ${fili.map(([nome, cpu]) => `${nome} ${cifra(cpu)}%`).join(', ')}` : 'non lavora nessuna parte di Orbita'}`];

/** Quanto propone ogni regola, dalla più pesante. Si leggono solo i nomi delle regole: quelli delle voci sono di chi usa il computer. */
function perRegola(p: Pulizia | null | undefined): string[] {
  if (!p) return [`Pulizia: ${p === null ? 'nessuna analisi' : 'elenco non letto'}`];
  const gruppi = p.regole.map((r, i) => ({ ...r, voci: p.voci.filter(v => v.regola === i) })).filter(g => g.voci.length);
  const elementi = (voci: { peso: number }[]) => `${quanti(voci.length, 'elemento', 'elementi')}, ${peso(somma(voci))}`;
  const verdi = gruppi.filter(g => g.livello === 'verde').flatMap(g => g.voci);
  return [
    `Pulizia: ${p.voci.length ? `${elementi(p.voci)}, di cui ${peso(somma(verdi))} si ricreano da soli` : 'niente da togliere'}`,
    ...(p.voci.length ? [`Consigli: ${(['togli', 'guarda', 'tieni'] as const).map(c => {
      const voci = p.voci.filter(v => v.consiglio.cosa === c);
      return `${{ togli: 'da togliere', guarda: 'da guardare', tieni: 'da tenere' }[c]} ${voci.length ? elementi(voci) : 'niente'}`;
    }).join('; ')}`] : []),
    ...(p.incompleta ? ['Attenzione: analisi di una versione precedente, nell’elenco può mancare qualcosa'] : []),
    ...gruppi.sort((a, b) => somma(b.voci) - somma(a.voci)).map(g => `${g.nome}, ${LIVELLI[g.livello].nome.toLowerCase()}: ${elementi(g.voci)}`),
  ];
}

/** Il riassunto da incollare. Non contiene nomi di file, cartelle o persone. `pulizia`: `null` se non c'è ancora un'analisi. */
export function testo(r: Risultati, pulizia?: Pulizia | null): string {
  const c = r.computer;
  return [
    `Orbita ${c?.versione ?? ''}, prove tecniche`.trim(),
    ...(c ? [`${c.sistema}, ${c.processore}, ${c.nuclei} nuclei, ${Math.round(c.memoria / 2 ** 30)} GB di memoria`] : []),
    `Scheda grafica: ${r.grafica ?? 'non indicata'}`,
    ...(c && !c.ottimizzata ? ['Attenzione: versione di sviluppo, i tempi non valgono'] : []),
    '',
    ...righe(r).map(x => `${x.nome}: ${x.valore ?? 'non misurato'} (${x.nota})`),
    ...(r.passi.length ? [`Passi dell'avvio: ${r.passi.map(([nome, ms]) => `${nome} ${ms} ms`).join(', ')}`] : []),
    ...(r.riposo.length > 1 ? chiLavora('Appena chiusa', r.riposo[0]!) : []),
    ...(r.riposo.length ? chiLavora('A riposo', r.riposo.at(-1)!) : []),
    ...r.scansioni.slice(0, 1).map(s => `Lettura ${s.lettore}, ${s.thread} thread, ${intero(s.soloCloud)} file solo nel cloud`),
    ...(r.aperta?.stima ? ['La memoria della finestra è una stima: macOS non dice a quale app appartengono quei processi'] : []),
    '',
    ...perRegola(pulizia),
  ].join('\n');
}
