/* Le tre figure della home, una per direzione. Ricevono quantità, non le inventano. */
const FIG = {};
const TAU = Math.PI * 2;
const caso = s => { const x = Math.sin(s * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };
const num = (n, d = 1) => n.toLocaleString('it-IT', { minimumFractionDigits: d, maximumFractionDigits: d });

/* Planetario: ogni categoria è un'orbita, l'arco è la sua quota del disco. */
FIG.planetario = (c, w, h, t, m) => {
  const stretto = w < 640, medio = w < 760, cx = medio ? w * .5 : w * .67, cy = h * (medio && !stretto ? .46 : .5);
  const R = stretto ? Math.min(w * .47, h * .66) : Math.min(w * (medio ? .42 : .315), h * (medio ? .54 : .58)), k = .68, gira = -.2;
  const punto = (r, a) => { const x = Math.cos(a) * r, y = Math.sin(a) * r * k; return [cx + x * Math.cos(gira) - y * Math.sin(gira), cy + x * Math.sin(gira) + y * Math.cos(gira)]; };
  for (let i = 0; i < 150; i++) { c.globalAlpha = .12 + caso(i) * .5; c.fillStyle = m.col.ink; const s = caso(i + 400) * 1.3 + .3; c.beginPath(); c.arc(caso(i + 90) * w, caso(i + 200) * h, s, 0, TAU); c.fill(); }
  c.globalAlpha = 1;
  const S = R * .155, luce = c.createRadialGradient(cx, cy, S * .4, cx, cy, S * 4);
  luce.addColorStop(0, m.col.alone); luce.addColorStop(1, m.col.alone0);
  c.fillStyle = luce; c.fillRect(cx - S * 4, cy - S * 4, S * 8, S * 8);
  const corpi = m.cats.map((x, i) => {
    const r = R * (.33 + .67 * i / 7), a = i * 2.42 + t * .022, lung = x.gb / TOTALE * TAU;
    return { x, i, r, a, lung, p: punto(r, a), z: Math.sin(a) };
  });
  corpi.forEach(({ x, r, a, lung }) => {
    c.lineWidth = 1; c.strokeStyle = m.col.line; c.beginPath(); c.ellipse(cx, cy, r, r * k, gira, 0, TAU); c.stroke();
    if (lung < .003) return;
    c.lineWidth = stretto ? 4 : 7; c.lineCap = 'round'; c.strokeStyle = x.col; c.beginPath(); c.ellipse(cx, cy, r, r * k, gira, a - lung, a); c.stroke();
  });
  const g = c.createRadialGradient(cx - S * .35, cy - S * .4, S * .1, cx, cy, S); g.addColorStop(0, m.col.sole1); g.addColorStop(1, m.col.sole2);
  c.fillStyle = g; c.beginPath(); c.arc(cx, cy, S, 0, TAU); c.fill();
  if (m.scan) for (let i = 0; i < 90; i++) {
    const q = (t * .45 + caso(i)) % 1, a = caso(i + 30) * TAU + q * 1.6, o = corpi[i % 8], r = R * 1.35 * (1 - q) + o.r * q, p = punto(r, a);
    c.globalAlpha = Math.sin(q * Math.PI); c.fillStyle = m.col.acc; c.beginPath(); c.arc(p[0], p[1], 1.6, 0, TAU); c.fill();
  }
  c.globalAlpha = 1;
  const zone = [];
  corpi.sort((a, b) => a.z - b.z).forEach(({ x, i, p }) => {
    if (x.gb < .05) return;
    const pr = Math.sqrt(x.gb) * R * .0098 + 3, di = Math.hypot(cx - p[0], cy - p[1]) || 1, g2 = c.createRadialGradient(p[0] + (cx - p[0]) / di * pr * .72, p[1] + (cy - p[1]) / di * pr * .72, 0, p[0], p[1], pr * 1.25);
    g2.addColorStop(0, m.col.sole1); g2.addColorStop(.3, x.col); g2.addColorStop(.62, x.col); g2.addColorStop(1, m.col.ombra);
    c.fillStyle = m.col.bg; c.beginPath(); c.arc(p[0], p[1], pr + 3, 0, TAU); c.fill();
    c.fillStyle = g2; c.beginPath(); c.arc(p[0], p[1], pr, 0, TAU); c.fill();
    const lune = Math.round(x.verde / 1.6);
    for (let j = 0; j < lune; j++) { const a = t * .35 + j / lune * TAU; c.fillStyle = m.col.g; c.beginPath(); c.arc(p[0] + Math.cos(a) * (pr + 9), p[1] + Math.sin(a) * (pr + 9), 2.3, 0, TAU); c.fill(); }
    zone.push({ i, x: p[0], y: p[1], r: pr + 14, pr, dati: x });
  });
  if (!stretto) zone.forEach(z => {
    c.textAlign = 'center'; c.lineJoin = 'round'; c.lineWidth = 6; c.strokeStyle = m.col.bg; c.font = `600 14px ${m.font}`;
    const mezzo = c.measureText(z.dati.n).width / 2 + 6, X = Math.min(w - mezzo, z.x), Y = z.y + z.pr + (z.dati.verde ? 27 : 21), s = num(z.dati.gb) + ' GB';
    c.strokeText(z.dati.n, X, Y); c.fillStyle = m.col.ink; c.fillText(z.dati.n, X, Y);
    c.font = `400 13px ${m.font}`; c.strokeText(s, X, Y + 17); c.fillStyle = m.col.mute; c.fillText(s, X, Y + 17);
  });
  return zone;
};

/* Quadrante: cento tacche, una per punto percentuale. La lancetta segna lo spazio usato. */
FIG.quadrante = (c, w, h, t, m) => {
  const cx = w / 2, cy = h / 2, R = Math.min(w, h) / 2 - 6, su = -Math.PI / 2, zone = [];
  const cassa = c.createLinearGradient(cx - R, cy - R, cx + R, cy + R);
  cassa.addColorStop(0, m.col.metallo1); cassa.addColorStop(.5, m.col.metallo2); cassa.addColorStop(1, m.col.metallo1);
  c.fillStyle = cassa; c.beginPath(); c.arc(cx, cy, R, 0, TAU); c.fill();
  c.fillStyle = m.col.smalto; c.beginPath(); c.arc(cx, cy, R * .965, 0, TAU); c.fill();
  const usato = m.cats.reduce((s, x) => s + x.gb, 0) / TOTALE;
  for (let i = 0; i < 100; i++) {
    const a = su + i / 100 * TAU, dieci = i % 10 === 0, r1 = R * .93, r2 = R * (dieci ? .875 : .9);
    c.strokeStyle = i / 100 <= usato ? m.col.ink : m.col.tacca; c.lineWidth = dieci ? 2.5 : 1.2;
    c.beginPath(); c.moveTo(cx + Math.cos(a) * r1, cy + Math.sin(a) * r1); c.lineTo(cx + Math.cos(a) * r2, cy + Math.sin(a) * r2); c.stroke();
    if (dieci) { c.fillStyle = m.col.mute; c.font = `600 ${Math.max(13, R * .05)}px ${m.font}`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(i, cx + Math.cos(a) * R * .815, cy + Math.sin(a) * R * .815); }
  }
  c.textBaseline = 'alphabetic';
  let a = su;
  m.cats.forEach((x, i) => {
    const d = x.gb / TOTALE * TAU; if (d < .004) return;
    c.lineCap = 'butt'; c.lineWidth = R * .13; c.strokeStyle = x.col; c.beginPath(); c.arc(cx, cy, R * .685, a + .006, a + Math.max(.008, d - .006)); c.stroke();
    let b = a; [['verde', m.col.g], ['giallo', m.col.y]].forEach(([q, col]) => { const e = x[q] / TOTALE * TAU; if (e > .003) { c.lineWidth = R * .028; c.strokeStyle = col; c.beginPath(); c.arc(cx, cy, R * .595, b + .006, b + e); c.stroke(); b += e; } });
    zone.push({ i, arco: [a, a + d], cx, cy, r1: R * .56, r2: R * .76 }); a += d;
  });
  if (usato > 0) { c.textAlign = 'center'; c.fillStyle = m.col.ink; c.font = `600 ${R * .15}px ${m.font}`; c.fillText(Math.round(usato * 100) + '%', cx, cy + R * .34); c.fillStyle = m.col.mute; c.font = `500 ${Math.max(13, R * .047)}px ${m.font}`; c.fillText('in uso', cx, cy + R * .42); }
  const vibra = m.scan ? Math.sin(t * 9) * .006 : 0, la = su + usato * TAU + vibra, ux = Math.cos(la), uy = Math.sin(la), px = -uy, py = ux;
  const lama = (dx, dy, col) => { c.fillStyle = col; c.beginPath(); const P = (r, s) => [cx + ux * R * r + px * R * s + dx, cy + uy * R * r + py * R * s + dy]; c.moveTo(...P(-.17, .02)); c.lineTo(...P(.1, .012)); c.lineTo(...P(.5, .022)); c.lineTo(...P(.88, 0)); c.lineTo(...P(.5, -.022)); c.lineTo(...P(.1, -.012)); c.lineTo(...P(-.17, -.02)); c.closePath(); c.fill(); };
  lama(R * .012, R * .018, m.col.ombra); lama(0, 0, m.col.acc);
  c.strokeStyle = m.col.riflesso; c.lineWidth = 1; c.beginPath(); c.moveTo(cx + ux * R * .1, cy + uy * R * .1); c.lineTo(cx + ux * R * .87, cy + uy * R * .87); c.stroke();
  c.fillStyle = m.col.metallo2; c.beginPath(); c.arc(cx, cy, R * .042, 0, TAU); c.fill(); c.fillStyle = m.col.smalto; c.beginPath(); c.arc(cx, cy, R * .014, 0, TAU); c.fill();
  return zone;
};

/* Marea: il disco è un recipiente. L'area di ogni strato è proporzionale ai GB. */
const quotaAltezza = q => { let lo = -1, hi = 1; for (let i = 0; i < 28; i++) { const y = (lo + hi) / 2, ar = (Math.asin(y) + y * Math.sqrt(1 - y * y)) / Math.PI + .5; ar < q ? lo = y : hi = y; } return (lo + hi) / 2; };
FIG.marea = (c, w, h, t, m) => {
  const largo = w > 520, R = Math.min(h / 2 - 10, largo ? (w - 206) / 2 : w / 2 - 10), cx = largo ? R + 10 : w / 2, cy = h / 2, zone = [];
  c.save(); c.beginPath(); c.arc(cx, cy, R, 0, TAU); c.fillStyle = m.col.vaso; c.fill(); c.clip();
  let cum = m.cats.reduce((s, x) => s + x.gb, 0);
  const cime = m.cats.map(() => 0);
  for (let i = 7; i >= 0; i--) { cime[i] = cy - quotaAltezza(cum / TOTALE) * R; cum -= m.cats[i].gb; }
  for (let i = 7; i >= 0; i--) {
    const amp = R * (i === 7 ? .02 : .011) * (m.scan ? 1.9 : 1);
    c.fillStyle = m.cats[i].col; c.beginPath(); c.moveTo(cx - R, cy + R);
    for (let x = -R; x <= R; x += 6) c.lineTo(cx + x, cime[i] + Math.sin(x / R * (4 + i * .5) + t * (.55 + i * .07) + i * 2) * amp);
    c.lineTo(cx + R, cy + R); c.closePath(); c.fill();
  }
  const pelo = cime[7], n = m.scan ? 60 : 22;
  if (m.verde > .1) for (let i = 0; i < n; i++) { const q = (t * (.05 + caso(i) * .06) + caso(i + 50)) % 1, y = m.scan ? cy - R + q * (pelo - cy + R) : pelo + R * .3 * (1 - q), x = cx + (caso(i + 9) - .5) * R * 1.3 + Math.sin(t + i) * 5; c.globalAlpha = Math.sin(q * Math.PI) * .9; c.fillStyle = m.scan ? m.col.acc : m.col.g; c.beginPath(); c.arc(x, y, 2 + caso(i + 70) * 4, 0, TAU); c.fill(); }
  c.globalAlpha = 1; c.restore();
  c.lineWidth = 3; c.strokeStyle = m.col.bordo; c.beginPath(); c.arc(cx, cy, R, 0, TAU); c.stroke();
  c.lineWidth = R * .022; c.lineCap = 'round'; c.strokeStyle = m.col.riflesso; c.beginPath(); c.arc(cx, cy, R * .93, Math.PI * 1.08, Math.PI * 1.32); c.stroke();
  const et = m.cats.map((x, i) => ({ x, i, y: (cime[i] + (i ? cime[i - 1] : cy + R)) / 2 }));
  et.forEach(e => { e.ly = e.y; zone.push({ i: e.i, fascia: [cime[e.i], e.i ? cime[e.i - 1] : cy + R], cx, cy, R }); });
  if (largo) {
    const passo = Math.min(44, (h - 24) / 8);
    et.sort((a, b) => a.y - b.y);
    for (let j = 1; j < 8; j++) et[j].ly = Math.max(et[j].ly, et[j - 1].ly + passo);
    const fuori = et[7].ly - (h - 26); if (fuori > 0) { et[7].ly -= fuori; for (let j = 6; j >= 0; j--) et[j].ly = Math.min(et[j].ly, et[j + 1].ly - passo); }
    et.forEach(({ x, y, ly, i }) => {
      if (x.gb < .05) return;
      const dx = Math.sqrt(Math.max(0, R * R - (y - cy) ** 2)), X = cx + R + 34;
      c.strokeStyle = m.col.filo; c.lineWidth = 1.5; c.beginPath(); c.moveTo(cx + dx + 3, y); c.lineTo(X - 14, ly); c.lineTo(X - 6, ly); c.stroke();
      c.textAlign = 'left'; c.fillStyle = m.col.ink; c.font = `600 15px ${m.font}`; c.fillText(x.n, X, ly - 1); c.fillStyle = m.col.mute; c.font = `500 14px ${m.font}`; c.fillText(num(x.gb) + ' GB', X, ly + 16);
      zone.push({ i, box: [X - 6, ly - 18, 190, 40] });
    });
  }
  return zone;
};
function colpito(zone, x, y) {
  for (const z of [...zone].reverse()) {
    if (z.box) { if (x > z.box[0] && y > z.box[1] && x < z.box[0] + z.box[2] && y < z.box[1] + z.box[3]) return z.i; }
    else if (z.arco) { const r = Math.hypot(x - z.cx, y - z.cy); let a = Math.atan2(y - z.cy, x - z.cx); if (a < -Math.PI / 2) a += TAU; if (r > z.r1 && r < z.r2 && a >= z.arco[0] && a < z.arco[1]) return z.i; }
    else if (z.fascia) { if (Math.hypot(x - z.cx, y - z.cy) < z.R && y >= z.fascia[0] && y < z.fascia[1]) return z.i; }
    else if (Math.hypot(x - z.x, y - z.y) < z.r) return z.i;
  }
  return -1;
}
