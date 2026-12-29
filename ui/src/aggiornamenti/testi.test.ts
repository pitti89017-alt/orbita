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
  for (const perche of ['rete', 'firma', 'cartella', 'installazione'] as const) expect(con({ passo: { fa: 'non-riuscito', perche } })).toBeTruthy();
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
  expect(voceNav({ ...A, passo: { fa: 'pronta', nuova: '0.4.0' } })).toEqual({ testo: 'Versione nuova pronta', luce: true });
});
