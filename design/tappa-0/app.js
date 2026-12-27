{
const $ = s => document.querySelector(s), root = document.documentElement;
const DIR = { planetario: 'Planetario', quadrante: 'Quadrante', marea: 'Marea' };
const S = { dir: 'planetario', modo: 'scuro', vista: 'home', sit: 'normale', nodo: 'disco', sel: null, per: 'categoria', scan: null, presi: new Set(VERDI.map(v => v.id)), fase: 'lista', aperta: null, cestino: [], liberati: [] };
const calmo = matchMedia('(prefers-reduced-motion: reduce)');
const svg = d => `<svg viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
const I = {
  home: svg('<circle cx="12" cy="12" r="3"/><ellipse cx="12" cy="12" rx="10" ry="5" transform="rotate(-25 12 12)"/>'),
  mappa: svg('<rect x="3" y="3" width="10" height="18" rx="2"/><rect x="16" y="3" width="5" height="8" rx="1.5"/><rect x="16" y="14" width="5" height="7" rx="1.5"/>'),
  pulizia: svg('<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5"/>'),
  download: svg('<path d="M12 4v11M7 11l5 5 5-5M4 20h16"/>'),
  doppioni: svg('<rect x="4" y="4" width="12" height="12" rx="2"/><path d="M20 8v10a2 2 0 0 1-2 2H8"/>'),
  app: svg('<circle cx="7" cy="7" r="3"/><circle cx="17" cy="7" r="3"/><circle cx="7" cy="17" r="3"/><circle cx="17" cy="17" r="3"/>'),
  sicurezza: svg('<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>'),
  g: svg('<path d="M20 12a8 8 0 1 1-2.5-5.800M20 3v4h-4"/>'),
  y: svg('<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>'),
  r: svg('<path d="M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11z"/>'),
  b: svg('<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>'),
  m: svg('<path d="M12 3l9 5-9 5-9-5zM3 12.500l9 5 9-5M3 17l9 5 9-5"/>'.replace('.500', '.5')),
  giu: svg('<path d="M6 9l6 6 6-6"/>'), su: svg('<path d="M15 6l-6 6 6 6"/>'),
};
const GB = n => num(n) + ' GB', liv = l => `<span class="liv ${l}">${I[l]}${LIVELLI[l].nome}</span>`;
const fuori = id => S.cestino.includes(id) || S.liberati.includes(id);
const restano = a => a.filter(v => !fuori(v.id));
const gbDi = x => S.liberati.includes(x.id) ? 0 : x.kids ? +x.kids.reduce((s, k) => s + gbDi(k), 0).toFixed(1) : x.gb;
const dice = s => { $('#live').textContent = s; };

/* ---- barra della prova e navigazione ---- */
function cornice() {
  $('#dirs').innerHTML = Object.entries(DIR).map(([k, n]) => `<button id="d-${k}" data-a="dir" data-v="${k}" aria-pressed="${S.dir === k}">${n}</button>`).join('');
  $('#modi').innerHTML = ['scuro', 'chiaro'].map(k => `<button id="m-${k}" data-a="modo" data-v="${k}" aria-pressed="${S.modo === k}">${k === 'scuro' ? 'Scuro' : 'Chiaro'}</button>`).join('');
  const v = [['home', 'Panoramica'], ['mappa', 'Mappa'], ['pulizia', 'Pulizia']], dopo = [['download', 'Download'], ['doppioni', 'Doppioni'], ['app', 'App'], ['sicurezza', 'Sicurezza']];
  $('#nav').innerHTML = `<b class="logo">Orbita</b><ul>${v.map(([k, n]) => `<li><button id="v-${k}" data-a="vista" data-v="${k}" ${S.vista === k ? 'aria-current="page"' : ''}>${I[k]}<span>${n}</span></button></li>`).join('')}</ul>
  <ul class="dopo" aria-label="Sezioni non incluse in questa prova">${dopo.map(([k, n]) => `<li><button disabled>${I[k]}<span>${n}</span></button></li>`).join('')}</ul>`;
}

/* ---- home e analisi ---- */
let zone = [], colori = {}, raf = 0, prima = 0, tempo = 0;
const NOMI = ['ink', 'mute', 'acc', 'bg', 'line', 'gg', 'yg', 'alone', 'alone0', 'sole1', 'sole2', 'ombra', 'metallo1', 'metallo2', 'smalto', 'tacca', 'riflesso', 'vaso', 'bordo', 'filo'];
function leggiColori() {
  const s = getComputedStyle(root); colori = { c: [] };
  NOMI.forEach(n => { colori[n] = s.getPropertyValue('--' + n).trim() || '#888'; });
  colori.g = colori.gg; colori.y = colori.yg;
  for (let i = 0; i < 8; i++) colori.c.push(s.getPropertyValue('--c' + i).trim());
}
const quanto = i => { if (S.sit === 'vuoto' && !S.scan) return 0; if (!S.scan) return 1; const q = Math.min(1, Math.max(0, (S.scan.p * 1.5 - i * .07))); return q * q * (3 - 2 * q); };
function modello() {
  const cats = DISCO.kids.map((x, i) => { const q = quanto(i), v = a => restano(a).filter(e => e.cat === i).reduce((s, e) => s + e.gb, 0) * q; return { n: x.n, gb: gbDi(x) * q, col: colori.c[i], verde: v(VERDI), giallo: v(GIALLI) }; });
  return { cats, scan: !!S.scan && !S.scan.pausa, verde: cats.reduce((s, x) => s + x.verde, 0), giallo: cats.reduce((s, x) => s + x.giallo, 0), usato: cats.reduce((s, x) => s + x.gb, 0), col: colori, font: getComputedStyle(document.body).fontFamily };
}
function disegna(ora) {
  raf = 0; const cv = $('#fig'); if (!cv) return;
  const dt = Math.min(.05, Math.max(0, (ora - prima) / 1000 || 0)); prima = ora;
  if (!calmo.matches && !(S.scan && S.scan.pausa)) tempo += dt;
  if (S.scan && !S.scan.pausa) { S.scan.p = Math.min(1, S.scan.p + dt / 9); numeri(); if (S.scan.p >= 1) return fineScan(); }
  const w = cv.clientWidth, h = cv.clientHeight, d = Math.min(2, devicePixelRatio || 1);
  if (cv.width !== Math.round(w * d) || cv.height !== Math.round(h * d)) { cv.width = Math.round(w * d); cv.height = Math.round(h * d); }
  const c = cv.getContext('2d'); c.setTransform(d, 0, 0, d, 0, 0); c.clearRect(0, 0, w, h);
  if (w && h) zone = FIG[S.dir](c, w, h, tempo + 3, modello());
  if (!calmo.matches || S.scan) anima();
}
const anima = () => { if (!raf) raf = requestAnimationFrame(disegna); };
const POSTI = ['Utenti\\Tu\\Immagini', 'Program Files', 'Giochi\\Valle d’Ombra', 'Progetti\\negozio-vecchio', 'Utenti\\Tu\\Download', 'Windows\\Temp', 'ProgramData'];
function numeri() {
  const m = modello(), p = S.scan ? S.scan.p : 1, metti = (id, v) => { const e = $(id); if (e) e.textContent = v; };
  metti('#n-verde', num(m.verde)); metti('#n-usato', GB(m.usato)); metti('#n-file', Math.round(1284310 * p).toLocaleString('it-IT'));
  metti('#n-dove', 'C:\\' + POSTI[Math.floor(p * 34) % POSTI.length]); const b = $('#barra'); if (b) { b.value = Math.round(p * 100); }
  document.querySelectorAll('[data-cat]').forEach(e => { e.textContent = GB(m.cats[e.dataset.cat].gb); });
}
function fineScan() { S.scan = null; if (S.sit === 'vuoto') { S.sit = 'normale'; $('#sit').value = 'normale'; } mostra(); dice('Analisi finita'); }
function home() {
  const m = modello(), vuoto = S.sit === 'vuoto' && !S.scan, err = S.sit === 'errore' && !S.scan, gi = somma(restano(GIALLI));
  let testo;
  if (S.scan) testo = `<h1>Sto analizzando il disco</h1><p class="grande"><b id="n-verde">0,0</b> GB</p><p class="sotto">da liberare in sicurezza, finora</p>
    <progress id="barra" max="100" value="0" aria-label="Avanzamento dell’analisi"></progress>
    <dl class="conta"><div><dt>File letti</dt><dd id="n-file">0</dd></div><div><dt>Spazio misurato</dt><dd id="n-usato">0,0 GB</dd></div></dl><p class="dove" id="n-dove"></p>
    <div class="azioni"><button id="pausa" class="pri" data-a="pausa">${S.scan.pausa ? 'Riprendi' : 'Metti in pausa'}</button><button id="stop" data-a="stop">Annulla</button></div>`;
  else if (vuoto) testo = `<h1>Vediamo cosa occupa il tuo disco</h1><p class="sotto">L’analisi legge soltanto. Non sposta e non cancella nulla finché non lo decidi tu.</p><div class="azioni"><button id="go" class="pri" data-a="scan">Analizza</button></div>`;
  else if (err) testo = `<h1>L’analisi si è fermata</h1><p class="sotto">Il disco D: non risponde più. Controlla che sia collegato, poi riprova. I dati già letti sono ancora validi.</p><div class="azioni"><button id="go" class="pri" data-a="scan">Riprova</button><button id="vedi" data-a="vista" data-v="mappa">Apri la mappa parziale</button></div>`;
  else testo = `<h1>${m.verde > .05 ? 'Puoi liberare in sicurezza' : 'Il disco è in ordine'}</h1><p class="grande"><b>${num(m.verde)}</b> GB</p>
    <p class="sotto">${gi ? `Altri ${GB(gi)} sono da controllare uno per uno.` : 'Non resta altro da controllare.'}${S.cestino.length ? ` Nel cestino ci sono ${GB(somma(S.cestino.map(i => PER_ID[i])))} ancora da svuotare.` : ''}</p>
    <div class="azioni"><button id="vai" class="pri" data-a="vista" data-v="pulizia">Rivedi e pulisci</button><button id="go" data-a="scan">Analizza di nuovo</button></div>
    ${S.sit === 'permesso' ? `<div class="avviso">${I.b}<p><b>Manca un permesso.</b> 8,4 GB non sono leggibili. L’app funziona lo stesso, ma il conto è incompleto.</p><button id="perm" data-a="permesso">Come concederlo</button></div>` : ''}`;
  const righe = m.cats.map((x, i) => [x, i]).sort((a, b) => b[0].gb - a[0].gb);
  return `<section class="home ${S.scan ? 'scan' : ''} ${vuoto ? 'vuota' : ''}"><div class="figura"><canvas id="fig" role="img" aria-label="Disco da ${TOTALE} GB: ${vuoto ? 'non ancora analizzato' : `${GB(m.usato)} usati, ${GB(TOTALE - m.usato)} liberi`}"></canvas></div>
  <div class="testo">${testo}</div>
  ${vuoto ? '' : `<div class="cats"><p><b>${S.scan ? 'Risultati parziali' : GB(TOTALE - m.usato) + ' liberi'}</b> su ${TOTALE} GB</p><ul>${righe.map(([x, i]) => `<li><button id="c-${i}" data-a="cat" data-v="${i}"><i style="background:var(--c${i})"></i><span>${x.n}</span><b data-cat="${i}">${GB(x.gb)}</b></button></li>`).join('')}</ul></div>`}</section>`;
}

/* ---- mappa ---- */
function rettangoli(voci, W, H) {
  const tot = voci.reduce((s, v) => s + v.gb, 0), a = voci.map(v => ({ v, ar: v.gb / tot * W * H })), out = []; let x = 0, y = 0, w = W, h = H;
  while (a.length) {
    const lato = Math.min(w, h); let riga = [], peggio = Infinity;
    while (a.length) { const pr = [...riga, a[0]], s = pr.reduce((q, r) => q + r.ar, 0), k = Math.max(...pr.map(r => Math.max(lato * lato * r.ar / (s * s), s * s / (lato * lato * r.ar)))); if (k > peggio) break; peggio = k; riga.push(a.shift()); }
    const s = riga.reduce((q, r) => q + r.ar, 0), sp = s / lato; let o = 0;
    riga.forEach(r => { const l = r.ar / sp; out.push(w >= h ? { v: r.v, x, y: y + o, w: sp, h: l } : { v: r.v, x: x + o, y, w: l, h: sp }); o += l; });
    if (w >= h) { x += sp; w -= sp; } else { y += sp; h -= sp; }
  }
  return out;
}
function bolle(voci, W, H, spazio = 5) {
  const asp = Math.max(.6, Math.min(1.9, W / H)), p = [];
  voci.forEach(v => { const r = Math.sqrt(v.gb) * 10; for (let k = 0; ; k++) { const d = k * .55, a = k * .35, x = Math.cos(a) * d * asp, y = Math.sin(a) * d; if (p.every(o => Math.hypot(o.x - x, o.y - y) >= o.r + r + spazio * .4)) { p.push({ v, x, y, r }); break; } } });
  const x0 = Math.min(...p.map(o => o.x - o.r)), x1 = Math.max(...p.map(o => o.x + o.r)), y0 = Math.min(...p.map(o => o.y - o.r)), y1 = Math.max(...p.map(o => o.y + o.r)), k = Math.min(W / (x1 - x0), H / (y1 - y0));
  return p.map(o => ({ v: o.v, x: W / 2 + (o.x - o.r - (x0 + x1) / 2) * k, y: H / 2 + (o.y - o.r - (y0 + y1) / 2) * k, w: o.r * 2 * k, h: o.r * 2 * k }));
}
function strati(voci, W, H) {
  const n = voci.length, min = Math.min(46, H / n), tot = voci.reduce((s, v) => s + v.gb, 0); let fissi = new Set(), alt;
  for (;;) { const libero = H - fissi.size * min, t2 = voci.filter(v => !fissi.has(v)).reduce((s, v) => s + v.gb, 0) || tot; alt = v => fissi.has(v) ? min : v.gb / t2 * libero; const nuovo = voci.find(v => !fissi.has(v) && alt(v) < min); if (!nuovo) break; fissi.add(nuovo); }
  let y = 0; return voci.map(v => { const h = alt(v), o = { v, x: 0, y, w: W, h }; y += h; return o; });
}
const LAY = { planetario: bolle, quadrante: rettangoli, marea: strati };
const figli = x => x.kids.map(k => ({ k, gb: gbDi(k) })).filter(o => o.gb > 0).sort((a, b) => b.gb - a.gb);
const livCat = x => { if (x.lv) return x.lv; const s = new Set(foglie(x).map(f => f.lv)); return s.size === 1 ? [...s][0] : 'm'; };
const foglie = x => x.kids ? x.kids.flatMap(foglie) : [x];
const nomeTinta = x => S.per === 'livello' ? `--${livCat(x)}f` : `--c${x.cat}`;
const lum = h => { const [r, g, b] = [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255).map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b; };
/* testo scuro o chiaro, secondo il contrasto con la tinta */
const sopra = x => lum(getComputedStyle(root).getPropertyValue(nomeTinta(x)).trim()) > .2 ? '--ti:#050b1a;--lu:30%;--fi:rgba(255,255,255,.2)' : '--ti:#fff;--lu:6%;--fi:rgba(0,0,0,.17)';
/* negli strati una voce mista mostra le quote dei suoi livelli */
const quote = x => { let a = 0; const t = gbDi(x); return `linear-gradient(90deg,${['g', 'y', 'r', 'b'].map(l => { const q = foglie(x).filter(f => f.lv === l && !S.liberati.includes(f.id)).reduce((s, f) => s + f.gb, 0) / t * 100; if (!q) return ''; const r = `var(--${l}f) ${a}% ${a + q}%`; a += q; return r; }).filter(Boolean).join(',')})`; };
function mappa() {
  if (S.sit === 'vuoto') return `<section class="nulla"><h1>La mappa è ancora vuota</h1><p>Serve una prima analisi per sapere cosa occupa spazio.</p><button id="go" class="pri" data-a="scan">Analizza</button></section>`;
  const x = PER_ID[S.nodo], via = []; for (let y = x; y; y = y.su) via.unshift(y);
  return `<section class="mappa"><header><h1 class="sr">Mappa del disco</h1>
    <nav aria-label="Percorso" class="via">${via.length > 1 ? `<button id="su" class="ico" data-a="nodo" data-v="${x.su.id}" aria-label="Torna a ${x.su.n}">${I.su}</button>` : ''}<ol>${via.map((y, i) => `<li>${i === via.length - 1 ? `<b aria-current="location">${y.n}</b>` : `<button id="b-${y.id}" data-a="nodo" data-v="${y.id}">${y.n}</button>`}</li>`).join('')}</ol><span>${GB(gbDi(x))}</span></nav>
    <div class="scelte" role="group" aria-label="Colora per">${['categoria', 'livello'].map(k => `<button id="p-${k}" data-a="per" data-v="${k}" aria-pressed="${S.per === k}">Per ${k}</button>`).join('')}</div></header>
    <ol class="albero" aria-label="Elenco">${figli(x).map(({ k, gb }) => `<li><button id="e-${k.id}" data-a="apri" data-v="${k.id}" ${S.sel === k.id ? 'aria-current="true"' : ''}><span class="liv solo ${livCat(k)}">${I[livCat(k)]}</span><span>${k.n}</span><b>${GB(gb)}</b><i style="width:${gb / gbDi(x) * 100}%"></i></button></li>`).join('')}</ol>
    <div class="palco"><div id="palco"></div></div>
    <aside class="scheda" aria-label="Dettagli">${scheda(PER_ID[S.sel] || x)}</aside></section>`;
}
function scheda(x) {
  const l = livCat(x), info = x.se ? x : (x.su && x.su.se ? x.su : x), gen = { r: 'Sono dati tuoi o di un’app. Orbita non li seleziona mai da sola.', b: 'Serve al sistema, quindi non si può eliminare da qui.' };
  if (!x.lv) { const p = ['g', 'y', 'r', 'b'].map(k => [k, somma(foglie(x).filter(f => f.lv === k && !S.liberati.includes(f.id)))]).filter(k => k[1]);
    return `<h2>${x.n}</h2><p class="peso">${GB(gbDi(x))}</p><p>Scegli una voce per vedere cos’è e cosa succede se la togli.</p><ul class="quote">${p.map(([k, v]) => `<li>${liv(k)}<span>${LIVELLI[k].dice}</span><b>${GB(v)}</b></li>`).join('')}</ul>`; }
  return `<h2>${x.n}</h2><p class="peso">${GB(gbDi(x))}</p>${liv(l)}<dl>${righeInfo(info, l, gen)}</dl>${VOCI.includes(info) && !fuori(info.id) ? `<button id="inp" class="pri" data-a="inPulizia" data-v="${info.id}">Vedi nella pulizia</button>` : ''}`;
}
const righeInfo = (x, l, gen = {}) => [['Cosa succede se lo togli', x.se || gen[l]], ['Creato da', x.chi], ['Ultima modifica', x.mod], ['Dove si trova', x.via && `<code>${x.via}</code>`], ['Si può recuperare', l === 'b' ? null : l === 'r' ? 'Dal cestino, finché non lo svuoti' : l === 'g' ? 'Sì, dal cestino. Poi si ricrea da solo' : 'Sì, dal cestino finché non lo svuoti']].filter(r => r[1]).map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('');
function palco(da) {
  const p = $('#palco'); if (!p) return; const W = p.clientWidth, H = p.clientHeight; if (!W || !H) return;
  const x = PER_ID[S.nodo], voci = figli(x).map(o => ({ ...o.k, gb: o.gb, orig: o.k })), pos = LAY[S.dir](voci, W, H);
  const sotto = q => S.per === 'livello' ? `background:var(--${livCat(q.k)}f);` : '';
  p.innerHTML = pos.map(({ v, x, y, w, h }) => {
    const o = v.orig, l = livCat(o), dentro = o.kids && w > 90 && h > 70 && S.dir !== 'marea' ? (S.dir === 'planetario' ? bolle(figli(o), w * .62, h * .62, 3).map(q => `<i style="${sotto(q.v)}left:${q.x + w * .19}px;top:${q.y + h * .19}px;width:${q.w}px;height:${q.h}px"></i>`) : rettangoli(figli(o), w - 12, Math.max(1, h - 62)).map(q => `<i style="${sotto(q.v)}left:${q.x + 6}px;top:${q.y + 56}px;width:${q.w - 2}px;height:${q.h - 2}px"></i>`)).join('') : '';
    const taglia = S.dir === 'marea' ? '' : w < (S.dir === 'planetario' ? 84 : 58) || h < 40 ? 'mini' : w < 112 || h < 74 ? 'pic' : '';
    return `<button id="t-${v.id}" class="t ${taglia} ${o.kids ? 'cart' : ''} l${l}" data-a="apri" data-v="${v.id}" title="${v.n}, ${GB(v.gb)}" aria-label="${v.n}, ${GB(v.gb)}, ${l === 'm' ? 'più livelli' : 'livello ' + LIVELLI[l].nome.toLowerCase()}${o.kids ? ', apri' : ''}" ${S.sel === v.id ? 'aria-current="true"' : ''} style="left:${x}px;top:${y}px;width:${w}px;height:${h}px;--t:var(${nomeTinta(o)});${sopra(o)}${S.dir === 'marea' && S.per === 'livello' && l === 'm' ? ';background:' + quote(o) : ''}">${dentro}<span class="et"><span class="liv solo ${l}">${I[l]}</span><span class="nm">${v.n.replace('temporanei', 'tempo&shy;ranei').replace('_', '_<wbr>')}</span><b>${GB(v.gb)}</b></span></button>`;
  }).join('');
  if (da && !calmo.matches) p.animate([{ transform: `translate(${da.x}px,${da.y}px) scale(${da.w / W},${da.h / H})`, opacity: .2 }, { transform: 'none', opacity: 1 }], { duration: 420, easing: 'cubic-bezier(.2,.8,.2,1)' });
}
function apriNodo(id, da) { S.nodo = id; S.sel = null; mostra(); palco(da); dice(`${PER_ID[id].n}, ${GB(gbDi(PER_ID[id]))}`); }

/* ---- pulizia ---- */
const scelti = () => VOCI.filter(v => S.presi.has(v.id) && !fuori(v.id));
function riga(v) {
  const ap = S.aperta === v.id;
  return `<li class="voce ${ap ? 'ap' : ''}"><label for="k-${v.id}"><input type="checkbox" id="k-${v.id}" data-a="prendi" data-v="${v.id}" ${S.presi.has(v.id) ? 'checked' : ''}><span class="nm">${v.n}</span></label><span class="se">${v.se}</span><b>${GB(v.gb)}</b><button id="x-${v.id}" class="ico" data-a="dett" data-v="${v.id}" aria-expanded="${ap}" aria-label="Dettagli di ${v.n}">${I.giu}</button>${ap ? `<dl>${righeInfo(v, v.lv)}</dl>` : ''}</li>`;
}
function pulizia() {
  if (S.sit === 'vuoto') return `<section class="nulla"><h1>Niente da pulire, per ora</h1><p>Dopo la prima analisi trovi qui cosa puoi togliere e perché.</p><button id="go" class="pri" data-a="scan">Analizza</button></section>`;
  if (S.fase === 'corso') return `<section class="nulla"><h1>Sposto nel cestino</h1><p id="p-voce">Ricontrollo ogni file prima di spostarlo.</p><progress id="p-barra" max="100" value="0" aria-label="Avanzamento"></progress></section>`;
  if (S.fase === 'fine') { const gb = somma(S.ultimi.map(i => PER_ID[i])), via = S.ultimi.every(i => S.liberati.includes(i));
    return `<section class="fine"><div class="figura"><canvas id="fig" role="img" aria-label="Disco dopo la pulizia"></canvas></div><div class="testo"><h1>${via ? 'Spazio liberato' : 'Spostati nel cestino'}</h1><p class="grande"><b id="f-num" data-n="${gb}">${num(gb)}</b> GB</p>
    <p class="sotto">${via ? `Ora hai ${GB(TOTALE - gbDi(DISCO))} liberi su ${TOTALE}.` : 'Lo spazio si libera solo quando svuoti il cestino. Fino ad allora puoi rimettere tutto a posto.'}</p>
    <div class="azioni">${via ? `<button id="ok" class="pri" data-a="vista" data-v="home">Torna alla panoramica</button>` : `<button id="svuota" class="pri" data-a="chiediSvuota">Libera lo spazio ora</button><button id="ann" data-a="annulla">Rimetti a posto</button><button id="dopo" data-a="vista" data-v="home">Più tardi</button>`}</div></div></section>`; }
  const gr = [['g', VERDI, 'Si ricreano da soli. Puoi selezionarli tutti insieme.'], ['y', GIALLI, 'Probabilmente inutili. Sceglili uno per uno.'], ['r', ROSSI, 'Dati tuoi. Non sono mai selezionati in partenza.']];
  const s = scelti(), gb = somma(s);
  return `<section class="pulizia"><header><h1>Scegli cosa togliere</h1><p>Prima di toccare qualcosa vedrai un’anteprima completa.</p></header>
  ${gr.map(([l, a, d]) => { const r = restano(a); return r.length ? `<section class="gruppo ${l}" aria-labelledby="h-${l}"><header><h2 id="h-${l}">${liv(l)}</h2><p>${d}</p><b>${GB(somma(r))}</b>${l === 'g' ? `<button id="tutti" data-a="tutti">${r.every(v => S.presi.has(v.id)) ? 'Deseleziona tutti' : 'Seleziona tutti'}</button>` : ''}</header><ul>${r.map(riga).join('')}</ul></section>` : ''; }).join('')}
  <footer class="somma"><p><span>Se pulisci questo, recuperi</span> <b>${GB(gb)}</b></p><button id="ant" class="pri" data-a="anteprima" ${s.length ? '' : 'disabled'}>Vedi l’anteprima</button></footer></section>`;
}
function finestra(h) { const d = $('#dlg'); d.innerHTML = h; if (!d.open) d.showModal(); }
function anteprima() {
  const s = scelti().sort((a, b) => 'ryg'.indexOf(a.lv) - 'ryg'.indexOf(b.lv) || b.gb - a.gb), y = s.filter(v => v.lv !== 'g');
  finestra(`<h2 id="dlg-t">Sposto ${GB(somma(s))} nel cestino?</h2><p>${s.length} ${s.length === 1 ? 'gruppo' : 'gruppi'} di file. ${y.length ? `<b>${y.length} ${y.length === 1 ? 'va controllato' : 'vanno controllati'} da te.</b>` : 'Si ricreano tutti da soli.'} I file in uso verranno saltati.</p><ul>${s.map(v => `<li>${liv(v.lv)}<span>${v.n}<code>${v.via || ''}</code></span><b>${GB(v.gb)}</b></li>`).join('')}</ul><div class="azioni"><button id="si" class="pri" data-a="sposta">Sposta nel cestino</button><button id="no" data-a="chiudi">Torna indietro</button></div>`);
}
function sposta() {
  $('#dlg').close(); S.ultimi = scelti().map(v => v.id); S.fase = 'corso'; mostra(); const t0 = performance.now(), dur = calmo.matches ? 600 : 2200;
  const passo = o => { const q = Math.min(1, Math.max(0, (o - t0) / dur)), b = $('#p-barra'); if (b) { b.value = q * 100; $('#p-voce').textContent = PER_ID[S.ultimi[Math.min(S.ultimi.length - 1, Math.floor(q * S.ultimi.length))]].n; } if (q < 1) requestAnimationFrame(passo); else { S.cestino.push(...S.ultimi); S.fase = 'fine'; if (S.vista === 'pulizia') { mostra(); $('#main').focus(); } dice('Spostati nel cestino'); } };
  requestAnimationFrame(passo);
}
function conta() { const e = $('#f-num'); if (!e || calmo.matches) return; const n = +e.dataset.n, t0 = performance.now(); const p = o => { const q = Math.min(1, Math.max(0, (o - t0) / 900)), k = 1 - (1 - q) ** 3; e.textContent = num(n * k); if (q < 1 && e.isConnected) requestAnimationFrame(p); }; requestAnimationFrame(p); }

/* ---- disegno generale ---- */
function mostra() {
  const fuoco = document.activeElement && document.activeElement.id, cima = $('#main').scrollTop;
  root.dataset.dir = S.dir; root.dataset.mode = S.modo; root.dataset.vista = S.vista; leggiColori(); cornice();
  $('#main').innerHTML = { home, mappa, pulizia }[S.vista](); $('#main').scrollTop = cima;
  if (S.vista === 'mappa') palco(); if ($('#fig')) anima(); if (S.scan) numeri();
  if (fuoco) { const e = document.getElementById(fuoco); if (e && fuoco !== 'main') e.focus({ preventScroll: true }); }
  const h = `#${S.dir}-${S.vista}`; if (location.hash !== h) { try { history.replaceState(null, '', h); } catch { /* il visore può impedirlo */ } }
}
const A = {
  dir: v => { S.dir = v; mostra(); }, modo: v => { S.modo = v; mostra(); },
  vista: v => { if (S.fase === 'fine') S.fase = 'lista'; S.vista = v; if (v === 'mappa') { S.nodo = 'disco'; S.sel = null; } mostra(); $('#main').scrollTop = 0; },
  scan: () => { S.vista = 'home'; if (S.sit !== 'vuoto') { S.sit = 'normale'; $('#sit').value = 'normale'; } S.scan = { p: 0, pausa: false }; prima = performance.now(); mostra(); $('#pausa').focus(); },
  pausa: () => { S.scan.pausa = !S.scan.pausa; $('#pausa').textContent = S.scan.pausa ? 'Riprendi' : 'Metti in pausa'; dice(S.scan.pausa ? 'In pausa' : 'Analisi ripresa'); anima(); },
  stop: () => { S.scan = null; mostra(); dice('Analisi annullata'); },
  cat: v => { if (S.scan) return; S.vista = 'mappa'; apriNodo(DISCO.kids[v].id); },
  nodo: v => apriNodo(v), per: v => { S.per = v; mostra(); },
  apri: v => { const x = PER_ID[v], e = document.getElementById('t-' + v); if (x.kids) { const p = e && { x: e.offsetLeft, y: e.offsetTop, w: e.offsetWidth, h: e.offsetHeight }; apriNodo(v, p); const s = $('#su'); if (s) s.focus({ preventScroll: true }); } else { S.sel = v; mostra(); dice(`${x.n}, ${GB(x.gb)}`); } },
  inPulizia: v => { S.fase = 'lista'; S.vista = 'pulizia'; S.aperta = v; mostra(); const e = document.getElementById('x-' + v); if (e) { e.focus(); e.scrollIntoView({ block: 'center' }); } },
  prendi: v => { S.presi.has(v) ? S.presi.delete(v) : S.presi.add(v); mostra(); },
  dett: v => { S.aperta = S.aperta === v ? null : v; mostra(); },
  tutti: () => { const r = restano(VERDI), via = r.every(v => S.presi.has(v.id)); r.forEach(v => via ? S.presi.delete(v.id) : S.presi.add(v.id)); mostra(); },
  anteprima, sposta, chiudi: () => $('#dlg').close(),
  annulla: () => { S.cestino = S.cestino.filter(i => !S.ultimi.includes(i)); S.fase = 'lista'; mostra(); dice('Tutto rimesso a posto'); },
  chiediSvuota: () => { const n = S.ultimi.map(i => PER_ID[i]); finestra(`<h2 id="dlg-t">Elimino per sempre ${GB(somma(n))}?</h2><p>Tolgo dal cestino solo ciò che ci ha messo Orbita. Gli altri file nel cestino restano. <b>Dopo non si può annullare.</b></p><div class="azioni"><button id="si" class="per" data-a="svuota">Elimina per sempre</button><button id="no" data-a="chiudi" autofocus>Tieni nel cestino</button></div>`); },
  svuota: () => { $('#dlg').close(); S.liberati.push(...S.ultimi); S.cestino = S.cestino.filter(i => !S.ultimi.includes(i)); mostra(); conta(); $('#main').focus(); dice('Spazio liberato'); },
  permesso: () => finestra(`<h2 id="dlg-t">Concedi l’accesso completo al disco</h2><p>Su Mac: apri Impostazioni di Sistema, poi Privacy e sicurezza, poi Accesso completo al disco. Attiva Orbita e riavviala.</p><p>Se preferisci non farlo, l’analisi resta possibile ma alcune cartelle saranno contate come non spiegate.</p><div class="azioni"><button id="no" class="pri" data-a="chiudi">Ho capito</button></div>`),
};
document.addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (b && !b.disabled) return A[b.dataset.a](b.dataset.v); if (e.target.id === 'fig' && S.vista === 'home' && S.sit !== 'vuoto' && !S.scan) { const i = colpito(zone, e.offsetX, e.offsetY); if (i >= 0) A.cat(i); } });
document.addEventListener('mousemove', e => { if (e.target.id === 'fig' && S.vista === 'home') e.target.style.cursor = !S.scan && colpito(zone, e.offsetX, e.offsetY) >= 0 ? 'pointer' : ''; });
$('#main').addEventListener('keydown', e => { if (e.key === 'Escape' && S.vista === 'mappa' && PER_ID[S.nodo].su) apriNodo(PER_ID[S.nodo].su.id); });
$('#sit').addEventListener('change', e => { S.sit = e.target.value; S.scan = null; S.vista = 'home'; S.fase = 'lista'; S.cestino = []; S.liberati = []; mostra(); });
const ro = new ResizeObserver(() => { if (S.vista === 'mappa') palco(); anima(); }); ro.observe($('#main'));
calmo.addEventListener('change', anima);
function daIndirizzo() { const [d, v] = location.hash.slice(1).split('-'); if (DIR[d]) S.dir = d; if (['home', 'mappa', 'pulizia'].includes(v)) S.vista = v; }
addEventListener('hashchange', () => { daIndirizzo(); mostra(); });
const tema = () => { const t = root.dataset.theme; if (t) S.modo = t === 'light' ? 'chiaro' : 'scuro'; };
tema(); daIndirizzo(); mostra();
if (document.fonts) document.fonts.ready.then(() => { anima(); if (S.vista === 'mappa') palco(); });
}
