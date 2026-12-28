import { afterEach, expect, test, vi } from 'vitest';
import type { Disco3D } from './disco3d';
import { provaFluidita } from './fluidita';
import { alberoDiProva } from './albero-di-prova';

afterEach(() => vi.unstubAllGlobals());

const ferma = { inMovimento: false } as Disco3D;
function fotogrammi() {
  let ora = 0;
  vi.stubGlobal('requestAnimationFrame', (f: (t: number) => void) => (setTimeout(() => f((ora += 16)), 0), 1));
}

test('se il motore non apre una cartella la prova si ferma, non risulta fluida', async () => {
  fotogrammi();
  const radice = alberoDiProva();
  const apri = async (n: { id: number | null }) => {
    if (n.id !== radice.id) throw new Error('cartella sparita');
  };
  await expect(provaFluidita(ferma, radice, apri)).rejects.toThrow('cartella sparita');
});

test('conta anche i fotogrammi in cui il motore sta rispondendo', async () => {
  fotogrammi();
  const radice = alberoDiProva();
  let aperte = 0;
  const f = await provaFluidita(ferma, radice, async () => {
    aperte++;
    await new Promise(r => setTimeout(r, 30));
  });
  expect(aperte).toBeGreaterThan(4);
  expect(f.alSecondo).not.toBeNull();
});
