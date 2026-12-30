/**
 * Porta nel sito la mappa dell'app, così com'è: `npm run mappa`. Da rifare quando la mappa dell'app cambia.
 * I file copiati non si modificano a mano: quello che serve solo al sito sta in altri file.
 */
import { cp, mkdir, readFile, writeFile } from 'node:fs/promises';

const da = new URL('../../ui/src/', import.meta.url);
const a = new URL('../src/dallapp/', import.meta.url);
const NOTA = '// Copiato da ui/src con «npm run mappa»: non modificare qui.\n';

await mkdir(new URL('mappa/', a), { recursive: true });
for (const f of ['misure.ts', 'mappa/anelli.ts', 'mappa/curva.ts', 'mappa/disco3d.ts', 'mappa/disegno.ts', 'mappa/etichetta.ts', 'mappa/nodo.ts', 'mappa/passaggio.ts', 'mappa/rettangoli.ts', 'mappa/settore.ts']) {
  // Next dà alle immagini un oggetto e non un indirizzo: passano da un file del sito.
  const testo = (await readFile(new URL(f, da), 'utf8')).replace(/import (\w+) from '\.\/(\w+)\.jpg';/g, "import { $2 as $1 } from '../../mappa/immagini';");
  await writeFile(new URL(f, a), NOTA + testo);
}
for (const f of ['pietra.jpg', 'rilievo.jpg']) await cp(new URL(`mappa/${f}`, da), new URL(`mappa/${f}`, a));

// Dal motore serve solo la forma di una voce.
const motore = await readFile(new URL('motore.ts', da), 'utf8');
const tipi = ['Livello', 'VoceVista'].map(t => motore.match(new RegExp(`export type ${t} = [^]*?;\\n(?=[/e])`))?.[0]);
if (tipi.some(t => !t)) throw new Error('In ui/src/motore.ts non trovo più Livello o VoceVista.');
await writeFile(new URL('motore.ts', a), NOTA + tipi.join('\n'));
