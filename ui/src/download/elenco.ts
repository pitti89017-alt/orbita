/** Quello che c'è in Download, e le sue parole. Qui non c'è niente di grafico: si prova da solo. */
import { nomeVisibile } from '../disco/testi';
import type { Anteprima, TipoDownload, VoceDownload } from '../motore';
import { perche } from '../pulizia/testi';

export type Voce = VoceDownload & { /** Per la colonna della data. */ modificata: number };
export type Filtro = 'tutti' | 'installer' | 'archivio' | 'documento' | 'media' | 'cartella' | 'altro';

const FILTRI: [Filtro, string][] = [['tutti', 'Tutti'], ['installer', 'Installer'], ['archivio', 'Archivi'], ['documento', 'Documenti'], ['media', 'Foto e video'], ['cartella', 'Cartelle'], ['altro', 'Altro']];
const GRUPPO: Record<TipoDownload, Filtro> = { installer: 'installer', archivio: 'archivio', documento: 'documento', immagine: 'media', video: 'media', cartella: 'cartella', audio: 'altro', altro: 'altro' };

const NOMI: Record<TipoDownload, string> = { cartella: 'Cartella', installer: 'Installer', archivio: 'Archivio', documento: 'Documento', immagine: 'Immagine', video: 'Video', audio: 'Audio', altro: 'File' };
export const COSE: Record<TipoDownload, string> = { cartella: 'Una cartella', installer: 'Un installer o un’immagine disco', archivio: 'Un archivio compresso', documento: 'Un documento', immagine: 'Un’immagine', video: 'Un video', audio: 'Un file audio', altro: 'Un file' };

/** Dopo quanti secondi un download è «vecchio». */
const VECCHIO = 30 * 86_400;

export const unite = (voci: VoceDownload[]): Voce[] =>
  voci.map(v => ({ ...v, nome: nomeVisibile(v.nome), via: nomeVisibile(v.via), installerDi: v.installerDi && nomeVisibile(v.installerDi), modificata: v.arrivato }));

/** I tipi per cui c'è almeno una voce. */
export const presenti = (voci: Voce[]) => FILTRI.filter(([f]) => f === 'tutti' || voci.some(v => GRUPPO[v.tipo] === f));

/** `adesso` in secondi. Di una voce senza data non si può dire che è vecchia. Si cerca nel nome, nel sito e nell’app: la cartella è la stessa per tutti. */
export function filtra(voci: Voce[], filtro: Filtro, vecchi: boolean, testo: string, adesso: number): Voce[] {
  const q = testo.trim().toLowerCase();
  return voci.filter(v => (filtro === 'tutti' || GRUPPO[v.tipo] === filtro) && (!vecchi || (v.arrivato > 0 && adesso - v.arrivato > VECCHIO)) && (!q || [v.nome, v.sito, v.installerDi].some(t => t?.toLowerCase().includes(q))));
}

/** La scritta sotto il nome: la cosa più utile da sapere. */
export function sotto(v: Voce): string {
  if (v.fermo) return perche(v.fermo);
  if (v.installerDi) return `Installer di ${v.installerDi}, che hai già`;
  if (v.haUnaCopia) return 'Ha una copia identica';
  if (v.sito) return `da ${v.sito}`;
  return v.parziale ? `${NOMI[v.tipo]}, pesata solo in parte` : NOMI[v.tipo];
}

/** L’anteprima ha trovato la cartella diversa da com’è in elenco: l’elenco va riletto. */
export const superato = (a: Anteprima | null) => !!a?.voci.some(v => v.salto?.perche === 'cambiato' || v.salto?.perche === 'sparito' || v.salto?.perche === 'copia-cambiata');
