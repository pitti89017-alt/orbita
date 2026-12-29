import { expect, test } from 'vitest';
import type { Aggiornamenti } from '../motore';
import { racconto, voceNav } from './testi';

const A: Aggiornamenti = { versione: '0.3.1', daSola: true, passo: { fa: 'fermo' }, controllato: null };
const con = (cosa: Partial<Aggiornamenti>) => racconto({ ...A, ...cosa });

test('non dice che è l’ultima versione se non l’ha controllato', () => {
  expect(con({})).toBe('Non ho ancora controllato se ce n’è una più nuova.');
  expect(con({ controllato: 1 })).toMatch(/^È la più nuova\. Ultimo controllo/);
});

test('ogni passo ha la sua frase', () => {
  expect(con({ passo: { fa: 'cerca' } })).toBe('Controllo se ce n’è una più nuova.');
  expect(con({ passo: { fa: 'scarica', nuova: '0.4.0' } })).toBe('C’è la 0.4.0. La sto scaricando.');
  expect(con({ passo: { fa: 'pronta', nuova: '0.4.0' } })).toBe('La 0.4.0 è pronta. Si installa da sola quando chiudi Orbita.');
  expect(con({ passo: { fa: 'assente' } })).toContain('non si aggiorna da sola');
  for (const perche of ['rete', 'firma', 'cartella', 'installazione', 'smesso'] as const) expect(con({ passo: { fa: 'non-riuscito', perche } })).toBeTruthy();
});

test('a interruttore spento non promette di fare da sola, e non nasconde che ce n’è una più nuova', () => {
  const spenta = { daSola: false };
  const t = con({ ...spenta, passo: { fa: 'trovata', nuova: '0.4.0' }, controllato: 1 });
  expect(t).toBe('C’è la 0.4.0. Non l’ho scaricata, perché non vuoi che mi aggiorni da sola.');
  expect(con({ passo: { fa: 'trovata', nuova: '0.4.0' } })).toBe('C’è la 0.4.0.');
  for (const perche of ['rete', 'installazione'] as const) {
    expect(con({ passo: { fa: 'non-riuscito', perche } })).toContain('Riprovo da sola');
    expect(con({ ...spenta, passo: { fa: 'non-riuscito', perche } })).not.toContain('da sola');
  }
});

test('quando ha smesso di provarci lo dice, e dice dove scaricarla', () => {
  const t = con({ passo: { fa: 'non-riuscito', perche: 'smesso' } });
  expect(t).toContain('ho smesso di riprovare');
  expect(t).toContain('github.com/pitti89017-alt/orbita/releases');
});

test('una firma sbagliata si dice chiaramente, e non si dà la colpa alla rete', () => {
  const t = con({ passo: { fa: 'non-riuscito', perche: 'firma' } });
  expect(t).toContain('non è firmata');
  expect(t).toContain('non l’ho installata');
  expect(t).not.toContain('Internet');
});

test('nella barra si nota solo quando c’è da fare qualcosa', () => {
  expect(voceNav(A)).toEqual({ testo: 'Versione 0.3.1', luce: false });
  expect(voceNav({ ...A, passo: { fa: 'scarica', nuova: '0.4.0' } })).toEqual({ testo: 'Versione 0.3.1', luce: false });
  expect(voceNav({ ...A, passo: { fa: 'non-riuscito', perche: 'rete' } })).toEqual({ testo: 'Versione 0.3.1', luce: false });
  expect(voceNav({ ...A, daSola: false, passo: { fa: 'trovata', nuova: '0.4.0' } })).toEqual({ testo: 'Versione 0.3.1', luce: false });
  expect(voceNav({ ...A, passo: { fa: 'pronta', nuova: '0.4.0' } })).toEqual({ testo: 'Versione nuova pronta', luce: true });
  // Chi la tiene nei Download non si aggiornerebbe mai, e non lo saprebbe.
  expect(voceNav({ ...A, passo: { fa: 'non-riuscito', perche: 'cartella' } })).toEqual({ testo: 'Non può aggiornarsi', luce: true });
  for (const perche of ['firma', 'installazione', 'smesso'] as const) expect(voceNav({ ...A, passo: { fa: 'non-riuscito', perche } })).toEqual({ testo: 'Non si è aggiornata', luce: true });
});
