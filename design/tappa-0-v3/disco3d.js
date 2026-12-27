/* Il disco come oggetto: ogni cartella è un blocco di ardesia con i bordi in metallo.
   I pezzi che si possono togliere sono accesi. Si disegna solo quando qualcosa cambia. */
/* Posizioni provate per scrivere un nome sul blocco: prima il centro, poi verso i bordi. */
const POSTI = Array.from({ length: 23 }, (_, i) => .5 + (i % 2 ? 1 : -1) * Math.ceil(i / 2) * .042).flatMap(k => [[k, .5], [k, .42], [k, .58]]);
class Disco3D {
  static puo() { try { const c = document.createElement('canvas'); return !!c.getContext('webgl2'); } catch { return false; } }
  constructor(tela, { punta, scegli, etichetta, perso }) {
    Object.assign(this, { tela, etichetta, forma: 'anelli', sopra: null, scelto: null, scopri: 1, luce: 'g', pezzi: [], uscenti: [] });
    const r = this.r = new T3.WebGLRenderer({ canvas: tela, antialias: true, alpha: true, powerPreference: 'low-power' });
    r.toneMapping = T3.NeutralToneMapping; r.shadowMap.enabled = true; r.shadowMap.type = T3.PCFSoftShadowMap; r.setClearAlpha(0);
    this.s = new T3.Scene(); this.cam = new T3.PerspectiveCamera(22, 1, .1, 30); this.raggi = new T3.Raycaster();
    this.gruppo = new T3.Group(); this.s.add(this.gruppo);
    const sole = this.sole = new T3.DirectionalLight(0xfffbf6, 2.6); sole.position.set(-1.9, 1.5, 2.5); sole.castShadow = true; sole.shadow.mapSize.set(2048, 2048); sole.shadow.radius = 5; sole.shadow.bias = -.0004; sole.shadow.normalBias = .006;
    Object.assign(sole.shadow.camera, { left: -1.5, right: 1.5, top: 1.5, bottom: -1.5, near: .5, far: 7 }); this.s.add(sole);
    this.bagliore = new T3.PointLight(0xffffff, 0, 1.1, 1.6); this.s.add(this.bagliore);
    const terra = new T3.Mesh(new T3.PlaneGeometry(6, 6), this.ombra = new T3.ShadowMaterial({ opacity: .5 })); terra.position.z = -.04; terra.receiveShadow = true; this.s.add(terra);
    this.stanze = { scuro: this.studio('#0c0d0f'), chiaro: this.studio('#a9abb0') }; this.materiali();
    const cerca = e => { const q = tela.getBoundingClientRect(); return this.trova(e.clientX - q.left, e.clientY - q.top); };
    tela.addEventListener('pointermove', e => { const n = cerca(e); this.evidenzia(n); tela.style.cursor = n ? 'pointer' : ''; punta(n, e); });
    tela.addEventListener('pointerleave', () => { this.evidenzia(null); punta(null); });
    tela.addEventListener('click', e => { const n = cerca(e); if (n) scegli(n); });
    tela.addEventListener('webglcontextlost', perso, { once: true });
    this.oss = new ResizeObserver(() => this.misura());
  }
  attacca() { this.oss.observe(this.tela.parentElement); }
  chiudi() { this.oss.disconnect(); cancelAnimationFrame(this.giro); this.giro = 0; this.t0 = null; }
  vuota(a) { a.forEach(m => { this.gruppo.remove(m); m.geometry.dispose(); }); a.length = 0; }
  /* Luci da studio fotografico: servono solo a dare riflessi al metallo. */
  studio(stanza) {
    const s = new T3.Scene(), luce = (x, y, z, w, h, d, c, k) => { const m = new T3.Mesh(new T3.BoxGeometry(w, h, d), new T3.MeshBasicMaterial({ color: new T3.Color(c).multiplyScalar(k) })); m.position.set(x, y, z); s.add(m); };
    s.add(new T3.Mesh(new T3.BoxGeometry(12, 12, 12), new T3.MeshBasicMaterial({ color: stanza, side: T3.BackSide })));
    luce(-2.5, 3.4, 4.6, 3.6, 1.1, .1, '#fffaf3', 10); luce(-5.2, .5, 1.6, .1, 4.5, 1.6, '#fff4e8', 7); luce(4.8, -2.4, 2.4, .1, 2.6, 1, '#dfe8ff', 2.4); luce(-.6, -5.4, 1.9, 7, .1, 1.5, '#fff8ef', 3.6);
    const p = new T3.PMREMGenerator(this.r); const t = p.fromScene(s, .035).texture; p.dispose(); return t;
  }
  materiali() {
    const foto = (src, colore) => { const t = new T3.Texture(), i = new Image(); i.onload = () => { t.image = i; t.needsUpdate = true; this.chiedi(); }; i.src = src; t.wrapS = t.wrapT = T3.RepeatWrapping; t.repeat.set(.9, .9); t.anisotropy = 8; if (colore) t.colorSpace = T3.SRGBColorSpace; return t; };
    this.t = { colore: foto(PIETRA.colore, true), rilievo: foto(PIETRA.rilievo) };
    const pietra = () => new T3.MeshStandardMaterial({ map: this.t.colore, normalMap: this.t.rilievo, normalScale: new T3.Vector2(1.15, 1.15), roughness: .74, metalness: .08 });
    const metallo = () => new T3.MeshStandardMaterial({ roughness: .27, metalness: 1 });
    this.m = { toni: [0, 1, 2, 3, 4].map(pietra), chiaro: pietra(), acceso: pietra(), accesoSu: pietra(), base: metallo(), bordo: metallo(), bordoSu: metallo(), bordoAcceso: new T3.MeshStandardMaterial({ roughness: .4, metalness: .3 }) };
    /* i blocchi non hanno il fondo: l'ombra va calcolata su entrambe le facce */
    for (const m of Object.values(this.m).flat()) m.shadowSide = T3.DoubleSide;
    this.m.acceso.emissiveMap = this.m.accesoSu.emissiveMap = this.t.colore;
  }
  tema() {
    const s = getComputedStyle(document.documentElement), v = n => s.getPropertyValue(n).trim(), k = this.m, scuro = document.documentElement.dataset.tema === 'scuro';
    const luce = new T3.Color(v(this.luce === 'y' ? '--liv-y' : '--luce'));
    this.s.environment = this.stanze[scuro ? 'scuro' : 'chiaro']; this.r.toneMappingExposure = scuro ? 1.22 : .95; this.s.environmentIntensity = scuro ? .95 : .9; this.ombra.opacity = scuro ? .6 : .2; this.sole.intensity = scuro ? 2.7 : 2.3;
    k.toni.forEach((m, i) => m.color.set(scuro ? '#93979e' : '#8d9097').multiplyScalar(1 - i * (scuro ? .10 : .05))); k.chiaro.color.set(scuro ? '#d2d4d9' : '#d9dbdf');
    for (const m of [k.acceso, k.accesoSu]) { m.color.copy(luce).multiplyScalar(scuro ? .24 : .8); m.emissive.copy(luce); } k.acceso.emissiveIntensity = scuro ? 1.2 : .8; k.accesoSu.emissiveIntensity = scuro ? 2.3 : 1.3;
    k.bordoAcceso.color.copy(luce).multiplyScalar(.5); k.bordoAcceso.emissive.copy(luce); k.bordoAcceso.emissiveIntensity = scuro ? .34 : .3;
    k.bordo.color.set(scuro ? '#c4bbb0' : '#d6d2cc'); k.bordoSu.color.set('#f3ece2'); k.base.color.set(scuro ? '#55565a' : '#b9babd'); k.base.roughness = .5;
    this.bagliore.color.copy(luce); this.forzaLuce = scuro ? .5 : .16; this.accendi(); this.chiedi();
  }
  misura() {
    if (!this.tela.parentElement) return; const { clientWidth: w, clientHeight: h } = this.tela.parentElement; if (!w || !h) return;
    Object.assign(this, { w, h }); this.r.setPixelRatio(Math.min(devicePixelRatio || 1, 2)); this.r.setSize(w, h, false);
    const su = 57 * Math.PI / 180, c = this.cam, mezzo = Math.tan(c.fov * Math.PI / 360); c.aspect = w / h; c.updateProjectionMatrix();
    let d = 7, cy = 0;
    for (let k = 0; k < 6; k++) {
      c.position.set(0, cy - Math.cos(su) * d, Math.sin(su) * d); c.lookAt(0, cy, 0); c.updateMatrixWorld();
      let x = 0, y0 = 9, y1 = -9; for (let i = 0; i < 72; i++) for (const z of [-.03, .05]) { const v = new T3.Vector3(Math.sin(i / 72 * TAU), Math.cos(i / 72 * TAU), z).project(c); x = Math.max(x, Math.abs(v.x)); y0 = Math.min(y0, v.y); y1 = Math.max(y1, v.y); }
      cy += (y0 + y1) / 2 * mezzo * d / Math.sin(su); d *= Math.max(x, (y1 - y0) / 2) / .965;
    }
this.scritte(); this.disegna();
  }
  /* Anelli: raggio interno di ogni livello, sempre più sottili verso fuori. */
  raggio(l) { const f = .75, F = .3; return F + (1 - F) * (1 - f ** (l - 1)) / (1 - f ** this.strati); }
  alto(l) { return [.13, .13, .092, .064, .046, .034][l] || .03; }
  /* Settore di anello con gli spigoli smussati. Gruppo 0 la faccia di pietra, gruppo 1 i fianchi di metallo. */
  settore(a0, a1, r0, r1, h) {
    const aria = .0042, larg = (a1 - a0) * r1, b = Math.max(.0008, Math.min(.0105, larg * .16, (r1 - r0) * .12)), g = Math.min(aria, larg * .12) + b;
    const A = [a0 + g / r1, a1 - g / r1], B = [a0 + g / r0, a1 - g / r0]; if (B[1] < B[0]) B[0] = B[1] = (a0 + a1) / 2; if (A[1] <= A[0]) return null;
    const n = Math.max(1, Math.ceil((a1 - a0) / .05)), giro = [], pt = (r, a, nx, ny) => giro.push([r * Math.sin(a), r * Math.cos(a), nx, ny]);
    const R1 = r1 - aria - b, R0 = r0 + aria + b, tang = (a, s) => [s * Math.cos(a), -s * Math.sin(a)];
    for (let i = 0; i <= n; i++) { const a = A[0] + (A[1] - A[0]) * i / n; pt(R1, a, Math.sin(a), Math.cos(a)); }
    pt(R1, A[1], ...tang(a1, 1)); pt(R0, B[1], ...tang(a1, 1));
    for (let i = n; i >= 0; i--) { const a = B[0] + (B[1] - B[0]) * i / n; pt(R0, a, -Math.sin(a), -Math.cos(a)); }
    pt(R0, B[0], ...tang(a0, -1)); pt(R1, A[0], ...tang(a0, -1));
    const p = [], nn = [], uv = [], id = [], m = giro.length, q = Math.SQRT1_2;
    giro.forEach(([x, y]) => { p.push(x, y, h); nn.push(0, 0, 1); uv.push(x, y); });
    for (let i = 0; i < n; i++) { const a = i, c = i + 1, d = 2 * n + 3 - i, e = d - 1; id.push(a, d, c, c, d, e); }
    const faccia = id.length;
    for (const [s, z, k, u] of [[0, h, .35, .94], [q, h - b * (1 - q), q, q], [1, h - b, 1, 0], [1, 0, 1, 0]]) giro.forEach(([x, y, a, c]) => { p.push(x + a * b * s, y + c * b * s, z); nn.push(a * k, c * k, u); uv.push(x, y); });
    for (let f = 1; f < 4; f++) for (let i = 0; i < m; i++) { const j = (i + 1) % m, a = f * m + i, c = f * m + j; id.push(a, a + m, c, c, a + m, c + m); }
    const o = new T3.BufferGeometry(); o.setAttribute('position', new T3.Float32BufferAttribute(p, 3)); o.setAttribute('normal', new T3.Float32BufferAttribute(nn, 3)); o.setAttribute('uv', new T3.Float32BufferAttribute(uv, 2)); o.setIndex(id);
    o.addGroup(0, faccia, 0); o.addGroup(faccia, id.length - faccia, 1); return o;
  }
  pezzo(geo, mat, dati = {}) { const m = new T3.Mesh(geo, mat); m.castShadow = m.receiveShadow = true; m.userData = dati; this.gruppo.add(m); return m; }
  acceso(n) { return n.accende === this.luce; }
  vesti(m) {
    const { n } = m.userData; if (!n) return; const su = n === this.sopra || n === this.scelto, a = this.acceso(n), k = this.m;
    m.material = a ? [su ? k.accesoSu : k.acceso, k.bordoAcceso] : [su ? k.chiaro : k.toni[Math.min(4, (n.prof - 1) + (n.su.figli.indexOf(n) % 2))], su ? k.bordoSu : k.bordo];
    m.userData.su = su ? .035 : 0;
  }
  vai(radice, { fermo } = {}) {
    this.radice = radice; this.sopra = null; const fondo = n => Math.max(n.prof, ...(n.figli || []).filter(f => f.v).map(fondo));
    this.strati = Math.max(2.3, Math.min(5, fondo(radice) - radice.prof)); this.vuota(this.uscenti); this.uscenti = this.pezzi; this.pezzi = [];
    const intero = radice.su ? radice.v : CAPACITA; this.usato = radice.v / intero;
    /* la piastra sotto è il disco intero: dove non c'è pietra, c'è spazio libero */
    const piastra = this.pezzo(this.settore(0, TAU - .0001, this.raggio(1) - .012, this.raggio(2) + .004, .022), [this.m.base, this.m.base]); piastra.position.z = -.03; this.pezzi.push(piastra);
    const metti = (n, a, q, l) => { const g = this.settore(a * TAU, (a + q) * TAU, this.raggio(l), this.raggio(l + 1), this.alto(l)); if (g) { const m = this.pezzo(g, null, { n, a, q, l }); this.vesti(m); this.pezzi.push(m); } };
    const giu = (n, a) => {
      const l = n.prof - radice.prof + 1; if (l > 5) return; let b = a, resto = 0; const largo = q => q * TAU * this.raggio(l + 1);
      for (const f of (n.figli || []).filter(f => f.v).sort((x, y) => y.v - x.v)) { const q = f.v / intero; if (largo(q) < .022) { resto += q; continue; } metti(f, b, q, l); giu(f, b); b += q; }
      if (largo(resto) > .01) metti(n, b, resto, l);
    };
    giu(radice, 0); this.accendi(); this.scritte();
    if (fermo || matchMedia('(prefers-reduced-motion: reduce)').matches) { this.vuota(this.uscenti); this.t0 = null; return this.disegna(); }
    this.t0 = performance.now(); this.tela.parentElement.classList.add('muove'); this.chiedi();
  }
  /* La luce sta sopra il gruppo acceso più grande e colora i blocchi vicini; sui blocchi grandi è più debole, così i nomi restano leggibili. */
  accendi() { const a = this.pezzi.filter(m => m.userData.n && this.acceso(m.userData.n)).sort((x, y) => y.userData.q - x.userData.q)[0]; if (!a || this.scopri < 1) { this.bagliore.intensity = 0; return; } const { a: i, q, l } = a.userData, g = (i + q / 2) * TAU, r = (this.raggio(l) + this.raggio(l + 1)) / 2; this.bagliore.position.set(r * Math.sin(g), r * Math.cos(g), this.alto(l) + .14); this.bagliore.intensity = (this.forzaLuce || 0) * Math.min(1, .045 / q); }
  evidenzia(n) { if (n !== this.sopra) { this.sopra = n; this.chiedi(); } }
  chiedi() { if (!this.giro && this.tela.isConnected) this.giro = requestAnimationFrame(t => { this.giro = 0; this.quadro(t); }); }
  disegna() { this.quadro(performance.now()); }
  quadro(t) {
    if (!this.w || !this.radice || !this.tela.isConnected) return; let ancora = false;
    const morb = x => 1 - (1 - lim(x)) ** 3, e = this.t0 == null ? 1e9 : Math.max(0, t - this.t0), calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
    for (const m of this.uscenti) { const k = morb(e / 170); m.scale.z = Math.max(.001, 1 - k); m.position.z = -.05 * k; }
    if (e >= 170 && this.uscenti.length) this.vuota(this.uscenti); if (this.uscenti.length) ancora = true;
    const letto = this.scopri < 1 ? this.scopri : 2;
    for (const m of this.pezzi) {
      const { n, a, l } = m.userData; if (!n) { m.visible = true; continue; } this.vesti(m);
      const entra = this.t0 == null ? 1 : morb((e - 120 - a * 150 - l * 45) / 300); if (entra < 1) ancora = true;
      const cala = letto === 2 ? 1 : morb((letto - a) / .035); m.visible = cala > 0 && entra > 0; m.scale.z = Math.max(.001, entra);
      const z0 = m.userData.z ?? 0, z1 = m.userData.su; m.userData.z = calmo || Math.abs(z1 - z0) < .001 ? z1 : z0 + (z1 - z0) * .32; if (m.userData.z !== z1) ancora = true;
      m.position.z = m.userData.z + (1 - cala) * .3;
    }
    this.lastra(letto); if ((letto === 2) !== this.finita) { this.finita = letto === 2; this.accendi(); }
    if (!ancora && this.t0 != null) { this.t0 = null; this.tela.parentElement.classList.remove('muove'); }
    this.r.render(this.s, this.cam); if (ancora) this.chiedi();
  }
  /* Prima dell'analisi lo spazio usato è una lastra unica: l'analisi la taglia in blocchi. */
  lastra(letto) {
    if (this.intera) { this.gruppo.remove(this.intera); this.intera.geometry.dispose(); this.intera = null; }
    if (letto >= this.usato || this.radice.su) return; const g = this.settore(letto * TAU, this.usato * TAU, this.raggio(1), this.raggio(3), this.alto(2)); if (g) this.intera = this.pezzo(g, [this.m.toni[1], this.m.bordo]);
  }
  punto(r, g, z) { const v = new T3.Vector3(r * Math.sin(g), r * Math.cos(g), z).project(this.cam); return [(v.x + 1) / 2 * this.w, (1 - v.y) / 2 * this.h]; }
  puntoDi(n) { const m = this.pezzi.find(p => p.userData.n === n); if (!m) return null; const { a, q, l } = m.userData; return this.punto((this.raggio(l) + this.raggio(l + 1)) / 2, (a + q / 2) * TAU, this.alto(l)); }
  /* Nomi scritti sui blocchi del primo anello, solo dove ci stanno. */
  scritte() {
    const c = this.tela.parentElement; c.querySelectorAll('.incisa').forEach(x => x.remove()); if (!this.w || !this.radice) return;
    const px = Math.hypot(...[0, 1].map(i => this.punto(1, TAU / 4, 0)[i] - this.punto(0, 0, 0)[i])); c.style.setProperty('--foro', this.raggio(1) * px + 'px'); const [cx, cy] = this.punto(0, 0, .02); c.style.setProperty('--cx', cx + 'px'); c.style.setProperty('--cy', cy + 'px');
    if (this.scopri < 1) return; const x = document.createElement('canvas').getContext('2d'); x.font = `500 13px ${getComputedStyle(document.body).fontFamily}`;
    const lungo = t => x.measureText(t).width, visti = new Set();
    for (const m of this.pezzi) {
      const { n, a, q, l } = m.userData; if (!n || l !== 1 || visti.has(n)) continue; visti.add(n);
      const p = this.etichetta(n)[0].split(' '), modi = [p]; for (let i = 1; i < p.length; i++) modi.push([p.slice(0, i).join(' '), p.slice(i).join(' ')]); modi[0] = [p.join(' ')];
      let ok = null;
      for (const righe of modi.sort((A, B) => A.length - B.length || Math.max(...A.map(lungo)) - Math.max(...B.map(lungo)))) {
        const W = Math.max(...righe.map(lungo)) / 2 + 4, H = righe.length * 8 - 1;
        for (const [k, t] of POSTI) { const [ex, ey] = this.punto(this.raggio(1) + (this.raggio(2) - this.raggio(1)) * t, (a + q * k) * TAU, this.alto(1)); if ([[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]].every(([i, j]) => this.sopraBlocco(ex + i * W, ey + j * H, m.userData))) { ok = { righe, ex, ey }; break; } }
        if (ok) break;
      }
      if (!ok) continue; const e = document.createElement('span'); e.className = 'incisa' + (this.acceso(n) ? ' accesa' : ''); e.setAttribute('aria-hidden', 'true'); ok.righe.forEach((s, i) => { if (i) e.append(document.createElement('br')); e.append(s); }); e.style.left = ok.ex + 'px'; e.style.top = ok.ey + 'px'; c.append(e);
    }
  }
  riquadroDi() { return null; }
  /* Il punto dello schermo cade sulla faccia di questo blocco? Conto diretto, senza cercare tra i triangoli. */
  sopraBlocco(px, py, { a, q, l }) {
    const o = this.cam.position, v = new T3.Vector3(px / this.w * 2 - 1, 1 - py / this.h * 2, .5).unproject(this.cam).sub(o), k = (this.alto(l) - o.z) / v.z, x = o.x + v.x * k, y = o.y + v.y * k, r = Math.hypot(x, y), g = ((Math.atan2(x, y) / TAU) % 1 + 1) % 1;
    return r > this.raggio(l) + .01 && r < this.raggio(l + 1) - .01 && g > a && g < a + q;
  }
  tocca(px, py, quali) { this.gruppo.updateMatrixWorld(); this.raggi.setFromCamera(new T3.Vector2(px / this.w * 2 - 1, 1 - py / this.h * 2), this.cam); return this.raggi.intersectObjects(quali, false)[0]?.object.userData.n || null; }
  trova(px, py) { return this.scopri < 1 || !this.w ? null : this.tocca(px, py, this.pezzi.filter(m => m.userData.n)); }
}
