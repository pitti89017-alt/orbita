/** I file grandi dell'utente, e le loro parole. Qui non c'è niente di grafico: si prova da solo. */
import { intero, nomeVisibile } from '../disco/testi';
import { peso } from '../misure';
import type { Grandi } from '../motore';

export type Tipo = 'video' | 'archivio';
export type Filtro = 'tutti' | Tipo;
export type Voce = { id: number; nome: string; /** La cartella in cui sta. */ dove: string; via: string; peso: number; modificata: number; tipo: Tipo | null };

const TIPI: Record<Tipo, string[]> = {
  video: ['mp4', 'm4v', 'mov', 'mkv', 'avi', 'webm', 'wmv', 'flv', 'mpg', 'mpeg', 'm2ts', 'mts', 'vob', 'mxf', 'braw'],
  archivio: ['zip', 'rar', '7z', 'tar', 'gz', 'tgz', 'bz2', 'xz', 'zst', 'dmg', 'iso', 'img', 'pkg', 'xip'],
};

export function tipo(nome: string): Tipo | null {
  const punto = nome.lastIndexOf('.');
  const estensione = punto > 0 ? nome.slice(punto + 1).toLowerCase() : '';
  return (Object.keys(TIPI) as Tipo[]).find(t => TIPI[t].includes(estensione)) ?? null;
}

export const cartella = ({ nome, via }: { nome: string; via: string }) => via.slice(0, -nome.length - 1);

export const unite = ({ voci }: Grandi): Voce[] =>
  voci.map(v => ({ ...v, nome: nomeVisibile(v.nome), dove: nomeVisibile(cartella(v)), via: nomeVisibile(v.via), tipo: tipo(v.nome) }));

export function filtra(voci: Voce[], filtro: Filtro, testo: string): Voce[] {
  const q = testo.trim().toLowerCase();
  return voci.filter(v => (filtro === 'tutti' || v.tipo === filtro) && (!q || v.via.toLowerCase().includes(q)));
}

export function sincronizzati([quanti, byte]: Grandi['sincronizzati']): string {
  if (!quanti) return '';
  return quanti === 1
    ? `Un altro file grande (${peso(byte)}) è in una cartella sincronizzata. Orbita non lo tocca: sparirebbe anche dagli altri computer.`
    : `Altri ${intero(quanti)} file grandi (${peso(byte)}) sono in cartelle sincronizzate. Orbita non li tocca: sparirebbero anche dagli altri computer.`;
}
