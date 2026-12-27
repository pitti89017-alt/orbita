/* I due disegni del disco: anelli e rettangoli. Solo disegno e puntatore, nessuna logica dell'app. */
const TAU = Math.PI * 2;
const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const misc = (a, b, t) => a.map((x, i) => Math.round(x + (b[i] - x) * t));
const css = c => `rgb(${c.join(' ')})`;
const luce = c => { const [r, g, b] = c.map(v => { v /= 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; }); return .2126 * r + .7152 * g + .0722 * b; };
const contrasto = (a, b) => { const [x, y] = [luce(a), luce(b)].sort((p, q) => q - p); return (x + .05) / (y + .05); };

/* Colori vicini tra loro per le voci sorelle: si gira la tinta in OKLCH partendo dalla cartella principale. */
const GIRO = { doc: -44, giochi: 40, app: 36, dev: 34, down: 26, cache: -36 };
function gira(c, gradi) {
  const [r, g, b] = c.map(v => { v /= 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; });
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  const L = .2104542553 * l + .793617785 * m - .0040720468 * s, A = 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, B = .0259040371 * l + .7827717662 * m - .808675766 * s;
  const C = Math.hypot(A, B), h = Math.atan2(B, A) + gradi * Math.PI / 180, a = C * Math.cos(h), d = C * Math.sin(h);
  const x = (L + .3963377774 * a + .2158037573 * d) ** 3, y = (L - .1055613458 * a - .0638541728 * d) ** 3, z = (L - .0894841775 * a - 1.291485548 * d) ** 3;
  return [4.0767416621 * x - 3.3077115913 * y + .2309699292 * z, -1.2684380046 * x + 2.6097574011 * y - .3413193965 * z, -.0041960863 * x - .7034186147 * y + 1.707614701 * z].map(v => Math.round(255 * lim(v <= .0031308 ? 12.92 * v : 1.055 * Math.max(v, 0) ** (1 / 2.4) - .055)));
}

class Mappa {
  constructor(tela, { punta, scegli, etichetta }) {
    Object.assign(this, { tela, etichetta, forma: 'anelli', sopra: null, scelto: null, scopri: 1, ora: new Map(), quadri: [] });
    this.x = tela.getContext('2d');
    const cerca = e => { const r = tela.getBoundingClientRect(); return this.trova(e.clientX - r.left, e.clientY - r.top); };
    tela.addEventListener('pointermove', e => { const n = cerca(e); this.evidenzia(n); tela.style.cursor = n ? 'pointer' : ''; punta(n, e); });
    tela.addEventListener('pointerleave', () => { this.evidenzia(null); punta(null); });
    tela.addEventListener('click', e => { const n = cerca(e); if (n) scegli(n); });
    this.oss = new ResizeObserver(() => this.misura());
    this.oss.observe(tela.parentElement);
  }
  chiudi() { this.oss.disconnect(); cancelAnimationFrame(this.giro); }
  misura() {
    const { clientWidth: w, clientHeight: h } = this.tela.parentElement, d = devicePixelRatio || 1;
    if (!w || !h) return;
    Object.assign(this, { w, h }); this.tela.width = w * d; this.tela.height = h * d; this.x.setTransform(d, 0, 0, d, 0, 0);
    this.R = Math.min(w, h) / 2 - 6; this.foro = Math.max(this.R * .31, Math.min(60, this.R * .5)); this.tela.parentElement.style.setProperty('--foro', this.foro + 'px');
    if (this.radice) { this.strati ||= 4; this.ora = this.arrivo = this.posti(this.radice); if (this.forma === 'rettangoli') this.riquadri(); this.disegna(); }
  }
  tema() {
    const s = getComputedStyle(document.documentElement), v = n => rgb(s.getPropertyValue(n).trim());
    this.c = { fondo: v('--foglio'), testo: v('--testo'), vuoto: v('--vuoto'), g: v('--liv-g'), y: v('--liv-y'), r: v('--liv-r'), b: v('--cat-sis') };
    for (const k of ['doc', 'giochi', 'app', 'dev', 'down', 'sis', 'cache', 'boh', 'cestino']) this.c[k] = v('--cat-' + k);
  }
  /* Il colore viene dalla cartella principale; più piccolo o più in fondo, più chiaro. */
  colore(n) {
    if (this.perLivello) return n.misto ? misc(this.c.b, this.c.fondo, .55) : n.liv === 'r' ? misc(this.c.r, this.c.fondo, .62) : n.liv === 'b' ? misc(this.c.b, this.c.fondo, .35) : this.c[n.liv];
    let c = n; while (c.prof > 1) c = c.su;
    if (n.prof < 2) return this.c[c.id] || this.c.sis;
    let m = n; while (m.prof > 2) m = m.su; /* la tinta la decide il secondo livello, chi sta dentro la eredita */
    const posto = Math.min(m.su.figli.indexOf(m), 7) / 7, fratello = n.prof > 2 ? Math.min(n.su.figli.indexOf(n), 6) : 0;
    return misc(gira(this.c[c.id], (GIRO[c.id] || 0) * posto), this.c.fondo, Math.min(.66, .08 + (n.prof - 2) * .15 + (GIRO[c.id] ? .1 : .4) * posto + fratello * .035));
  }
  /* Angolo iniziale, angolo finale e anello di ogni nodo rispetto alla cartella aperta. */
  posti(radice) {
    const m = new Map(), intero = radice.su ? radice.v : CAPACITA;
    const giu = (n, a) => { m.set(n, [a, a + n.v / intero, n.prof - radice.prof]); let b = a; for (const f of n.figli || []) { giu(f, b); b += f.v / intero; } };
    giu(radice, 0);
    if (radice.su) { /* chi sta fuori si schiaccia ai bordi, così lo zoom è continuo */
      const [i0] = this.assoluto(radice), larg = radice.v || 1;
      for (const n of Object.values(NODI)) if (!m.has(n)) { const [p0, p1] = this.assoluto(n); m.set(n, [lim((p0 - i0) / larg), lim((p1 - i0) / larg), n.prof - radice.prof]); }
    }
    return m;
  }
  fondo(n) { return Math.max(n.prof, ...(n.figli || []).filter(f => f.v).map(f => this.fondo(f))); }
  assoluto(n) { let a = 0; for (let c = n; c.su; c = c.su) for (const f of c.su.figli) { if (f === c) break; a += f.v; } return [a, a + n.v]; }
  vai(radice, { fermo, da } = {}) {
    const parto = this.forma === 'anelli' && this.ora.size ? new Map(this.ora) : null;
    const primaS = this.strati || 4, dopoS = Math.max(2.4, Math.min(5, this.fondo(radice) - radice.prof));
    this.radice = radice; this.arrivo = this.posti(radice); this.sopra = null; this.strati = dopoS;
    if (this.forma === 'rettangoli') this.riquadri();
    cancelAnimationFrame(this.giro);
    if (fermo || !this.w || matchMedia('(prefers-reduced-motion: reduce)').matches) { this.ora = this.arrivo; this.lente = null; return this.disegna(); }
    const t0 = performance.now(), dura = 420, origine = da && this.w ? da : null;
    const passo = t => {
      const q = Math.min(1, Math.max(0, (t - t0) / dura)), k = q < .5 ? 4 * q ** 3 : 1 - (-2 * q + 2) ** 3 / 2;
      if (parto) { this.ora = new Map(); for (const [n, b] of this.arrivo) { const a = parto.get(n) || [b[0], b[0], b[2]]; this.ora.set(n, a.map((x, i) => x + (b[i] - x) * k)); } } else this.ora = this.arrivo;
      this.strati = primaS + (dopoS - primaS) * k;
      this.lente = q < 1 && origine ? origine.map((x, i) => x + ([0, 0, this.w, this.h][i] - x) * k) : null;
      this.disegna(); if (q < 1) this.giro = requestAnimationFrame(passo);
    };
    this.giro = requestAnimationFrame(passo);
  }
  evidenzia(n) { if (n !== this.sopra) { this.sopra = n; this.disegna(); } }
  raggio(l) { if (l <= 0) return this.foro * Math.max(0, l + 1); const f = .8, k = this.strati; let r = this.foro, s = (this.R - this.foro) * (1 - f) / (1 - f ** k); for (let i = 1; i < Math.min(l, 6); i++) { r += s * Math.min(1, l - i); s *= f; } return Math.min(r, this.R); }
  disegna() {
    if (!this.w || !this.radice) return;
    if (!this.c) this.tema();
    this.x.clearRect(0, 0, this.w, this.h);
    this.forma === 'anelli' ? this.anelli() : this.tessere();
  }
  anelli() {
    const { x } = this, cx = this.w / 2, cy = this.h / 2, fine = this.scopri;
    const fetta = (a0, a1, r0, r1) => {
      const g0 = Math.min(.75 / r0, (a1 - a0) / 3), g1 = Math.min(.75 / r1, (a1 - a0) / 3);
      x.beginPath(); x.arc(cx, cy, r1, a0 + g1, a1 - g1); x.arc(cx, cy, r0, a1 - g0, a0 + g0, true); x.closePath();
    };
    if (!this.radice.su) { /* lo spazio libero è un arco vuoto: il cerchio intero è il disco */
      const r0 = this.raggio(1), r1 = this.raggio(2) - 1.5, usato = this.ora.get(DISCO)?.[1] ?? 0, letto = Math.min(fine, usato);
      x.fillStyle = css(this.c.vuoto); fetta(usato * TAU - TAU / 4, TAU * .75, r0, r1); x.fill();
      if (letto < usato) { x.fillStyle = css(misc(this.c.boh, this.c.fondo, .35)); fetta(letto * TAU - TAU / 4, usato * TAU - TAU / 4, r0, r1); x.fill(); } /* usato, ma non ancora letto */
    }
    this.fette = [];
    for (const [n, [p0, p1, l]] of this.ora) {
      if (l < .02 || l > 5 || !n.v) continue;
      const b1 = Math.min(p1, fine); if (b1 <= p0) continue;
      const a0 = p0 * TAU - TAU / 4, a1 = b1 * TAU - TAU / 4, r0 = Math.max(this.raggio(l), this.foro), r1 = this.raggio(l + 1) - 1.5;
      if (r1 <= r0 + .5 || (a1 - a0) * r1 < .9) continue;
      const c = this.colore(n), su = n === this.sopra || n === this.scelto;
      x.fillStyle = css(su ? misc(c, this.c.testo, .22) : c); fetta(a0, a1, r0, r1); x.fill();
      this.fette.push([n, a0, a1, r0, r1]);
    }
  }
  /* Rettangoli "squarified": ogni voce occupa un'area pari al suo peso. */
  dispone(voci, X, Y, W, H) {
    const esito = [], tot = voci.reduce((s, n) => s + n.v, 0); let resto = voci.filter(n => n.v > 0).sort((a, b) => b.v - a.v);
    const k = W * H / (tot || 1), peggio = (r, s, l) => Math.max(l * l * r[0].v * k / (s * s), s * s / (l * l * r[r.length - 1].v * k));
    while (resto.length && W > 1 && H > 1) {
      const lato = Math.min(W, H), riga = [resto[0]]; let s = resto[0].v * k, i = 1;
      while (i < resto.length && peggio([...riga, resto[i]], s + resto[i].v * k, lato) <= peggio(riga, s, lato)) { s += resto[i].v * k; riga.push(resto[i++]); }
      const spesso = s / lato; let o = 0;
      for (const n of riga) { const q = n.v * k / spesso; esito.push(W >= H ? [n, X, Y + o, spesso, q] : [n, X + o, Y, q, spesso]); o += q; }
      if (W >= H) { X += spesso; W -= spesso; } else { Y += spesso; H -= spesso; }
      resto = resto.slice(i);
    }
    return esito;
  }
  riquadri() {
    this.quadri = [];
    for (const [n, x, y, w, h] of this.dispone(this.radice.figli || [], 0, 0, this.w, this.h)) {
      const gruppo = n.figli && w > 74 && h > 58;
      this.quadri.push({ n, x, y, w, h, gruppo });
      if (gruppo) for (const [m, a, b, c, d] of this.dispone(n.figli, x + 5, y + 25, w - 10, h - 30)) this.quadri.push({ n: m, x: a, y: b, w: c, h: d, dentro: true });
    }
  }
  tessere() {
    const { x, lente: L } = this; x.save();
    if (L) { x.beginPath(); x.rect(...L); x.clip(); x.translate(L[0], L[1]); x.scale(L[2] / this.w, L[3] / this.h); }
    const carattere = getComputedStyle(document.body).fontFamily;
    const scrivi = (s, a, b, max) => { if (x.measureText(s).width > max) { while (s.length > 1 && x.measureText(s + '…').width > max) s = s.slice(0, -1); if (s.length < 4) return false; s = s.trimEnd() + '…'; } x.fillText(s, a, b); return true; };
    for (const { n, x: a, y: b, w, h, gruppo } of this.quadri) {
      const su = n === this.sopra || n === this.scelto, pieno = this.colore(n), c = gruppo ? misc(this.colore(n), this.c.fondo, .8) : pieno, vero = su ? misc(c, this.c.testo, .16) : c;
      x.fillStyle = css(vero); x.beginPath(); x.roundRect(a + 1, b + 1, Math.max(0, w - 2), Math.max(0, h - 2), Math.min(4, w / 4, h / 4)); x.fill();
      if (w < 62 || h < 26) continue;
      const [nome, peso] = this.etichetta(n), nero = [22, 22, 24], bianco = [255, 255, 255];
      x.textBaseline = 'middle'; x.fillStyle = css(contrasto(vero, bianco) >= 4.5 ? bianco : contrasto(vero, nero) >= contrasto(vero, bianco) ? nero : bianco);
      if (gruppo) { x.font = `600 13px ${carattere}`; const lp = 58; scrivi(nome, a + 9, b + 14, w - (w > 150 ? lp + 22 : 16)); x.font = `400 13px ${carattere}`; if (w > 150) { x.textAlign = 'right'; x.fillText(peso, a + w - 9, b + 14); x.textAlign = 'left'; } }
      else { x.font = `400 13px ${carattere}`; if (scrivi(nome, a + 8, b + 15, w - 14) && h > 44) scrivi(peso, a + 8, b + 32, w - 14); }
    }
    x.restore();
  }
  riquadroDi(n) { const q = this.quadri.find(q => q.n === n); return q && [q.x, q.y, q.w, q.h]; }
  trova(px, py) {
    if (this.scopri < 1) return null;
    if (this.forma === 'rettangoli') { for (let i = this.quadri.length - 1; i >= 0; i--) { const q = this.quadri[i]; if (px >= q.x && px < q.x + q.w && py >= q.y && py < q.y + q.h) return q.n; } return null; }
    const dx = px - this.w / 2, dy = py - this.h / 2, r = Math.hypot(dx, dy); let a = Math.atan2(dy, dx); if (a < -TAU / 4) a += TAU;
    return (this.fette || []).find(([, a0, a1, r0, r1]) => r >= r0 && r <= r1 + 1.5 && a >= a0 && a <= a1)?.[0] || null;
  }
}
const lim = v => Math.min(1, Math.max(0, v));
