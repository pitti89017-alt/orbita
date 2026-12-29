// Solo sul ramo della sonda: usa la finestra come una persona, e racconta cosa legge.
if (window === window.top) addEventListener('load', async () => {
  const dico = t => window.__TAURI_INTERNALS__.invoke('tieni', { cosa: `GIRO ${t}` });
  const aspetta = ms => new Promise(r => setTimeout(r, ms));
  const testo = q => (document.querySelector(q)?.innerText ?? 'NIENTE').replace(/\s*\n+\s*/g, ' / ');
  const finche = async (cosa, vero, s = 60) => { for (let i = 0; i < s * 10; i++) { const v = vero(); if (v) return v; await aspetta(100); } throw `aspettavo ${cosa}; foglio: ${testo('dialog')}; pagina: ${testo('main').slice(0, 600)}`; };
  const tasto = (dove, nome) => finche(`«${nome}»`, () => [...document.querySelectorAll(`${dove} button`)].find(b => b.textContent.trim().startsWith(nome) && !b.disabled));
  const clic = async (dove, nome) => { (await tasto(dove, nome)).click(); await aspetta(500); };
  const foglio = titolo => finche(`foglio «${titolo}»`, () => document.querySelector('dialog h2')?.textContent.includes(titolo));
  const pagina = titolo => finche(`pagina «${titolo}»`, () => document.querySelector('main h1')?.textContent.includes(titolo));
  const cerca = async cosa => { const c = await finche('la ricerca', () => document.querySelector('input[type=search]'), 120); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(c, cosa); c.dispatchEvent(new Event('input', { bubbles: true })); await aspetta(600); };
  const scegli = async nome => { (await finche(`casella ${nome}`, () => document.querySelector(`input[aria-label^="Seleziona ${nome}"]`))).click(); await aspetta(300); };
  const passo = async nome => { await aspetta(700); await dico(`FOTO ${nome}`); await dico(`${nome}: ${testo('dialog')}`); await aspetta(3500); };
  try {
    await aspetta(1500);
    if (document.querySelector('main')?.innerText.includes('Analizza di nuovo')) return dico('riaperta');
    await clic('main', 'Analizza il disco');
    const segue = setInterval(() => dico(`corsa: ${testo('main').match(/[\d.,]+ .B letti, [\d.]+ file/)?.[0]}`), 30000);
    await finche('la fine dell’analisi', () => document.querySelector('main')?.innerText.includes('Analizza di nuovo'), 1200);
    clearInterval(segue);
    await dico(`disco: ${testo('main').slice(0, 300)}`);
    await dico('FOTO disco'); await aspetta(3000);
    await clic('nav', 'Pulizia'); await pagina('Pulizia'); await finche('l’elenco', () => document.querySelector('.riga'), 120);
    await dico(`pulizia: ${testo('main').slice(0, 1800)}`);
    await dico('FOTO pulizia'); await aspetta(3000);
    await cerca('vecchio'); await scegli('vecchio');
    await clic('.azioni', 'Sposta nel Cestino'); await foglio('Spostare un elemento'); await passo('conferma');
    await clic('dialog', 'Sposta nel Cestino'); await foglio('nel Cestino'); await tasto('dialog', 'Fatto'); await passo('spostato');
    await clic('dialog', 'Rimetti a posto'); await foglio('tornato al suo posto'); await passo('rimesso');
    await clic('dialog', 'Fatto'); await finche('la nuova analisi', () => document.querySelector('.riga'), 400);
    await clic('nav', 'File grandi'); await pagina('File grandi'); await finche('i file grandi', () => document.querySelector('.riga'), 120);
    await dico(`grandi: ${testo('main').slice(0, 900)}`);
    await cerca('mare'); await scegli('mare'); await dico('FOTO grandi'); await aspetta(3000);
    await clic('.azioni', 'Sposta nel Cestino'); await foglio('Spostare un elemento'); await passo('conferma-grande');
    await clic('dialog', 'Sposta nel Cestino'); await foglio('nel Cestino'); await tasto('dialog', 'Fatto'); await passo('spostato-grande');
    await clic('dialog', 'Fatto'); await finche('la nuova analisi', () => !document.querySelector('main')?.innerText.includes('Analisi in corso'), 400); await aspetta(1000);
    await clic('nav', 'Registro'); await pagina('Registro');
    await dico(`registro: ${testo('main').slice(0, 900)}`); await dico('FOTO registro'); await aspetta(3000);
    await clic('main', 'Elimina per sempre'); await foglio('Eliminare per sempre'); await dico(`fuoco: ${document.activeElement.textContent}`); await passo('chiedo');
    await clic('dialog', 'Elimina per sempre'); await finche('la fine', () => document.querySelector('dialog h2')?.textContent.match(/liberato|eliminat/)); await aspetta(1200); await passo('eliminato');
    await clic('dialog', 'Fatto'); await aspetta(1500); await dico(`registro alla fine: ${testo('main').slice(0, 700)}`);
    await dico('FINITO');
  } catch (e) { await dico(`FOTO errore`); await dico(`ERRORE ${e}`); }
});
