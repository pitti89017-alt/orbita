/* Orbita, prova grafica. Tutto avviene in memoria: nessun file viene letto o toccato. */
const $ = (s, su = document) => su.querySelector(s), $$ = (s, su = document) => [...su.querySelectorAll(s)];
const calmo = matchMedia('(prefers-reduced-motion: reduce)'), stretto = matchMedia('(max-width: 999px)');
const S = { os: /Win/.test(navigator.userAgent) ? 'win' : 'mac', tema: 'scuro', sit: 'normale', vista: 'disco', nodo: 'disco', forma: 'anelli', luce: 'g', spunte: new Set(), scelto: null, cerca: '', tipo: 'tutti', scan: null, analizzato: true, avviso: true, mossi: [], esito: null };
let mappa = null;

/* Testi e numeri */
const t = x => Array.isArray(x) ? x[S.os === 'mac' ? 0 : 1] : x;
const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const GB = v => v >= .9995 || v === 0 ? `${v.toFixed(1).replace('.', ',')} GB` : `${Math.max(1, Math.round(v * 1000))} MB`;
const quanti = (n, uno, piu) => `${n} ${n === 1 ? uno : piu}`;
const ic = (n, piena) => `<svg class="ic" aria-hidden="true"><use href="#${piena ? 'f' : 'i'}-${n}"/></svg>`;
const dice = s => { $('#voce').textContent = s; };

/* Dati */
const foglie = n => n.figli ? n.figli.flatMap(foglie) : [n];
const vivo = n => { for (let c = n; c; c = c.su) if (c.stato) return false; return true; };
/* Una voce è ciò che si può spuntare: ha un livello suo e una conseguenza scritta. */
const TUTTE = Object.values(NODI).filter(n => n.id !== 'cestino' && n.prof > 1 && n.mod && !(n.figli && n.misto) && !(n.su.mod && n.su.prof > 1));
const voci = () => TUTTE.filter(n => vivo(n));
const diLiv = l => voci().filter(n => n.liv === l && !n.app);
const dentro = (n, su) => { for (let c = n; c; c = c.su) if (c === su) return true; return false; };
/* Livello che la mappa può accendere: uno solo per tutto il contenuto. Le app restano spente, si tolgono dalla loro sezione. */
for (const n of Object.values(NODI)) { let app = foglie(n).some(f => f.app); for (let c = n; c; c = c.su) app ||= !!c.app; n.accende = app || n.misto || n.id === 'cestino' ? null : n.liv; }
const verdiIn = su => diLiv('g').filter(n => dentro(n, su));
const somma = a => a.reduce((s, n) => s + n.v, 0);
function pesa() {
  (function giu(n) { n.v = n.stato ? 0 : n.id === 'cestino' ? S.mossi.reduce((s, m) => s + m.v0, 0) : n.figli ? n.figli.reduce((s, f) => s + giu(f), 0) : n.gb; return n.v; })(DISCO);
  Object.values(NODI).forEach(n => { if (n.figli && n.id !== 'disco') n.figli.sort((a, b) => b.v - a.v); });
}
pesa(); DISCO.figli.sort((a, b) => b.v - a.v); /* l'ordine degli anelli resta fisso anche dopo la pulizia */
const liberi = () => CAPACITA - DISCO.v;
function via(n) {
  if (n.id === 'disco') return t(['/', 'C:\\']);
  const giu = []; let c = n;
  while (c && !(c.via && t(c.via))) { giu.unshift(t(c.nome)); c = c.su; }
  if (!c || c.id === 'disco') return null;
  return [t(c.via), ...giu].join(t(['/', '\\'])) + (n.app && n.prof === 2 && S.os === 'mac' ? '.app' : '');
}
const figura = (n, cl = '') => {
  const l = t(n.logo);
  if (l) return `<img class="fig ${cl}" src="img/app/${l}.svg" alt="">`;
  if (n.mini) return `<img class="fig mini ${cl}" src="img/${n.mini}.jpg" alt="">`;
  return `<span class="fig ${cl}">${ic(n.icona || (n.figli ? 'cartella' : 'file'), !n.icona && n.figli)}</span>`;
};
const livello = n => n.misto ? '<span class="liv">Contiene file di tipo diverso</span>' : n.id === 'cestino' ? '' : `<span class="liv liv-${n.liv}">${ic(LIVELLI[n.liv].icona, true)}${LIVELLI[n.liv].nome}</span>`;

/* Finestra */
const VISTE = [['disco', 'Disco', 'hd'], ['pulizia', 'Pulizia', 'pulizia'], ['grandi', 'File grandi', 'file'], ['app', 'App', 'app']];
function mostra() {
  const h = document.documentElement; h.dataset.os = S.os; h.dataset.tema = S.tema;
  $$('.prova [data-a]').forEach(b => b.setAttribute('aria-pressed', S[b.dataset.a] === b.dataset.v)); $('#sit').value = S.sit;
  mappa?.chiudi(); mappa = null;
  const mac = S.os === 'mac', titolo = VISTE.find(v => v[0] === S.vista)[1];
  $('#finestra').innerHTML = `
    <div class="barra" aria-hidden="true">${mac ? '<div class="semaforo"><i></i><i></i><i></i></div>' : ''}<svg class="marchio" viewBox="0 0 20 20"><path d="M10 1.5a8.5 8.5 0 1 1-8.5 8.5h4.2A4.3 4.3 0 1 0 10 5.7z" fill="currentColor"/><path d="M8.6 1.6v4.3a4.3 4.3 0 0 0-2.7 2.7H1.6a8.5 8.5 0 0 1 7-7z" fill="var(--luce)"/></svg><b>Orbita</b>${mac ? '' : `<i>${ic('riduci')}</i><i>${ic('ingrandisci')}</i><i class="x">${ic('chiudi')}</i>`}</div>
    <nav class="lato" aria-label="Sezioni">
      <ul>${VISTE.map(([id, n, i]) => `<li><button data-a="vista" data-v="${id}" data-k="v-${id}" title="${n}" ${S.vista === id ? 'aria-current="page"' : ''}>${ic(i, S.vista === id)}<span>${n}</span><em id="n-${id}"></em></button></li>`).join('')}</ul>
      <div class="capienza" id="capienza"></div>
    </nav>
    <section class="corpo" aria-label="${titolo}">
      <header class="attrezzi" id="attrezzi"></header>
      <div id="avviso"></div>
      <div class="scena" id="scena"></div>
    </section>`;
  conti(); attrezzi(); avviso(); scena();
}
function conti() {
  const ok = S.analizzato && !S.scan;
  $('#n-pulizia').textContent = ok && diLiv('g').length ? GB(somma(diLiv('g'))) : '';
  $('#capienza').innerHTML = `<div class="metro" role="img" aria-label="${GB(DISCO.v)} usati su ${GB(CAPACITA)}"><i style="width:${DISCO.v / CAPACITA * 100}%"></i></div><b>${GB(liberi())} liberi</b><span>su ${GB(CAPACITA)}</span>`;
}
const seg = (nome, voci, a, ora) => `<div class="scelte" role="group" aria-label="${nome}">${voci.map(([k, n, i]) => `<button data-a="${a}" data-v="${k}" data-k="${a}-${k}" aria-pressed="${ora === k}" ${i ? `aria-label="${n}" title="${n}"` : ''}>${i ? ic(i) : n}</button>`).join('')}</div>`;
function attrezzi() {
  const v = S.vista, pronto = S.analizzato && !S.scan;
  if (v === 'disco') {
    const c = []; for (let n = NODI[S.scelto] || aperto(); n; n = n.su) c.unshift(n);
    $('#attrezzi').innerHTML = `<h1 class="nascosto">${esc(t(aperto().nome))}</h1><nav class="percorso" aria-label="Percorso"><ol>${c.map((n, i) => `<li>${i ? ic('dx') : ''}<button data-a="vai" data-id="${n.id}" data-k="p-${n.id}" ${i === c.length - 1 ? 'aria-current="location"' : ''}>${esc(t(n.nome))}</button></li>`).join('')}</ol></nav>
      ${pronto ? seg('Tipo di mappa', [['anelli', 'Anelli', 'anelli'], ['rettangoli', 'Rettangoli', 'disco']], 'forma', S.forma) + `<button class="bot" data-a="analizza" data-k="ana" aria-label="Analizza di nuovo" title="Analizza di nuovo">${ic('aggiorna')}<span>Analizza di nuovo</span></button>` : ''}`;
    return;
  }
  const g = somma(diLiv('g')), sotto = !pronto ? '' : v === 'pulizia' ? (g ? `${GB(g)} si ricreano da soli.` : 'Niente che si ricrei da solo.') : v === 'grandi' ? `${quanti(elenco().length, 'file', 'file')} sopra 1 GB.` : `${elenco().length} installate, ${GB(somma(elenco()))}.`;
  $('#attrezzi').innerHTML = `<h1>${VISTE.find(x => x[0] === v)[1]}. <span>${sotto}</span></h1>
    ${pronto && v === 'grandi' ? seg('Tipo di file', [['tutti', 'Tutti'], ['video', 'Video'], ['archivi', 'Archivi']], 'tipo', S.tipo) : ''}
    ${pronto ? `<label class="cerca">${ic('cerca')}<input id="cerca" type="search" placeholder="Cerca" aria-label="Cerca per nome" value="${esc(S.cerca)}"></label>` : ''}`;
}
function avviso() {
  const c = $('#avviso');
  c.innerHTML = S.sit === 'permesso' && S.avviso && S.analizzato && !S.scan ? `<div class="striscia">${ic('avviso', true)}<p>${t(['macOS non lascia leggere a Orbita alcune cartelle, tra cui Mail e Messaggi. Il loro peso è dentro “Non spiegato”.', 'Alcune cartelle di altri utenti non si possono leggere. Il loro peso è dentro “Non spiegato”.'])}</p><button class="bot" data-a="permesso">Come dare il permesso</button><button class="tondo" data-a="zitto" aria-label="Nascondi avviso">${ic('chiudi')}</button></div>` : '';
}
function scena() { if (!S.analizzato && !S.scan && S.vista !== 'disco') return vuota(); if (S.scan && S.vista !== 'disco') return attesa(); S.vista === 'disco' ? disco() : tabella(); }
function vuota() { $('#scena').innerHTML = `<div class="vuota"><h2>Prima serve un’analisi.</h2><p>Orbita legge nomi e dimensioni dei file, non il contenuto. Non elimina niente.</p><button class="bot primo" data-a="analizza" data-k="ana">Analizza il disco</button></div>`; }
function attesa() { $('#scena').innerHTML = '<div class="vuota"><h2>Analisi in corso.</h2><p>Questa lista si riempie quando l’analisi è finita.</p><button class="bot" data-a="vista" data-v="disco">Guarda l’analisi</button></div>'; }

/* Disco */
const aperto = () => NODI[S.nodo];
/* Quanto pesa, dentro una cartella, ciò che ha il livello acceso. */
const illumina = n => foglie(n).filter(f => f.accende === S.luce && vivo(f)).reduce((s, f) => s + f.v, 0);
let tre = null; /* un solo motore 3D per tutta la sessione: ricrearlo a ogni cambio di vista costerebbe tempo */
const tocchi = {
  etichetta: n => [t(n.nome), GB(n.v)],
  punta(n, e) {
    $$('.lista [data-id]').forEach(r => r.classList.toggle('sopra', !!n && ramo(n)?.id === r.dataset.id));
    const p = $('#punta'); p.hidden = !n || e.pointerType === 'touch'; if (p.hidden) return;
    p.innerHTML = `${esc(t(n.nome))} <b>${GB(n.v)}</b>`; p.style.left = Math.min(e.clientX + 14, innerWidth - p.offsetWidth - 8) + 'px'; p.style.top = Math.min(e.clientY + 18, innerHeight - p.offsetHeight - 8) + 'px';
  },
  scegli: n => apri(n, mappa.riquadroDi(n)),
  perso() { tre = null; S.piatto = true; if (mappa instanceof Disco3D) { mappa = null; disco(); } },
};
function disco() {
  $('#scena').innerHTML = `<div class="disco" data-forma="${S.forma}" ${S.analizzato ? '' : 'data-sola'}>
    <div class="tela"><button class="centro" data-a="su" data-k="su"></button></div>
    <div class="frase" id="frase"></div>
    <div class="colonna"><div class="lista" id="lista"></div><div class="piede" id="piede"></div></div></div>`;
  const tela = $('.tela'), solido = S.forma === 'anelli' && !S.piatto && (tre || Disco3D.puo());
  if (solido) try { mappa = tre ||= new Disco3D(document.createElement('canvas'), tocchi); } catch { S.piatto = true; }
  if (!solido || S.piatto) mappa = new Mappa(document.createElement('canvas'), tocchi);
  mappa.tela.setAttribute('role', 'img'); mappa.tela.setAttribute('aria-label', 'Mappa dello spazio. Le stesse voci sono nell’elenco accanto.');
  tela.prepend(mappa.tela); mappa.attacca();
  mappa.forma = S.forma; mappa.luce = S.luce; mappa.scopri = S.scan ? S.scan.p * DISCO.v / CAPACITA : S.analizzato ? 1 : 0; mappa.scelto = NODI[S.scelto] || null;
  mappa.tema(); mappa.misura(); mappa.vai(aperto(), { fermo: true }); pannelli();
}
/* Voce dell'elenco che contiene il nodo puntato. */
function ramo(n) { let c = n; while (c && c.su !== aperto()) c = c.su; return c; }
function pannelli() { centro(); frase(); lista(); piede(); }
function centro() {
  const c = $('.centro'), n = aperto(), radice = n.id === 'disco'; if (!c) return;
  c.hidden = S.forma !== 'anelli'; c.disabled = radice || !!S.scan;
  c.innerHTML = `<b>${GB(S.scan ? DISCO.v * S.scan.p : n.v)}</b><span>${S.scan ? 'letti' : radice ? 'usati' : 'Torna su'}</span>`;
}
function frase() {
  const c = $('#frase'), qui = aperto(), g = somma(verdiIn(qui)), y = qui.su ? 0 : somma(diLiv('y'));
  const dire = (forte, piano, tasti = '') => { c.innerHTML = `<div><p class="grande">${forte} <span>${piano}</span></p>${tasti ? `<div class="fila">${tasti}</div>` : ''}</div>`; };
  const pulsante = (a, k, testo, primo) => `<button class="bot${primo ? ' primo' : ''}" data-a="${a}" data-k="${k}">${testo}</button>`;
  if (S.scan) { dire('Leggo il disco.', 'Non tocco niente.', pulsante('pausa', 'pau', S.scan.pausa ? 'Riprendi' : 'Pausa') + pulsante('ferma', 'fer', 'Annulla')); c.firstChild.insertAdjacentHTML('beforeend', '<div class="scan"><progress max="1" aria-label="Avanzamento"></progress><p id="s-via" class="taglia"></p></div>'); return passoScan(); }
  if (!S.analizzato) { dire('Cosa occupa il disco?', `${GB(DISCO.v)} ancora da leggere.`, pulsante('analizza', 'ana', 'Analizza il disco', true)); c.firstChild.insertAdjacentHTML('beforeend', '<p class="nota">Orbita legge nomi e dimensioni dei file, non il contenuto. Non elimina niente.</p>'); return; }
  if (S.mossi.length && !qui.su) dire(`${GB(CESTINO.v)} nel Cestino.`, 'Occupano ancora spazio.', pulsante('svuota', 'svu', 'Svuota il Cestino…', true) + pulsante('rimetti', 'rim', 'Rimetti a posto'));
  else if (S.luce === 'y') { const q = qui.su ? illumina(qui) : y; dire(q ? `${GB(q)} da controllare.` : 'Qui non c’è niente da controllare.', q ? 'Decidi tu, uno per uno.' : '', q ? `<button class="bot" data-a="vista" data-v="pulizia" data-k="gua">Guardali in Pulizia</button>` : ''); }
  else if (g) dire(`${GB(g)} da liberare.`, g > qui.v * .995 ? 'Le app li ricreano da sole.' : 'Il resto resta dov’è.', pulsante('verdi', 'ver', 'Controlla e pulisci', true));
  else dire(qui.su ? 'Qui non c’è niente da liberare.' : `${GB(liberi())} liberi.`, qui.su ? 'Sono file tuoi o di sistema.' : 'Non c’è altro da togliere subito.');
  if (!(S.mossi.length && !qui.su)) c.insertAdjacentHTML('beforeend', `<div class="accendi"><span>Accendi</span>${seg('Cosa mostrare acceso sulla mappa', [['g', LIVELLI.g.nome], ['y', LIVELLI.y.nome]], 'luce', S.luce)}</div>`);
}
const rigaL = (f, max, letto = 1) => { const v = f.v * letto, l = f.v ? illumina(f) / f.v * 100 : 0; return `<span class="taglia">${esc(t(f.nome))}</span><em>${GB(v)}</em><span class="asta" aria-hidden="true"><i style="width:${Math.max(.8, v / max * 100)}%"><u style="width:${l}%"></u></i></span>`; };
function lista() {
  const c = $('#lista'), n = aperto(); if (!S.analizzato) return;
  const figli = (n.figli || []).filter(f => f.v > 0).sort((a, b) => b.v - a.v), max = figli[0]?.v || 1;
  if (S.scan) { let q = S.scan.p * DISCO.v; c.innerHTML = `<h2 class="nascosto">Cartelle lette finora</h2><ul class="lette">${DISCO.figli.filter(f => f.v).map(f => { const k = lim(q / f.v); q -= f.v; return k ? `<li><div>${rigaL(f, max, k)}</div></li>` : ''; }).join('')}</ul>`; return; }
  c.innerHTML = `<h2 class="nascosto">Contenuto di ${esc(t(n.nome))}</h2><ul>${figli.map(f => `<li><button data-a="apri" data-id="${f.id}" data-k="r-${f.id}" ${S.scelto === f.id ? 'aria-current="true"' : ''}>${n.id === 'disco' ? '' : figura(f)}${rigaL(f, max)}${f.figli ? ic('dx') : ''}</button></li>`).join('')}</ul>${n.id === 'disco' ? `<p class="libero"><span>Spazio libero</span><em>${GB(liberi())}</em></p>` : ''}`;
}
function piede() { const c = $('#piede'), n = NODI[S.scelto]; c.hidden = !n || !!S.scan || !S.analizzato; c.innerHTML = c.hidden ? '' : scheda(n); }
function scheda(n) {
  const v = via(n), puo = TUTTE.includes(n) && n.liv !== 'b';
  return `<div class="scheda"><div class="capo">${figura(n, 'grande')}<div><h3>${esc(t(n.nome))}</h3><p>${GB(n.v || n.v0 || 0)}</p></div></div>${livello(n)}
    ${n.se ? `<p>${esc(t(n.se))}</p>` : ''}<dl>${n.chi ? `<dt>Creato da</dt><dd>${esc(t(n.chi))}</dd>` : ''}${n.mod ? `<dt>${n.app ? 'Ultimo uso' : 'Modificato'}</dt><dd>${n.mod}</dd>` : ''}${v ? `<dt>Dove si trova</dt><dd class="via">${esc(v)}</dd>` : ''}${puo ? `<dt>Si recupera?</dt><dd>${n.app && S.os === 'win' ? 'No, va reinstallata' : 'Sì, finché resta nel Cestino'}</dd>` : ''}</dl>
    ${S.vista === 'disco' && puo ? `<div class="fila"><button class="bot" data-a="uno" data-id="${n.id}" data-k="uno">${n.app && S.os === 'win' ? 'Disinstalla…' : 'Sposta nel Cestino…'}</button></div>` : ''}</div>`;
}
function apri(n, da) {
  if (S.scan || !S.analizzato) return;
  if (n.figli && n.figli.length) return naviga(n.id, da);
  if (n.su && n.su !== aperto()) { S.nodo = n.su.id; mappa.vai(n.su, { da }); }
  S.scelto = S.scelto === n.id ? null : n.id; mappa.scelto = NODI[S.scelto] || null; mappa.chiedi(); conFuoco(() => { attrezzi(); pannelli(); }); dice(`${t(n.nome)}, ${GB(n.v)}`);
}
function naviga(id, da) {
  S.scelto = null; mappa.scelto = null; $('#punta').hidden = true;
  if (id === S.nodo) { mappa.chiedi(); return conFuoco(() => { attrezzi(); pannelli(); }); }
  S.nodo = id; mappa.vai(aperto(), { da }); conFuoco(() => { attrezzi(); pannelli(); });
  if (document.activeElement === document.body) $('.lista button')?.focus({ preventScroll: true });
  dice(`${t(aperto().nome)}, ${GB(aperto().v)}`);
}
/* Ridisegna una parte senza far perdere il punto a chi usa la tastiera. */
function conFuoco(f) { const k = document.activeElement?.dataset?.k; f(); if (k) $(`[data-k="${k}"]`)?.focus({ preventScroll: true }); }

/* Analisi: avanzamento simulato sui dati di esempio, con pausa e annulla veri. */
function analizza() { const era = S.analizzato; S.vista = 'disco'; S.nodo = 'disco'; S.scelto = null; S.scan = { p: 0, pausa: false, era, ultimo: null }; S.analizzato = true; mostra(); $('[data-k=pau]')?.focus(); requestAnimationFrame(giroScan); }
function giroScan(o) {
  const s = S.scan; if (!s) return; const d = s.ultimo === null ? 0 : Math.min(60, Math.max(0, o - s.ultimo)); s.ultimo = o;
  if (!s.pausa) { s.p = Math.min(1, s.p + d / (calmo.matches ? 1500 : 6500)); if (mappa) { mappa.scopri = s.p * DISCO.v / CAPACITA; mappa.disegna(); passoScan(); lista(); } }
  if (s.p >= 1) { S.scan = null; if (S.sit === 'vuoto') S.sit = 'normale'; mostra(); $('.lista button')?.focus(); mappa?.scritte?.(); return dice(`Analisi finita. ${GB(somma(diLiv('g')))} si possono liberare.`); }
  requestAnimationFrame(giroScan);
}
let ORDINE = null;
function passoScan() {
  if (!$('#s-via')) return; ORDINE ||= foglie(DISCO).filter(n => n.gb);
  let q = S.scan.p * DISCO.v, n = ORDINE[0]; for (const f of DISCO.figli.flatMap(foglie)) { if (!f.v) continue; n = f; if ((q -= f.v) <= 0) break; }
  $('.scan progress').value = S.scan.p; $('#s-via').textContent = S.scan.pausa ? 'In pausa' : via(n) || t(n.nome); centro();
}

/* Tabelle: pulizia, file grandi, app */
function elenco() {
  const q = S.cerca.trim().toLowerCase(), ok = n => !q || `${t(n.nome)} ${t(n.chi) || ''}`.toLowerCase().includes(q);
  const base = S.vista === 'app' ? voci().filter(n => n.app) : S.vista === 'grandi' ? voci().filter(n => n.file && n.v >= 1 && (S.tipo === 'tutti' || n.file === S.tipo)) : [...diLiv('g'), ...diLiv('y')];
  return base.filter(ok).sort((a, b) => b.v - a.v);
}
const attive = () => { const v = new Set(S.vista === 'app' ? voci().filter(n => n.app) : S.vista === 'grandi' ? voci().filter(n => n.file) : [...diLiv('g'), ...diLiv('y')]); return [...S.spunte].map(i => NODI[i]).filter(n => v.has(n)); };
function rigaT(n) {
  const app = S.vista === 'app', v = via(n);
  return `<li class="riga" data-id="${n.id}" ${S.scelto === n.id ? 'data-scelta' : ''}><label class="casella"><input type="checkbox" data-a="spunta" data-id="${n.id}" data-k="c-${n.id}" ${S.spunte.has(n.id) ? 'checked' : ''} aria-label="Seleziona ${esc(t(n.nome))}"></label>
    <button data-a="scegli" data-id="${n.id}" data-k="s-${n.id}" aria-expanded="${S.scelto === n.id}">${figura(n, 'media')}<span class="nome"><b class="taglia">${esc(t(n.nome))}</b>${app ? '' : `<small class="taglia">${esc(v || t(n.su.nome))}</small>`}</span>
    ${S.vista === 'pulizia' ? `<span class="c1 taglia">${esc(t(n.chi) || '')}</span>` : S.vista === 'grandi' ? `<span class="c1">${livello(n)}</span>` : ''}<span class="c2 taglia">${n.mod}</span><em>${GB(n.v)}</em></button>${stretto.matches && S.scelto === n.id ? scheda(n) : ''}</li>`;
}
function tabella() {
  const tutte = elenco(), sc = $('#scena .righe')?.scrollTop || 0, app = S.vista === 'app';
  const gruppo = (l, tit, sotto) => { const r = tutte.filter(n => n.liv === l); return r.length ? `<section aria-label="${tit}"><div class="gruppo">${l === 'g' ? '<label class="casella"><input type="checkbox" id="tutti-g" data-a="tutti" data-k="tutti" aria-label="Seleziona tutti quelli che si ricreano da soli"></label>' : ''}<h2>${ic(LIVELLI[l].icona, true)}${tit}</h2><p class="taglia">${sotto}</p><em>${GB(somma(r))}</em></div><ul>${r.map(rigaT).join('')}</ul></section>` : ''; };
  const corpo = !tutte.length ? `<div class="vuota"><h2>${S.cerca ? 'Nessun risultato' : 'Qui non c’è niente da togliere'}</h2><p>${S.cerca ? `Non c’è niente con “${esc(S.cerca)}” nel nome.` : 'Quando ci sarà qualcosa, lo troverai in questa lista.'}</p>${S.cerca ? '<button class="bot" data-a="pulisci-cerca">Cancella la ricerca</button>' : ''}</div>`
    : S.vista === 'pulizia' ? gruppo('g', 'Si ricreano da soli', 'Le app li rifanno quando servono.') + gruppo('y', 'Da controllare', 'Guardali uno per uno prima di toglierli.') : `<ul>${tutte.map(rigaT).join('')}</ul>`;
  $('#scena').innerHTML = `<div class="tabella" data-vista="${S.vista}"><div class="righe" tabindex="-1"><div class="colonne" aria-hidden="true"><span></span><span>Nome</span>${app ? '' : `<span class="c1">${S.vista === 'grandi' ? 'Tipo' : 'Creato da'}</span>`}<span class="c2">${app ? 'Ultimo uso' : 'Modificato'}</span><em>Dimensione</em></div>${corpo}</div>
    <aside class="fianco" id="fianco" aria-label="Dettagli"></aside><div class="azioni" id="azioni"></div></div>`;
  $('.righe').scrollTop = sc; fianco(); azioni();
}
function fianco() { const n = NODI[S.scelto]; $('#fianco').innerHTML = n && vivo(n) ? scheda(n) : '<p class="tenue">Scegli una voce per vedere cos’è, chi l’ha creata e cosa succede se la togli.</p>'; }
function azioni() {
  const a = attive(), g = diLiv('g'), k = g.filter(n => S.spunte.has(n.id)).length, m = $('#tutti-g'), dis = S.vista === 'app' && S.os === 'win';
  if (m) { m.checked = k > 0 && k === g.length; m.indeterminate = k > 0 && k < g.length; }
  $('#azioni').innerHTML = `<p>${a.length ? `<b>${GB(somma(a))}</b> in ${quanti(a.length, 'elemento', 'elementi')}` : '<span class="tenue">Nessun elemento selezionato</span>'}</p>${a.length ? '<button class="bot" data-a="niente" data-k="nie">Deseleziona</button>' : ''}<button class="bot primo" data-a="anteprima" data-k="ant" ${a.length ? '' : 'disabled'}>${dis ? 'Disinstalla…' : 'Sposta nel Cestino…'}</button>`;
}

/* Anteprima, conferma, esecuzione, riepilogo */
let daFare = [], fermaOra = false, torna = null;
function foglio(h) { const d = $('#foglio'); if (!d.open) torna = document.activeElement?.dataset?.k; d.innerHTML = h; if (!d.open) d.showModal(); $('[autofocus]', d)?.focus(); }
function chiudi() { const d = $('#foglio'); if (d.open) d.close(); if (torna) $(`[data-k="${torna}"]`)?.focus(); }
const righeF = a => `<ul class="mucchio" tabindex="0" aria-label="Elementi">${a.map(n => `<li>${figura(n)}<span class="taglia">${esc(t(n.nome))}</span><em>${GB(n.stato ? n.v0 : n.v)}</em></li>`).join('')}</ul>`;
function anteprima(a) {
  const apps = a.filter(n => n.app), dis = apps.length && S.os === 'win'; /* con un'app si propongono anche i suoi file di cache */
  daFare = [...new Set([...a, ...apps.flatMap(p => voci().filter(n => n.di === p.id))])].sort((x, y) => y.v - x.v);
  const r = daFare.filter(n => n.liv === 'r'), extra = daFare.length - a.length, n = quanti(daFare.length, 'elemento', 'elementi');
  foglio(`<h2 id="f-titolo">${dis ? `Disinstallare ${quanti(apps.length, 'app', 'app')}?` : `Spostare ${n} nel Cestino?`}</h2>
    <p>${dis ? 'Windows apre il programma di disinstallazione di ogni app. Per riaverle dovrai reinstallarle.' : `Sono ${GB(somma(daFare))}. Lo spazio si libera solo quando svuoti il Cestino, fino ad allora puoi rimettere tutto a posto.`}</p>
    ${extra ? `<p>${extra === 1 ? 'È compresa anche la cache dell’app' : 'Sono comprese anche le cache delle app'}.</p>` : ''}
    ${r.length ? `<p class="attento">${ic('avviso', true)}${r.length === 1 ? 'Uno di questi è un file tuo.' : `${r.length} di questi sono file tuoi.`} Controlla di averne una copia.</p>` : ''}
    ${righeF(daFare)}<div class="tasti"><button class="bot" data-a="chiudi">Annulla</button><button class="bot primo" data-a="sposta" autofocus>${dis ? 'Disinstalla' : 'Sposta nel Cestino'}</button></div>`);
}
function sposta() {
  const inUso = S.sit === 'errore' ? daFare.filter(n => ['chrome', 'spotify'].includes(n.di) || ['chrome', 'spotify'].includes(n.id)) : [], a = daFare.filter(n => !inUso.includes(n)), dis = daFare.some(n => n.app) && S.os === 'win'; fermaOra = false;
  foglio(`<h2 id="f-titolo">${dis ? 'Disinstallo' : 'Sposto nel Cestino'}</h2><progress id="f-p" max="1" value="0" aria-label="Avanzamento"></progress><p id="f-n" class="taglia tenue">&nbsp;</p><div class="tasti"><button class="bot" data-a="basta" autofocus>Interrompi</button></div>`);
  const t0 = performance.now(), dura = calmo.matches ? 500 : Math.min(2600, 700 + a.length * 90);
  const passo = o => {
    const q = Math.min(1, Math.max(0, (o - t0) / dura)), i = Math.min(a.length, Math.floor(q * a.length)); if (!$('#f-p')) return;
    $('#f-p').value = q; if (a[i]) $('#f-n').textContent = t(a[i].nome);
    if (q < 1 && !fermaOra) return requestAnimationFrame(passo); fine(a.slice(0, i), inUso, dis, fermaOra);
  }; requestAnimationFrame(passo);
}
function fine(fatti, inUso, dis, interrotto) {
  fatti.forEach(n => { n.v0 = n.v; }); const tot = fatti.reduce((s, n) => s + n.v0, 0);
  fatti.forEach(n => { n.stato = dis ? 'via' : 'cestino'; S.spunte.delete(n.id); }); if (!dis) S.mossi.push(...fatti);
  S.scelto = null; pesa(); aggiorna();
  foglio(`<h2 id="f-titolo">${fatti.length ? dis ? `${GB(tot)} liberati` : `${GB(tot)} sono nel Cestino` : 'Nessun elemento spostato'}</h2>
    <p>${!fatti.length ? 'È rimasto tutto al suo posto.' : dis ? `Ora hai ${GB(liberi())} liberi.` : `Per liberare lo spazio svuota il Cestino. Arriverai a ${GB(liberi() + CESTINO.v)} liberi.`}${interrotto ? ' Hai interrotto prima della fine.' : ''}</p>
    ${inUso.length ? `<p class="attento">${ic('avviso', true)}${inUso.length === 1 ? 'Un elemento è rimasto dov’era' : `${inUso.length} elementi sono rimasti dov’erano`} perché l’app è aperta. Chiudila e riprova.</p>${righeF(inUso)}` : ''}
    <div class="tasti">${fatti.length && !dis ? '<button class="bot" data-a="rimetti">Rimetti a posto</button><span></span>' : ''}<button class="bot" data-a="chiudi">Chiudi</button>${fatti.length && !dis ? '<button class="bot primo" data-a="svuota" autofocus>Svuota il Cestino…</button>' : ''}</div>`);
  dice(`${GB(tot)} ${dis ? 'liberati' : 'nel Cestino'}`);
}
function svuota() { const n = quanti(S.mossi.length, 'elemento', 'elementi'); foglio(`<h2 id="f-titolo">Svuotare il Cestino?</h2><p>Elimini ${n} per sempre, in tutto ${GB(CESTINO.v)}. Dopo non si possono più recuperare.</p><div class="tasti"><button class="bot" data-a="chiudi" autofocus>Annulla</button><button class="bot rosso" data-a="svuota-si">Svuota il Cestino</button></div>`); }
function svuotaSi() { const g = CESTINO.v; S.mossi.forEach(n => { n.stato = 'via'; }); S.mossi = []; pesa(); aggiorna(); foglio(`<h2 id="f-titolo">Hai liberato ${GB(g)}</h2><p>Ora hai ${GB(liberi())} liberi su ${GB(CAPACITA)}.</p><div class="tasti"><button class="bot primo" data-a="chiudi" autofocus>Fatto</button></div>`); dice(`${GB(g)} liberati`); }
function rimetti() { S.mossi.forEach(n => { n.stato = undefined; }); const n = S.mossi.length; S.mossi = []; pesa(); aggiorna(); chiudi(); dice(`${quanti(n, 'elemento rimesso', 'elementi rimessi')} a posto`); }
/* Dopo un cambio di dati la mappa si muove dalla forma vecchia alla nuova. */
function aggiorna() { conti(); attrezzi(); if (S.vista !== 'disco') return tabella(); if (!aperto().v) { S.nodo = 'disco'; } mappa.scelto = null; mappa.vai(aperto()); attrezzi(); pannelli(); }
function permesso() {
  foglio(`<h2 id="f-titolo">${t(['Dare a Orbita l’accesso completo al disco', 'Leggere anche le cartelle protette'])}</h2>${t([
    '<ol class="passi"><li>Apri Impostazioni di Sistema.</li><li>Vai in Privacy e sicurezza, poi Accesso completo al disco.</li><li>Attiva Orbita e riaprila.</li></ol><p>Senza permesso Orbita funziona lo stesso, ma non sa cosa c’è in quelle cartelle.</p>',
    '<p>Per leggerle Windows deve chiederti il permesso di amministratore. Orbita lo usa solo per misurare le cartelle.</p><p>Senza permesso Orbita funziona lo stesso, ma non sa cosa c’è dentro.</p>'])}<div class="tasti"><button class="bot primo" data-a="chiudi" autofocus>Ho capito</button></div>`);
}

/* Comandi */
const FA = {
  os: b => { S.os = b.dataset.v; mostra(); }, tema: b => { S.tema = b.dataset.v; mostra(); },
  vista: b => { S.vista = b.dataset.v; S.scelto = null; S.cerca = ''; conFuoco(mostra); },
  forma: b => { S.forma = b.dataset.v; conFuoco(() => { attrezzi(); disco(); }); },
  luce: b => { S.luce = b.dataset.v; mappa.luce = S.luce; mappa.tema(); mappa.scritte?.(); conFuoco(() => { frase(); lista(); }); },
  tipo: b => { S.tipo = b.dataset.v; conFuoco(() => { attrezzi(); tabella(); }); },
  apri: b => apri(NODI[b.dataset.id], mappa.riquadroDi(NODI[b.dataset.id])), vai: b => { const n = NODI[b.dataset.id]; if (n.figli) naviga(n.id); }, su: () => aperto().su && naviga(aperto().su.id),
  analizza, pausa: () => { S.scan.pausa = !S.scan.pausa; conFuoco(frase); }, ferma: () => { S.analizzato = S.scan.era; S.scan = null; mostra(); dice('Analisi annullata'); },
  verdi: () => { verdiIn(aperto()).forEach(n => S.spunte.add(n.id)); S.vista = 'pulizia'; mostra(); $('[data-k=ant]').focus(); }, uno: b => anteprima([NODI[b.dataset.id]]),
  scegli: b => { S.scelto = S.scelto === b.dataset.id ? null : b.dataset.id; if (stretto.matches) return conFuoco(tabella); $$('.riga').forEach(r => { const s = r.dataset.id === S.scelto; r.toggleAttribute('data-scelta', s); $('button', r).setAttribute('aria-expanded', s); }); fianco(); },
  spunta: b => { b.checked ? S.spunte.add(b.dataset.id) : S.spunte.delete(b.dataset.id); azioni(); }, tutti: b => { diLiv('g').forEach(n => b.checked ? S.spunte.add(n.id) : S.spunte.delete(n.id)); $$('[data-a=spunta]').forEach(c => { c.checked = S.spunte.has(c.dataset.id); }); azioni(); },
  niente: () => { attive().forEach(n => S.spunte.delete(n.id)); tabella(); $('.righe').focus(); }, 'pulisci-cerca': () => { S.cerca = ''; attrezzi(); tabella(); $('#cerca').focus(); },
  anteprima: () => anteprima(attive()), sposta, basta: () => { fermaOra = true; }, svuota, 'svuota-si': svuotaSi, rimetti, chiudi, permesso, zitto: () => { S.avviso = false; avviso(); },
};
document.addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b && !b.disabled) FA[b.dataset.a](b); });
document.addEventListener('input', e => { if (e.target.id === 'cerca') { S.cerca = e.target.value; S.scelto = null; tabella(); } });
$('#sit').addEventListener('change', e => { S.sit = e.target.value; S.scan = null; S.analizzato = S.sit !== 'vuoto'; S.avviso = true; S.scelto = null; S.nodo = 'disco'; mostra(); });
document.addEventListener('keydown', e => {
  if ($('#foglio').open || e.target.matches('input[type=search], select')) return;
  if (S.vista === 'disco' && !S.scan && (e.key === 'Backspace' || e.key === 'Escape')) { e.preventDefault(); if (S.scelto) { S.scelto = null; mappa.scelto = null; mappa.chiedi(); conFuoco(() => { attrezzi(); pannelli(); }); } else if (aperto().su) naviga(aperto().su.id); }
  if (['ArrowDown', 'ArrowUp'].includes(e.key)) { const g = e.target.closest('.lista ul, .righe, .lato ul'); if (!g) return; const v = $$(g.matches('.righe') ? (e.target.matches('input') ? '.riga input' : '.riga > button') : 'button', g), i = v.indexOf(e.target); if (i < 0) return; e.preventDefault(); v[i + (e.key === 'ArrowDown' ? 1 : -1)]?.focus(); }
});
$('#foglio').addEventListener('cancel', e => { if ($('#f-p')) { e.preventDefault(); fermaOra = true; } });
document.addEventListener('mouseover', e => { if (!mappa || S.scan) return; const r = e.target.closest?.('.lista [data-id]'); if (r) mappa.evidenzia(NODI[r.dataset.id]); else if (e.target.closest?.('.colonna')) mappa.evidenzia(null); });
stretto.addEventListener('change', () => mostra());
const ini = new URLSearchParams(location.hash.slice(1));
for (const [k, ammessi] of Object.entries({ os: ['mac', 'win'], tema: ['chiaro', 'scuro'], sit: ['normale', 'vuoto', 'permesso', 'errore'], vista: VISTE.map(v => v[0]), forma: ['anelli', 'rettangoli'], luce: ['g', 'y'] })) if (ammessi.includes(ini.get(k))) S[k] = ini.get(k);
if (S.sit === 'vuoto') S.analizzato = false;
S.piatto = ini.has('piatto'); /* prova senza scheda grafica: anelli piatti */
mostra();
