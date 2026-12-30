import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vitest';
import type { Cambiamenti as Cambiati, Cambio } from '../motore';
import { Cambiamenti, TastoCambiamenti } from './Cambiamenti';
import { Conto } from './Conto';
import { Elenco } from './Elenco';
import { TastoElimina } from './Elimina';
import { unite } from '../pulizia/elenco';
import { ANALISI, PULIZIA, voce } from './finti';
import { Percorso } from './Percorso';
import { Scheda } from './Scheda';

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

test('la parte accesa si vede nella barra e si sente', () => {
  const cartella = voce({ figli: [voce({ id: 2, nome: 'Library', livello: null, peso: 10e9, verdi: 4e9, gialli: 1e9 }), voce({ id: 3, nome: 'Foto' })] });
  const mostra = (luce: 'g' | 'y') => renderToStaticMarkup(<Elenco nodo={cartella} sistema="macos" scelto={null} scegli={niente} liberi={null} luce={luce} />);
  expect(testo(mostra('g'))).toContain('10,0 GB , di cui 4,0 GB che si ricreano da soli');
  expect(mostra('g')).toContain('style="width:40%"');
  expect(testo(mostra('y'))).toContain('10,0 GB , di cui 1,0 GB da controllare');
  expect(mostra('y')).toContain('style="width:10%"');
  expect(testo(mostra('g')).match(/di cui/g)).toHaveLength(1);
});

test('nella mappa una voce che si può togliere dice le stesse cose che in Pulizia', () => {
  const [chrome] = unite(PULIZIA);
  const con = (v: Parameters<typeof voce>[0], pulizia?: typeof chrome) => testo(renderToStaticMarkup(<Scheda voce={voce(v)} di={ANALISI.quando} analisi={ANALISI} sistema="macos" pulizia={pulizia} />));
  const t = con({ id: 11, nome: 'Cache', livello: 'verde' }, chrome);
  for (const r of ['Si ricrea da solo Meglio toglierlo Le app lo rifanno da sole', 'Cos’è Cache di Chrome', 'Creato da Google Chrome', 'Se lo togli Le pagine già viste si ricaricano dalla rete.', 'Si recupera? Sì, finché resta nel Cestino.']) expect(t).toContain(r);
  // Un file dell'utente dice solo di chi è: nessun invito a toglierlo.
  expect(con({ genere: 'file', haFigli: false })).not.toMatch(/Se lo togli|Meglio/);
});

test('gli elenchi restano elenchi per chi ascolta', () => {
  const html = renderToStaticMarkup(<><Elenco nodo={{ genere: 'cartella', chiave: null, nome: 'Foto', figli: [voce({ nome: 'uno' })] }} sistema="macos" scelto={null} scegli={() => {}} liberi={null} /><Percorso strada={[{ id: 1, chiave: null, nome: 'Foto' }]} sistema="macos" vai={() => {}} /></>);
  const elenchi = [...html.matchAll(/<[uo]l[^>]*>/g)];
  expect(elenchi).toHaveLength(2);
  for (const [e] of elenchi) expect(e).toContain('role="list"');
});

test('il tasto Elimina c’è solo se si può, se no c’è scritto perché', () => {
  const html = (no: Parameters<typeof TastoElimina>[0]['no']) => renderToStaticMarkup(<TastoElimina no={no} vai={niente} />);
  expect(html(null)).toContain('>Elimina…</button>');
  expect(testo(html({ perche: 'vietato' }))).toContain('È del sistema o di un’app: da qui non si elimina.');
  expect(html({ perche: 'vietato' })).not.toContain('<button');
  // Finché il motore non risponde non si promette niente.
  expect(html(undefined)).toBe('');
});

const cambio = (c: Partial<Cambio>): Cambio => ({ id: 5, via: 'Downloads/Film', delta: 12e9, peso: 15e9, resto: false, ...c });
const GIORNO = 86_400;
const cambiati = (d: Partial<Cambiati> = {}): Cambiati => ({ da: Date.now() / 1000 - 3 * GIORNO, righe: [cambio({})], liberi: [[1_798_000_000, 200e9], [1_798_600_000, 186.4e9]], ...d });
const foglio = (d: Partial<Cambiati> = {}) => renderToStaticMarkup(<Cambiamenti dati={cambiati(d)} apri={niente} chiudi={niente} />);

test('dopo un’eliminazione il confronto di prima non si offre', () => {
  expect(renderToStaticMarkup(<TastoCambiamenti dati={cambiati()} superato apri={niente} />)).toBe('');
});

test('una cartella scesa sotto i 20 MB c’è ancora: non si dice che è sparita', () => {
  const html = foglio({ righe: [cambio({ id: 5, via: 'Cache/Vecchia', delta: -3e8, peso: 0 })] });
  expect(testo(html)).not.toContain('Non c’è più');
  expect(html).toContain('data-cartella="5"');
});

test('senza confronto il tasto non c’è', () => {
  expect(renderToStaticMarkup(<TastoCambiamenti dati={null} apri={niente} />)).toBe('');
  expect(testo(renderToStaticMarkup(<TastoCambiamenti dati={cambiati()} apri={niente} />))).toContain('Cosa è cambiato');
});

test('cosa è cresciuto, da quando, e le righe che aprono la loro cartella', () => {
  const html = foglio({ righe: [cambio({}), cambio({ id: null, via: 'Vecchio', delta: -5e9, peso: 0 }), cambio({ id: 0x80000000, via: '', delta: 400e6, resto: true })] });
  const t = testo(html);
  expect(t).toContain('Rispetto a 3 giorni fa');
  expect(t).toContain('Cresciute Downloads/Film +12,0 GB Sparso in tante cartelle +400 MB');
  expect(t).toContain('Calate Vecchio Non c’è più −5,0 GB');
  // Si apre solo una cartella che c’è: quella sparita e le differenze sparse non sono pulsanti.
  expect(html.match(/<button[^>]*data-cartella/g)).toHaveLength(1);
});

test('di una cartella con altre righe dentro si dice che è il resto', () => {
  expect(testo(foglio({ righe: [cambio({}), cambio({ id: 6, via: 'Downloads', delta: 8e9, resto: true })] }))).toContain('Downloads Il resto di questa cartella +8,0 GB');
});

test('se non è cambiato niente di grosso lo si dice', () => {
  const t = testo(foglio({ righe: [] }));
  expect(t).toContain('Nessuna cartella è cambiata di almeno 200 MB.');
  expect(t).not.toMatch(/Cresciute|Calate/);
});

test('lo spazio libero si disegna con almeno due giorni, e ha anche i numeri', () => {
  expect(foglio({ liberi: [[1_798_600_000, 186.4e9]] })).not.toContain('<svg');
  const html = foglio();
  expect(html).toContain('<svg');
  expect(html).toContain('aria-label="Spazio libero: da 200,0 GB a 186,4 GB"');
  expect(testo(html)).toMatch(/I numeri .*200,0 GB.*186,4 GB/);
});
