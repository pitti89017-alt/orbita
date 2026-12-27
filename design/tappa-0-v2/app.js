/* Orbita, prova grafica. Tutto avviene in memoria: nessun file viene letto o toccato. */
const $ = (s, su = document) => su.querySelector(s), $$ = (s, su = document) => [...su.querySelectorAll(s)];
const calmo = matchMedia('(prefers-reduced-motion: reduce)'), stretto = matchMedia('(max-width: 999px)');
const S = { os: /Win/.test(navigator.userAgent) ? 'win' : 'mac', tema: matchMedia('(prefers-color-scheme: dark)').matches ? 'scuro' : 'chiaro', sit: 'normale', vista: 'disco', nodo: 'disco', prima: [], dopo: [], forma: 'anelli', livelli: false, spunte: new Set(), scelto: null, cerca: '', tipo: 'tutti', scan: null, analizzato: true, avviso: true, mossi: [], esito: null };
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
  const marchio = '<svg class="marchio" viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="2.6" fill="var(--cat-doc)"/><path d="M10 4.4a5.6 5.6 0 1 1-5.6 5.6" fill="none" stroke="var(--cat-app)" stroke-width="2.2"/><path d="M10 1.2A8.8 8.8 0 0 1 18.8 10" fill="none" stroke="var(--cat-dev)" stroke-width="2.2"/></svg>';
  $('#finestra').innerHTML = `
    ${mac ? '' : `<div class="barra-win" aria-hidden="true">${marchio}<span>Orbita</span><i>${ic('riduci')}</i><i>${ic('ingrandisci')}</i><i class="x">${ic('chiudi')}</i></div>`}
    <nav class="lato" aria-label="Sezioni">
      ${mac ? '<div class="semaforo" aria-hidden="true"><i></i><i></i><i></i></div>' : ''}
      <ul>${VISTE.map(([id, n, i]) => `<li><button data-a="vista" data-v="${id}" data-k="v-${id}" ${S.vista === id ? 'aria-current="page"' : ''}>${ic(i, S.vista === id && !mac)}<span>${n}</span><em id="n-${id}"></em></button></li>`).join('')}</ul>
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
  $('#n-pulizia').textContent = ok && diLiv('g').length ? GB(somma(diLiv('g'))) : ''; $('#n-disco').textContent = $('#n-grandi').textContent = $('#n-app').textContent = '';
  $('#capienza').innerHTML = `<b>${t(DISCO.nome)}</b><div class="metro" role="img" aria-label="${GB(DISCO.v)} usati su ${GB(CAPACITA)}"><i style="width:${DISCO.v / CAPACITA * 100}%"></i></div><span>${GB(liberi())} liberi su ${GB(CAPACITA)}</span>`;
}
function attrezzi() {
  const v = S.vista, pronto = S.analizzato && !S.scan, seg = (nome, voci, a, ora) => `<div class="scelte" role="group" aria-label="${nome}">${voci.map(([k, n, i]) => `<button data-a="${a}" data-v="${k}" data-k="${a}-${k}" aria-pressed="${ora === k}" ${i ? `aria-label="${n}" title="${n}"` : ''}>${i ? ic(i) : n}</button>`).join('')}</div>`;
  const sotto = !pronto ? '' : v === 'disco' ? aperto().su ? `${GB(aperto().v)}, ${quanti((aperto().figli || []).filter(f => f.v).length, 'elemento', 'elementi')}` : `${DISCO.figli.filter(f => f.v).length} cartelle, ${GB(liberi())} liberi` : v === 'pulizia' ? `${GB(somma(diLiv('g')))} da togliere subito, ${GB(somma(diLiv('y')))} da controllare` : v === 'grandi' ? `${quanti(elenco().length, 'file', 'file')} sopra 1 GB` : `${quanti(elenco().length, 'app', 'app')}, ${GB(somma(elenco()))}`;
  $('#attrezzi').innerHTML = `
    ${v === 'disco' ? `<div class="frecce"><button class="tondo" data-a="indietro" data-k="ind" aria-label="Indietro" ${S.prima.length && pronto ? '' : 'disabled'}>${ic('sx')}</button><button class="tondo" data-a="avanti" data-k="ava" aria-label="Avanti" ${S.dopo.length && pronto ? '' : 'disabled'}>${ic('dx')}</button></div>` : ''}
    <div class="titolo"><h1>${v === 'disco' ? esc(t(aperto().nome)) : VISTE.find(x => x[0] === v)[1]}</h1><p class="taglia">${sotto}</p></div>
    ${pronto && v === 'disco' ? seg('Tipo di mappa', [['anelli', 'Anelli', 'anelli'], ['rettangoli', 'Rettangoli', 'disco']], 'forma', S.forma) : ''}
    ${pronto && v === 'grandi' ? seg('Tipo di file', [['tutti', 'Tutti'], ['video', 'Video'], ['archivi', 'Archivi']], 'tipo', S.tipo) : ''}
    ${pronto && v === 'disco' ? `<button class="bot" data-a="analizza" data-k="ana" aria-label="Analizza di nuovo" title="Analizza di nuovo">${ic('aggiorna')}<span>Analizza di nuovo</span></button>` : ''}
    ${pronto && v !== 'disco' ? `<label class="cerca">${ic('cerca')}<input id="cerca" type="search" placeholder="Cerca" aria-label="Cerca per nome" value="${esc(S.cerca)}"></label>` : ''}`;
}
function avviso() {
  const c = $('#avviso');
  c.innerHTML = S.sit === 'permesso' && S.avviso && S.analizzato && !S.scan ? `<div class="striscia">${ic('avviso', true)}<p>${t(['macOS non lascia leggere a Orbita alcune cartelle, tra cui Mail e Messaggi. Il loro peso è dentro “Non spiegato”.', 'Alcune cartelle di altri utenti non si possono leggere. Il loro peso è dentro “Non spiegato”.'])}</p><button class="bot" data-a="permesso">Come dare il permesso</button><button class="tondo" data-a="zitto" aria-label="Nascondi avviso">${ic('chiudi')}</button></div>` : '';
}
function scena() { if (!S.analizzato && !S.scan && S.vista !== 'disco') return vuota(); if (S.scan && S.vista !== 'disco') return attesa(); S.vista === 'disco' ? disco() : tabella(); }
function vuota() { $('#scena').innerHTML = `<div class="vuota"><h2>Prima serve un’analisi</h2><p>Orbita legge nomi e dimensioni dei file, non il contenuto. Non elimina niente.</p><button class="bot primo" data-a="analizza" data-k="ana">Analizza il disco</button></div>`; }
function attesa() { $('#scena').innerHTML = '<div class="vuota"><h2>Analisi in corso</h2><p>Questa lista si riempie quando l’analisi è finita.</p><button class="bot" data-a="vista" data-v="disco">Guarda l’analisi</button></div>'; }

/* Disco */
const aperto = () => NODI[S.nodo];
function disco() {
  $('#scena').innerHTML = `<div class="disco">
    <div class="mappa" data-forma="${S.forma}"><div class="tela"><canvas role="img" aria-label="Mappa dello spazio. Le stesse voci sono nell’elenco accanto."></canvas><button class="centro" data-a="su" data-k="su"></button></div>
      <div class="legenda" id="legenda"></div></div>
    <div class="colonna"><div class="lista" id="lista"></div><div class="piede" id="piede"></div></div>
    <nav class="percorso" id="percorso" aria-label="Percorso"></nav></div>`;
  mappa = new Mappa($('canvas'), {
    etichetta: n => [t(n.nome), GB(n.v)],
    punta(n, e) {
      $$('.lista [data-id]').forEach(r => r.classList.toggle('sopra', !!n && ramo(n)?.id === r.dataset.id));
      const p = $('#punta'); p.hidden = !n || e.pointerType === 'touch'; if (p.hidden) return;
      p.innerHTML = `<b>${esc(t(n.nome))}</b> ${GB(n.v)}`; p.style.left = Math.min(e.clientX + 14, innerWidth - p.offsetWidth - 8) + 'px'; p.style.top = Math.min(e.clientY + 18, innerHeight - p.offsetHeight - 8) + 'px';
    },
    scegli: n => apri(n, mappa.riquadroDi(n)),
  });
  mappa.forma = S.forma; mappa.perLivello = S.livelli; mappa.tema(); mappa.misura();
  if (!S.analizzato || S.scan) { mappa.scopri = S.scan ? S.scan.p * DISCO.v / CAPACITA : 0; }
  mappa.vai(aperto(), { fermo: true }); mappa.scelto = NODI[S.scelto] || null; mappa.disegna();
  pannelli();
}
/* Voce dell'elenco che contiene il nodo puntato. */
function ramo(n) { let c = n; while (c && c.su !== aperto()) c = c.su; return c; }
function pannelli() { centro(); legenda(); lista(); piede(); percorso(); }
function centro() {
  const c = $('.centro'), n = aperto(), radice = n.id === 'disco'; if (!c) return;
  c.hidden = S.forma !== 'anelli'; c.disabled = radice || !!S.scan;
  const v = S.scan ? DISCO.v * S.scan.p : n.v;
  c.innerHTML = `<b>${GB(v)}</b><span>${S.scan ? 'letti' : radice ? 'usati' : esc(t(n.nome))}</span>${radice ? '' : `<small>${ic('su')}Torna su</small>`}`;
}
function legenda() {
  const l = $('#legenda'); if (!S.analizzato || S.scan) { l.innerHTML = ''; return; }
  l.innerHTML = `<div class="scelte" role="group" aria-label="Colori della mappa"><button data-a="colori" data-v="" data-k="col-c" aria-pressed="${!S.livelli}">Per cartella</button><button data-a="colori" data-v="1" data-k="col-l" aria-pressed="${S.livelli}">Cosa si può togliere</button></div>${S.livelli ? `<ul>${['g', 'y', 'r', 'b'].map(k => `<li class="liv liv-${k}">${ic(LIVELLI[k].icona, true)}${LIVELLI[k].nome}</li>`).join('')}</ul>` : ''}`;
}
function lista() {
  const c = $('#lista'), n = aperto();
  if (S.scan) { c.innerHTML = `<div class="testa"><h2>Analisi in corso</h2></div><div class="scan"><progress max="1" value="${S.scan.p}" aria-label="Avanzamento"></progress><p id="s-file"></p><p id="s-via" class="tenue taglia"></p><div class="fila"><button class="bot" data-a="pausa" data-k="pau">${S.scan.pausa ? 'Riprendi' : 'Pausa'}</button><button class="bot" data-a="ferma" data-k="fer">Annulla</button></div></div>`; return passoScan(); }
  if (!S.analizzato) { c.innerHTML = `<div class="testa"><h2>Cosa occupa il disco?</h2></div><div class="scan"><p>Il sistema dice che hai usato ${GB(DISCO.v)} su ${GB(CAPACITA)}. Per sapere da cosa, serve un’analisi.</p><p class="tenue">Orbita legge nomi e dimensioni dei file, non il contenuto. Non elimina niente.</p><button class="bot primo" data-a="analizza" data-k="ana">Analizza il disco</button></div>`; return; }
  const figli = (n.figli || []).filter(f => f.v > 0).sort((a, b) => b.v - a.v);
  mappa.perLivello = S.livelli;
  c.innerHTML = `<h2 class="nascosto">Contenuto di ${esc(t(n.nome))}</h2><ul>${figli.map(f => `<li><button data-a="apri" data-id="${f.id}" data-k="r-${f.id}" ${S.scelto === f.id ? 'aria-current="true"' : ''}><i class="tinta" style="background:${css(mappa.colore(f))}"></i>${n.id === 'disco' ? '' : figura(f)}<span class="taglia">${esc(t(f.nome))}</span><em>${GB(f.v)}</em>${f.figli ? ic('dx') : '<svg class="ic"></svg>'}</button></li>`).join('')}</ul>${n.id === 'disco' ? `<div class="libero"><i class="tinta cava"></i><span>Spazio libero</span><em>${GB(liberi())}</em></div>` : ''}`;
}
function piede() {
  const c = $('#piede'), n = NODI[S.scelto]; c.hidden = S.scan || !S.analizzato; if (c.hidden) return;
  if (n) { c.innerHTML = scheda(n); return; }
  if (S.mossi.length) { c.innerHTML = `<p class="cifra">${GB(CESTINO.v)}</p><p>sono nel Cestino e occupano ancora spazio.</p><div class="fila"><button class="bot primo" data-a="svuota" data-k="svu">Svuota il Cestino…</button><button class="bot" data-a="rimetti" data-k="rim">Rimetti a posto</button></div>`; return; }
  const qui = aperto(), g = somma(verdiIn(qui));
  if (qui.su) { c.hidden = !g; c.innerHTML = `<p class="cifra">${GB(g)}</p><p>${g > qui.v * .995 ? 'cioè tutta questa cartella: le app la ricreano da sole.' : 'di questa cartella si ricreano da soli e si possono togliere.'}</p><div class="fila"><button class="bot primo" data-a="verdi" data-k="ver">Controlla e pulisci</button></div>`; return; }
  c.innerHTML = g ? `<p class="cifra">${GB(g)}</p><p>si possono liberare senza perdere niente: sono file che le app ricreano da sole.</p><div class="fila"><button class="bot primo" data-a="verdi" data-k="ver">Controlla e pulisci</button></div>` : `<p class="cifra">${GB(liberi())}</p><p>liberi. Non c’è altro che si possa togliere senza controllare.</p>`;
}
function scheda(n) {
  const v = via(n), puo = TUTTE.includes(n) && n.liv !== 'b';
  return `<div class="scheda"><div class="capo">${figura(n, 'grande')}<div><h3>${esc(t(n.nome))}</h3><p>${GB(n.v || n.v0 || 0)}</p></div></div>${livello(n)}
    ${n.se ? `<p>${esc(t(n.se))}</p>` : ''}<dl>${n.chi ? `<dt>Creato da</dt><dd>${esc(t(n.chi))}</dd>` : ''}${n.mod ? `<dt>${n.app ? 'Ultimo uso' : 'Modificato'}</dt><dd>${n.mod}</dd>` : ''}${v ? `<dt>Dove si trova</dt><dd class="via">${esc(v)}</dd>` : ''}${puo ? `<dt>Si recupera?</dt><dd>${n.app && S.os === 'win' ? 'No, va reinstallata' : 'Sì, finché resta nel Cestino'}</dd>` : ''}</dl>
    ${S.vista === 'disco' && puo ? `<div class="fila"><button class="bot" data-a="uno" data-id="${n.id}" data-k="uno">${n.app && S.os === 'win' ? 'Disinstalla…' : 'Sposta nel Cestino…'}</button></div>` : ''}</div>`;
}
function percorso() {
  const c = []; for (let n = NODI[S.scelto] || aperto(); n; n = n.su) c.unshift(n);
  $('#percorso').innerHTML = `<ol>${c.map((n, i) => `<li>${i ? ic('dx') : ''}<button data-a="vai" data-id="${n.id}" data-k="p-${n.id}" ${i === c.length - 1 ? 'aria-current="location"' : ''}>${n.id === 'disco' ? ic('hd') : ''}${esc(t(n.nome))}</button></li>`).join('')}</ol>`;
}
function apri(n, da) {
  if (S.scan || !S.analizzato) return;
  if (n.figli && n.figli.length) return naviga(n.id, da);
  if (n.su !== aperto() && n.su) { S.prima.push(S.nodo); S.dopo = []; S.nodo = n.su.id; mappa.vai(n.su, { da }); }
  S.scelto = S.scelto === n.id ? null : n.id; mappa.scelto = NODI[S.scelto] || null; mappa.disegna(); attrezzi(); conFuoco(pannelli); dice(`${t(n.nome)}, ${GB(n.v)}`);
}
function naviga(id, da, storia = true) {
  if (id === S.nodo) { S.scelto = null; mappa.scelto = null; mappa.disegna(); return conFuoco(pannelli); }
  if (storia) { S.prima.push(S.nodo); S.dopo = []; }
  S.nodo = id; S.scelto = null; mappa.scelto = null; $('#punta').hidden = true;
  mappa.vai(aperto(), { da }); attrezzi(); conFuoco(pannelli); if (!$('.colonna').contains(document.activeElement) && document.activeElement === document.body) $('.lista button')?.focus({ preventScroll: true });
  dice(`${t(aperto().nome)}, ${GB(aperto().v)}`);
}
/* Ridisegna una parte senza far perdere il punto a chi usa la tastiera. */
function conFuoco(f) { const k = document.activeElement?.dataset?.k; f(); if (k) $(`[data-k="${k}"]`)?.focus({ preventScroll: true }); }

/* Analisi: avanzamento simulato sui dati di esempio, con pausa e annulla veri. */
function analizza() { const era = S.analizzato; S.vista = 'disco'; S.nodo = 'disco'; S.scelto = null; S.prima = []; S.dopo = []; S.scan = { p: 0, pausa: false, era, ultimo: null }; S.analizzato = true; mostra(); $('[data-k=pau]')?.focus(); requestAnimationFrame(giroScan); }
function giroScan(o) {
  const s = S.scan; if (!s) return; const d = s.ultimo === null ? 0 : Math.min(60, Math.max(0, o - s.ultimo)); s.ultimo = o;
  if (!s.pausa) { s.p = Math.min(1, s.p + d / (calmo.matches ? 1500 : 6500)); if (mappa) { mappa.scopri = s.p * DISCO.v / CAPACITA; mappa.disegna(); passoScan(); } }
  if (s.p >= 1) { S.scan = null; if (S.sit === 'vuoto') S.sit = 'normale'; mostra(); $('.lista button')?.focus(); return dice(`Analisi finita. ${GB(somma(diLiv('g')))} si possono liberare.`); }
  requestAnimationFrame(giroScan);
}
let ORDINE = null;
function passoScan() {
  if (!$('#s-file')) return; ORDINE ||= foglie(DISCO).filter(n => n.gb);
  let q = S.scan.p * DISCO.v, n = ORDINE[0]; for (const f of DISCO.figli.flatMap(foglie)) { if (!f.v) continue; n = f; if ((q -= f.v) <= 0) break; }
  $('.scan progress').value = S.scan.p; $('#s-file').textContent = `${GB(DISCO.v * S.scan.p)} su ${GB(DISCO.v)}`; $('#s-via').textContent = S.scan.pausa ? 'In pausa' : via(n) || t(n.nome); centro();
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
function aggiorna() { conti(); attrezzi(); if (S.vista !== 'disco') return tabella(); if (!aperto().v) { S.nodo = 'disco'; S.prima = []; S.dopo = []; } mappa.scelto = null; mappa.vai(aperto()); attrezzi(); pannelli(); }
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
  colori: b => { S.livelli = !!b.dataset.v; mappa.perLivello = S.livelli; mappa.disegna(); conFuoco(() => { legenda(); lista(); }); },
  tipo: b => { S.tipo = b.dataset.v; conFuoco(() => { attrezzi(); tabella(); }); },
  apri: b => apri(NODI[b.dataset.id], mappa.riquadroDi(NODI[b.dataset.id])), vai: b => { const n = NODI[b.dataset.id]; if (n.figli) naviga(n.id); }, su: () => aperto().su && naviga(aperto().su.id),
  indietro: () => { S.dopo.push(S.nodo); naviga(S.prima.pop(), null, false); }, avanti: () => { S.prima.push(S.nodo); naviga(S.dopo.pop(), null, false); },
  analizza, pausa: () => { S.scan.pausa = !S.scan.pausa; conFuoco(lista); }, ferma: () => { S.analizzato = S.scan.era; S.scan = null; mostra(); dice('Analisi annullata'); },
  verdi: () => { verdiIn(aperto()).forEach(n => S.spunte.add(n.id)); S.vista = 'pulizia'; mostra(); $('[data-k=ant]').focus(); }, uno: b => anteprima([NODI[b.dataset.id]]),
  scegli: b => { S.scelto = S.scelto === b.dataset.id ? null : b.dataset.id; if (stretto.matches) return conFuoco(tabella); $$('.riga').forEach(r => { const s = r.dataset.id === S.scelto; r.toggleAttribute('data-scelta', s); $('button', r).setAttribute('aria-expanded', s); }); fianco(); },
  spunta: b => { b.checked ? S.spunte.add(b.dataset.id) : S.spunte.delete(b.dataset.id); azioni(); }, tutti: b => { diLiv('g').forEach(n => b.checked ? S.spunte.add(n.id) : S.spunte.delete(n.id)); $$('[data-a=spunta]').forEach(c => { c.checked = S.spunte.has(c.dataset.id); }); azioni(); },
  niente: () => { attive().forEach(n => S.spunte.delete(n.id)); tabella(); $('.righe').focus(); }, 'pulisci-cerca': () => { S.cerca = ''; attrezzi(); tabella(); $('#cerca').focus(); },
  anteprima: () => anteprima(attive()), sposta, basta: () => { fermaOra = true; }, svuota, 'svuota-si': svuotaSi, rimetti, chiudi, permesso, zitto: () => { S.avviso = false; avviso(); },
};
document.addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b && !b.disabled) FA[b.dataset.a](b); });
document.addEventListener('input', e => { if (e.target.id === 'cerca') { S.cerca = e.target.value; S.scelto = null; tabella(); } });
$('#sit').addEventListener('change', e => { S.sit = e.target.value; S.scan = null; S.analizzato = S.sit !== 'vuoto'; S.avviso = true; S.scelto = null; S.nodo = 'disco'; S.prima = []; S.dopo = []; mostra(); });
document.addEventListener('keydown', e => {
  if ($('#foglio').open || e.target.matches('input[type=search], select')) return;
  if (S.vista === 'disco' && !S.scan && (e.key === 'Backspace' || e.key === 'Escape')) { e.preventDefault(); if (S.scelto) { S.scelto = null; mappa.scelto = null; mappa.disegna(); conFuoco(pannelli); } else if (aperto().su) naviga(aperto().su.id); }
  if (['ArrowDown', 'ArrowUp'].includes(e.key)) { const g = e.target.closest('.lista ul, .righe, .lato ul'); if (!g) return; const v = $$(g.matches('.righe') ? (e.target.matches('input') ? '.riga input' : '.riga > button') : 'button', g), i = v.indexOf(e.target); if (i < 0) return; e.preventDefault(); v[i + (e.key === 'ArrowDown' ? 1 : -1)]?.focus(); }
});
$('#foglio').addEventListener('cancel', e => { if ($('#f-p')) { e.preventDefault(); fermaOra = true; } });
document.addEventListener('mouseover', e => { if (!mappa || S.scan) return; const r = e.target.closest?.('.lista [data-id]'); if (r) mappa.evidenzia(NODI[r.dataset.id]); else if (e.target.closest?.('.colonna')) mappa.evidenzia(null); });
stretto.addEventListener('change', () => mostra());
const ini = new URLSearchParams(location.hash.slice(1));
for (const [k, ammessi] of Object.entries({ os: ['mac', 'win'], tema: ['chiaro', 'scuro'], sit: ['normale', 'vuoto', 'permesso', 'errore'], vista: VISTE.map(v => v[0]), forma: ['anelli', 'rettangoli'] })) if (ammessi.includes(ini.get(k))) S[k] = ini.get(k);
if (S.sit === 'vuoto') S.analizzato = false;
mostra();
