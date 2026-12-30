import { afterEach, describe, expect, it, vi } from 'vitest';
import { almeno, daScaricare, PAGINA_RILASCI, ultimaVersione } from './versione';

const rispondi = (json: unknown, file = 302) =>
  vi.stubGlobal('fetch', vi.fn(async (_: string, o?: RequestInit) => (o?.method === 'HEAD' ? new Response(null, { status: file }) : Response.json(json))));
afterEach(() => vi.unstubAllGlobals());

describe('download', () => {
  it('manda al file dell’ultima versione', async () => {
    rispondi({ version: '0.5.0' });
    expect(await daScaricare('mac')).toBe('https://github.com/pitti89017-alt/orbita/releases/download/v0.5.0/Orbita_0.5.0.dmg');
    expect(await daScaricare('windows')).toBe('https://github.com/pitti89017-alt/orbita/releases/download/v0.5.0/Orbita_0.5.0-setup.exe');
  });
  it('manda alla pagina dei rilasci se il file non c’è', async () => {
    rispondi({ version: '0.5.0' }, 404);
    expect(await daScaricare('mac')).toBe(PAGINA_RILASCI);
  });
  it('manda alla pagina dei rilasci se GitHub non risponde', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('rete'); }));
    expect(await daScaricare('windows')).toBe(PAGINA_RILASCI);
  });
  it.each(['../../altro', '0.5', '', 5, null])('non si fida di una versione strana: %s', async version => {
    rispondi({ version });
    expect(await ultimaVersione()).toBeNull();
  });
});

it('confronta le versioni come numeri', () => {
  expect(almeno('0.4.0', '0.5.0')).toBe(false);
  expect(almeno('0.5.0', '0.5.0')).toBe(true);
  expect(almeno('0.10.0', '0.5.0')).toBe(true);
  expect(almeno('1.0.0', '0.5.0')).toBe(true);
  expect(almeno(null, '0.5.0')).toBe(false);
});
