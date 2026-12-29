import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vitest';
import type { Aggiornamenti as Stato } from '../motore';
import { Dentro } from './Aggiornamenti';

const STATO: Stato = { versione: '0.3.1', daSola: true, passo: { fa: 'fermo' }, controllato: 1 };
const niente = () => {};
const foglio = (cosa: Partial<Stato>, errore: string | null = null) =>
  renderToStaticMarkup(<Dentro stato={{ ...STATO, ...cosa }} errore={errore} daSola={niente} cerca={niente} adesso={niente} />);

test('dice che usa la rete, e per che cosa', () => {
  expect(foglio({})).toContain('Si collega a GitHub, dove sono pubblicate le versioni.');
  expect(foglio({})).toContain('non manda niente di quello che c’è sul computer');
});

test('l’interruttore dice com’è, e si riavvia solo se c’è qualcosa di pronto', () => {
  expect(foglio({})).toMatch(/role="switch" aria-checked="true"/);
  expect(foglio({ daSola: false })).toMatch(/role="switch" aria-checked="false"/);
  expect(foglio({})).toContain('Controlla adesso');
  expect(foglio({})).not.toContain('Riavvia');
  const pronta = foglio({ passo: { fa: 'pronta', nuova: '0.4.0' } });
  expect(pronta).toContain('Riavvia e aggiorna');
  expect(pronta).not.toContain('Controlla adesso');
});

test('da spenta si scarica solo premendo il pulsante che lo dice, e dopo due volte si può riprovare', () => {
  const trovata = foglio({ daSola: false, passo: { fa: 'trovata', nuova: '0.4.0' } });
  expect(trovata).toContain('Scarica la 0.4.0');
  expect(trovata).not.toContain('Controlla adesso');
  expect(foglio({ passo: { fa: 'non-riuscito', perche: 'smesso' } })).toContain('>Riprova<');
  expect(foglio({ passo: { fa: 'non-riuscito', perche: 'rete' } })).toContain('Controlla adesso');
});

test('una copia che non si aggiorna non promette niente', () => {
  const t = foglio({ passo: { fa: 'assente' } });
  expect(t).not.toContain('switch');
  expect(t).not.toContain('Controlla adesso');
  expect(t).not.toContain('Si collega a GitHub');
});

test('mentre cerca il pulsante aspetta, e un errore si legge', () => {
  expect(foglio({ passo: { fa: 'cerca' } })).toMatch(/aria-disabled="true"[^>]*>Controlla adesso/);
  expect(foglio({}, 'Orbita sta lavorando.')).toMatch(/role="alert"[^>]*>Orbita sta lavorando\./);
});
