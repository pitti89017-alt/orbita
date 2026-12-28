import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vitest';
import { Conto } from './Conto';
import { Elenco } from './Elenco';
import { ANALISI, voce } from './finti';

const niente = () => {};
const mostraConto = (conto: Partial<typeof ANALISI.conto>, sistema = 'macos') =>
  renderToStaticMarkup(<Conto analisi={{ ...ANALISI, conto: { ...ANALISI.conto, ...conto } }} sistema={sistema} permesso={niente} />);
const testo = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ');

test('il_conto_mostra_tutte_le_righe', () => {
  const t = testo(mostraConto({}));
  // «macOS» pesa come nell'elenco accanto: sistema e parti di servizio insieme, con il dettaglio sotto.
  for (const riga of ['File e cartelle 268,0 GB', 'macOS 19,5 GB', 'Il sistema 12,4 GB; avvio, recupero e memoria virtuale 7,1 GB', 'Non spiegato 20,5 GB', 'Spazio usato 308,0 GB', 'Spazio libero 186,4 GB']) expect(t).toContain(riga);
  expect(t).toContain('macOS può liberarne altri 21,0 GB');
});

test('chi chiude l’avviso ritrova come dare il permesso accanto allo spazio non spiegato', () => {
  expect(testo(mostraConto({}))).toContain('Come dare il permesso');
  expect(testo(renderToStaticMarkup(<Conto analisi={ANALISI} sistema="macos" permesso={null} />))).not.toContain('Come dare il permesso');
});

test('su Windows non ci sono righe che valgono zero', () => {
  const t = testo(mostraConto({ sistema: 0, servizio: 0, istantanee: null, liberabili: null }, 'windows'));
  expect(t).not.toContain('Avvio, recupero');
  expect(t).not.toContain('macOS');
  expect(t).toContain('compreso Windows');
});

test('scarto_negativo_ha_la_sua_frase', () => {
  const html = mostraConto({ scarto: -1.2e9, cambiato: -0.8e9 });
  const t = testo(html);
  expect(t).toContain('Le righe pesano 1,2 GB più dello spazio usato');
  expect(t).toContain('durante l’analisi lo spazio usato è diminuito di 800 MB');
  expect(t).not.toContain('Non spiegato');
  expect(html).not.toMatch(/width:-/);
});

test('se torna tutto non c’è una riga vuota', () => {
  const t = testo(mostraConto({ scarto: 0 }));
  expect(t).not.toContain('Non spiegato');
  expect(t).not.toContain('più dello spazio usato');
});

test('un nome che sembra codice resta un nome', () => {
  const cartella = voce({ figli: [voce({ id: 2, genere: 'file', nome: '<img src=x onerror=alert(1)>\n.txt', haFigli: false }), voce({ id: null, genere: 'altri-elementi', elementi: 9, haFigli: false })] });
  const html = renderToStaticMarkup(<Elenco nodo={cartella} sistema="macos" scelto={null} scegli={niente} liberi={null} />);
  expect(html).toContain('&lt;img src=x onerror=alert(1)&gt;␊.txt');
  expect(html).not.toContain('<img');
  // Quello che non si può aprire non è un pulsante.
  expect(html.match(/<button/g)).toHaveLength(1);
});
