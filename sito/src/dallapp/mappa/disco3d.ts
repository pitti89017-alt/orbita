// Copiato da ui/src con «npm run mappa»: non modificare qui.
import {
  BackSide, BoxGeometry, type BufferGeometry, CanvasTexture, Color, DirectionalLight, DoubleSide, Group, type Material, Mesh, MeshBasicMaterial, MeshStandardMaterial,
  NeutralToneMapping, PCFSoftShadowMap, PerspectiveCamera, PlaneGeometry, PMREMGenerator, PointLight, Raycaster, RepeatWrapping,
  Scene, ShadowMaterial, SRGBColorSpace, Texture, Vector2, Vector3, WebGLRenderer,
} from 'three';
import { disponi, type Pezzo, raggio } from './anelli';
import { curva, tra } from './curva';
import { calmo, type Disegno, tocca, type Tocchi } from './disegno';
import type { Nodo } from './nodo';
import { altezza, chiavi, formaDi, passaggio } from './passaggio';
import { pietra as coloreUrl } from '../../mappa/immagini';
import { rilievo as rilievoUrl } from '../../mappa/immagini';
import { type Forma, GIRO, passiPer, piega, settore, vivo } from './settore';

type Dati = {
  alzato: number;
  chiave: string;
  forma: Forma;
  /** Durante un passaggio: da dove a dove. */
  tragitto?: [Forma, Forma];
  /** Il tono da prendere a metà strada. */
  poi?: number;
  /** È la voce tolta, o ci stava dentro. */
  stacca?: boolean;
};
type Blocco = Mesh & { userData: Partial<Pezzo> & Dati };
type Pieno = Mesh & { userData: Pezzo & Dati };
/** Un passaggio da una cartella a un'altra. `attesa` è la parte di tempo prima che i blocchi si muovano; `luce` va da un posto e una forza ad altri. */
type Moto = { inizio: number | null; durata: number; attesa: number; giro: number; luce: [Vector3, number, Vector3, number] };
/** L'analisi in corso: a che parte del giro deve arrivare ogni gruppo, e dov'è adesso. */
type Lettura = { mete: [Nodo, number][]; ora: Map<string, number>; usati: number };

const pieno = (b: Blocco): b is Pieno => b.userData.nodo !== undefined;
const lim = (x: number) => Math.min(1, Math.max(0, x));
const morbido = (x: number) => 1 - (1 - lim(x)) ** 3;
/** Punti provati per scrivere un nome su un blocco, prima il centro e poi verso i bordi: [parte dell'arco, parte dello spessore]. */
const POSTI = Array.from({ length: 19 }, (_, i) => 0.5 + (i % 2 ? -1 : 1) * Math.ceil(i / 2) * 0.05).flatMap(k => [0.5, 0.6, 0.4].map(t => [k, t] as const));
/** Aprire una cartella parte piano, corre e si posa. La voce tolta invece scatta subito. */
const APRE = curva(0.42, 0, 0.08, 1);
const ESCE = curva(0.23, 1, 0.32, 1);
const PIASTRA = 'piastra';
const CONTORNO = [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]] as const;

/**
 * Il disco come oggetto: ogni cartella è un blocco di ardesia con i bordi in metallo e i pezzi che si possono togliere
 * sono accesi. Si disegna solo quando qualcosa cambia: da fermo non consuma niente.
 */
export class Disco3D implements Disegno {
  luce: 'g' | 'y' = 'g';
  readonly tela = document.createElement('canvas');

  private readonly disegnatore: WebGLRenderer;
  private readonly scena = new Scene();
  private readonly camera = new PerspectiveCamera(22, 1, 0.1, 30);
  private readonly gruppo = new Group();
  private readonly sole = new DirectionalLight(0xfffbf6, 2.6);
  private readonly bagliore = new PointLight(0xffffff, 0, 1.1, 1.6);
  private readonly ombra = new ShadowMaterial({ opacity: 0.5 });
  private readonly raggi = new Raycaster();
  private readonly stanze: Record<'scuro' | 'chiaro', Texture>;
  private readonly m;
  private readonly osserva = new ResizeObserver(() => this.misura());
  private readonly ascolta = new AbortController();
  private readonly tocchi: Tocchi;
  private blocchi: Blocco[] = [];
  private uscenti: Blocco[] = [];
  private readonly scritte: HTMLElement[] = [];
  private penna: CanvasRenderingContext2D | null = null;
  private radice: Nodo | null = null;
  private sopra: Nodo | null = null;
  private lettura: Lettura | null = null;
  private voluto: Nodo | null = null;
  private strati = 3;
  private largo = 0;
  private alto = 0;
  private giro = 0;
  private partenza: number | null = null;
  private moto: Moto | null = null;
  /** Cosa fare quando il passaggio in corso è finito. */
  private coda: (() => void) | null = null;
  private pausa = 0;
  private forzaLuce = 0;
  private disegnata = false;

  /** Errore se la scheda grafica non c'è. Con `veloce` anche se il 3D lo farebbe il processore: chi chiama passa ai rettangoli. */
  constructor(tocchi: Tocchi = {}, veloce = false) {
    this.tocchi = tocchi;
    const r = (this.disegnatore = new WebGLRenderer({ canvas: this.tela, antialias: true, alpha: true, powerPreference: 'low-power', failIfMajorPerformanceCaveat: veloce }));
    performance.mark('Mappa: scheda grafica pronta');
    r.toneMapping = NeutralToneMapping;
    r.shadowMap.enabled = true;
    r.shadowMap.type = PCFSoftShadowMap;
    r.setClearAlpha(0);

    const { sole } = this;
    sole.position.set(-1.9, 1.5, 2.5);
    sole.castShadow = true;
    sole.shadow.mapSize.set(2048, 2048);
    sole.shadow.radius = 5;
    sole.shadow.bias = -0.0004;
    sole.shadow.normalBias = 0.006;
    Object.assign(sole.shadow.camera, { left: -1.5, right: 1.5, top: 1.5, bottom: -1.5, near: 0.5, far: 7 });
    const terra = new Mesh(new PlaneGeometry(6, 6), this.ombra);
    terra.position.z = -0.04;
    terra.receiveShadow = true;
    this.scena.add(sole, this.bagliore, terra, this.gruppo);
    this.stanze = { scuro: this.studio('#0c0d0f'), chiaro: this.studio('#a9abb0') };
    performance.mark('Mappa: riflessi pronti');
    this.m = this.materiali();

    const { signal } = this.ascolta;
    this.tela.addEventListener('pointermove', e => {
      const n = this.sotto(e);
      this.evidenzia(n);
      this.tela.style.cursor = n?.id != null ? 'pointer' : '';
      tocchi.punta?.(n, e);
    }, { signal });
    this.tela.addEventListener('pointerleave', () => {
      this.evidenzia(null);
      tocchi.punta?.(null);
    }, { signal });
    this.tela.addEventListener('click', e => {
      const n = this.sotto(e);
      if (n?.id != null) tocchi.scegli?.(n);
    }, { signal });
    this.tela.addEventListener('webglcontextlost', () => tocchi.perso?.(), { once: true, signal });
  }

  get scelto() {
    return this.voluto;
  }
  set scelto(n: Nodo | null) {
    this.voluto = n;
    this.chiedi();
  }

  /** Il nome della scheda che sta disegnando, se il sistema lo dice. */
  get scheda(): string | null {
    const gl = this.disegnatore.getContext();
    const chi = gl.getExtension('WEBGL_debug_renderer_info');
    return chi && String(gl.getParameter(chi.UNMASKED_RENDERER_WEBGL));
  }

  attacca(dove: HTMLElement) {
    dove.prepend(this.tela);
    this.osserva.observe(dove);
    this.tema();
    this.misura();
  }

  chiudi() {
    this.ascolta.abort();
    this.osserva.disconnect();
    cancelAnimationFrame(this.giro);
    clearTimeout(this.pausa);
    this.svuota(this.blocchi);
    this.svuota(this.uscenti);
    for (const m of new Set(Object.values(this.m).flat())) {
      m.map?.dispose();
      m.normalMap?.dispose();
      m.dispose();
    }
    Object.values(this.stanze).forEach(t => t.dispose());
    this.disegnatore.dispose();
    // La memoria della scheda grafica torna libera subito, non quando il browser se ne accorge.
    this.disegnatore.forceContextLoss();
    this.sbianca();
    this.tela.remove();
  }

  /** Luci da studio fotografico: servono solo a dare riflessi al metallo. */
  private studio(stanza: string) {
    const s = new Scene();
    s.add(new Mesh(new BoxGeometry(12, 12, 12), new MeshBasicMaterial({ color: stanza, side: BackSide })));
    const luce = (dove: [number, number, number], grande: [number, number, number], colore: string, forza: number) => {
      const p = new Mesh(new BoxGeometry(...grande), new MeshBasicMaterial({ color: new Color(colore).multiplyScalar(forza) }));
      p.position.set(...dove);
      s.add(p);
    };
    luce([-2.5, 3.4, 4.6], [3.6, 1.1, 0.1], '#fffaf3', 10);
    luce([-5.2, 0.5, 1.6], [0.1, 4.5, 1.6], '#fff4e8', 7);
    luce([4.8, -2.4, 2.4], [0.1, 2.6, 1], '#dfe8ff', 2.4);
    luce([-0.6, -5.4, 1.9], [7, 0.1, 1.5], '#fff8ef', 3.6);
    const p = new PMREMGenerator(this.disegnatore);
    const { texture } = p.fromScene(s, 0.035);
    p.dispose();
    return texture;
  }

  private materiali() {
    const foto = (indirizzo: string, colore: boolean) => {
      const t = new Texture();
      const i = new Image();
      i.onload = () => {
        t.image = i;
        t.needsUpdate = true;
        this.chiedi();
      };
      i.src = indirizzo;
      t.wrapS = t.wrapT = RepeatWrapping;
      t.repeat.set(0.9, 0.9);
      t.anisotropy = 8;
      if (colore) t.colorSpace = SRGBColorSpace;
      return t;
    };
    const map = foto(coloreUrl, true);
    const normalMap = foto(rilievoUrl, false);
    // I blocchi non hanno il fondo: l'ombra va calcolata su entrambe le facce.
    const comuni = { shadowSide: DoubleSide } as const;
    const pietra = () => new MeshStandardMaterial({ ...comuni, map, normalMap, normalScale: new Vector2(1.15, 1.15), roughness: 0.74, metalness: 0.08 });
    const accesa = () => Object.assign(pietra(), { emissiveMap: map });
    const metallo = (roughness = 0.27) => new MeshStandardMaterial({ ...comuni, roughness, metalness: 1 });
    return {
      toni: Array.from({ length: 5 }, pietra),
      chiaro: pietra(),
      acceso: accesa(),
      accesoSu: accesa(),
      base: metallo(0.5),
      bordo: metallo(),
      bordoSu: metallo(),
      bordoAcceso: new MeshStandardMaterial({ ...comuni, roughness: 0.4, metalness: 0.3 }),
      ignoto: new MeshStandardMaterial({ ...comuni, map: righe(), roughness: 0.6, metalness: 0.4 }),
      ignotoSu: new MeshStandardMaterial({ ...comuni, map: righe(), roughness: 0.6, metalness: 0.4 }),
    };
  }

  /** Rilegge i colori dalla pagina: da chiamare quando cambiano tema o livello acceso. */
  tema() {
    const pagina = document.documentElement;
    const scuro = pagina.dataset.tema === 'scuro';
    const luce = new Color(getComputedStyle(pagina).getPropertyValue(this.luce === 'y' ? '--liv-y' : '--luce').trim());
    const { m } = this;
    this.scena.environment = this.stanze[scuro ? 'scuro' : 'chiaro'];
    this.scena.environmentIntensity = scuro ? 0.95 : 0.9;
    this.disegnatore.toneMappingExposure = scuro ? 1.22 : 0.95;
    this.ombra.opacity = scuro ? 0.6 : 0.2;
    this.sole.intensity = scuro ? 2.7 : 2.3;
    m.toni.forEach((t, i) => t.color.set(scuro ? '#93979e' : '#8d9097').multiplyScalar(1 - i * (scuro ? 0.1 : 0.05)));
    m.chiaro.color.set(scuro ? '#d2d4d9' : '#d9dbdf');
    for (const a of [m.acceso, m.accesoSu]) {
      a.color.copy(luce).multiplyScalar(scuro ? 0.24 : 0.8);
      a.emissive.copy(luce);
    }
    m.acceso.emissiveIntensity = scuro ? 1.2 : 0.8;
    m.accesoSu.emissiveIntensity = scuro ? 2.3 : 1.3;
    m.bordoAcceso.color.copy(luce).multiplyScalar(0.5);
    m.bordoAcceso.emissive.copy(luce);
    m.bordoAcceso.emissiveIntensity = scuro ? 0.34 : 0.3;
    m.bordo.color.set(scuro ? '#c4bbb0' : '#d6d2cc');
    m.bordoSu.color.set('#f3ece2');
    m.base.color.set(scuro ? '#55565a' : '#b9babd');
    m.ignoto.color.set(scuro ? '#8f9299' : '#a9abb0');
    m.ignotoSu.color.set(scuro ? '#d8dade' : '#d9dbdf');
    this.bagliore.color.copy(luce);
    this.forzaLuce = scuro ? 0.5 : 0.16;
    this.accendi();
    this.chiedi();
  }

  private misura() {
    const dove = this.tela.parentElement;
    if (!dove?.clientWidth || !dove.clientHeight) return;
    this.largo = dove.clientWidth;
    this.alto = dove.clientHeight;
    this.disegnatore.setPixelRatio(Math.min(devicePixelRatio || 1, 2));
    this.disegnatore.setSize(this.largo, this.alto, false);
    // Inquadratura esatta: si misura l'oggetto proiettato, lo si centra e ci si avvicina finché riempie lo spazio.
    const c = this.camera;
    const inclinata = (57 * Math.PI) / 180;
    const mezzo = Math.tan((c.fov * Math.PI) / 360);
    c.aspect = this.largo / this.alto;
    c.updateProjectionMatrix();
    let [distanza, centro] = [7, 0];
    for (let giro = 0; giro < 6; giro++) {
      c.position.set(0, centro - Math.cos(inclinata) * distanza, Math.sin(inclinata) * distanza);
      c.lookAt(0, centro, 0);
      c.updateMatrixWorld();
      let [lato, basso, cima] = [0, 9, -9];
      for (let i = 0; i < 72; i++)
        for (const z of [-0.03, 0.05]) {
          const v = new Vector3(Math.sin((i / 72) * GIRO), Math.cos((i / 72) * GIRO), z).project(c);
          lato = Math.max(lato, Math.abs(v.x));
          basso = Math.min(basso, v.y);
          cima = Math.max(cima, v.y);
        }
      centro += (((basso + cima) / 2) * mezzo * distanza) / Math.sin(inclinata);
      distanza *= Math.max(lato, (cima - basso) / 2) / 0.965;
    }
    const [x, y] = this.punto(0, 0, 0.02);
    const [lato] = this.punto(1, GIRO / 4, 0);
    this.tocchi.foro?.(x, y, raggio(1, 1) * (lato - this.punto(0, 0, 0)[0]));
    this.fotogramma(performance.now());
    if (!this.inMovimento) this.scrivi();
  }

  private raggio(livello: number) {
    return raggio(livello, this.strati);
  }

  /** Dove cade sullo schermo un punto del disco. */
  private punto(r: number, giro: number, z: number): [number, number] {
    const v = new Vector3(r * Math.sin(giro), r * Math.cos(giro), z).project(this.camera);
    return [((v.x + 1) / 2) * this.largo, ((1 - v.y) / 2) * this.alto];
  }

  togli(prima: Nodo, interoPrima: number, via: string, dopo: Nodo, intero: number) {
    if (calmo()) return this.vai(dopo, intero);
    const stacca = () => void (this.passa(dopo, intero, via) || this.ricomincia(dopo, intero));
    if (this.radice?.chiave === prima.chiave) return stacca();
    // La voce tolta era aperta: prima si torna alla cartella che la conteneva, e si vede qual era.
    this.vai(prima, interoPrima);
    if (this.moto) this.coda = stacca;
    else stacca();
  }

  vai(radice: Nodo, intero = radice.peso) {
    this.coda = null;
    clearTimeout(this.pausa);
    if (calmo() || this.lettura || !this.passa(radice, intero, null)) this.ricomincia(radice, intero);
  }

  /** Dalla veduta di adesso a un'altra che la contiene, o che ne è una parte: i blocchi cambiano forma. Falso se non c'entrano niente. */
  private passa(radice: Nodo, intero: number, via: string | null): boolean {
    const { strati, pezzi } = disponi(radice, intero);
    const pieni = this.blocchi.filter(pieno);
    const p = this.radice && pieni.length && passaggio(pieni.map(b => ({ chiave: b.userData.chiave, nodo: b.userData.nodo, livello: b.userData.livello, forma: b.userData.forma })), { radice: this.radice, strati: this.strati }, { radice, strati, pezzi }, via);
    if (!p) return false;
    const luce: Moto['luce'] = [this.bagliore.position.clone(), this.bagliore.intensity, new Vector3(), 0];
    this.sbianca();
    this.svuota(this.uscenti);
    const vecchi = new Map(this.blocchi.map(b => [b.userData.chiave, b]));
    this.blocchi = [];
    /** La pietra parte con la trama che ha: la prende nuova a metà strada, quando tutto corre e il cambio non si vede. */
    const avvia = (b: Blocco, da: Forma, a: Forma, trama: Forma) => {
      b.geometry.dispose();
      b.geometry = vivo(Math.max(passiPer(da[1] - da[0]), passiPer(a[1] - a[0])));
      b.frustumCulled = false;
      piega(b.geometry, trama, true);
      b.scale.z = 1;
      Object.assign(b.userData, { forma: da, tragitto: [da, a] });
    };

    const piastra = vecchi.get(PIASTRA);
    if (piastra) {
      avvia(piastra, piastra.userData.forma, sottoTutto(strati), piastra.userData.forma);
      this.blocchi.push(piastra);
    }
    p.entrano.forEach(({ chiave, da, a, resta }, i) => {
      const pezzo = pezzi[i]!;
      const vecchio = resta ? vecchi.get(chiave) : undefined;
      const b = vecchio ?? this.blocco(vivo(1), this.m.bordo, this.m.bordo, { alzato: 0, chiave, forma: da });
      Object.assign(b.userData, pezzo, vecchio && { tono: vecchio.userData.tono, poi: pezzo.tono });
      avvia(b, da, a, vecchio ? da : a);
      this.blocchi.push(b);
    });
    let giro = 0;
    for (const { chiave, a, stacca } of p.escono) {
      const b = vecchi.get(chiave)!;
      if (pieno(b)) this.vesti(b);
      avvia(b, b.userData.forma, a, b.userData.forma);
      if (stacca) {
        // Si dissolve, quindi gli servono materiali suoi. Va verso fuori con tutto quello che contiene, nella direzione della voce.
        b.material = (b.material as Material[]).map(m => Object.assign(m.clone(), { transparent: true }));
        b.userData.stacca = true;
        if (chiave === via) giro = ((a[0] + a[1]) / 2) * GIRO;
      }
      this.uscenti.push(b);
    }
    // Nella stessa cartella il puntatore è ancora sullo stesso blocco.
    this.sopra = (radice.chiave === this.radice!.chiave && pezzi.find(x => x.nodo.chiave === this.sopra?.chiave)?.nodo) || null;
    this.strati = strati;
    this.radice = radice;
    this.accendi();
    luce[2].copy(this.bagliore.position);
    luce[3] = this.bagliore.intensity;
    this.partenza = null;
    this.moto = { inizio: null, giro, luce, durata: via === null ? 520 : 620, attesa: via === null ? 0 : 0.3 };
    this.tocchi.segna?.(null);
    this.tocchi.stacca?.(via !== null);
    this.chiedi();
    return true;
  }

  /** Un fotogramma del passaggio. */
  private passo(moto: Moto, ora: number) {
    moto.inizio ??= ora;
    const t = lim((ora - moto.inizio) / moto.durata);
    const k = APRE(lim((t - moto.attesa) / (1 - moto.attesa)));
    for (const b of [...this.blocchi, ...this.uscenti]) {
      const u = b.userData;
      if (u.stacca) {
        this.stacca(b, t, moto.giro);
        continue;
      }
      const [da, a] = u.tragitto!;
      if (k > 0.5 && u.poi !== undefined) {
        u.tono = u.poi;
        u.poi = undefined;
        piega(b.geometry, a, true);
      }
      u.forma = da.map((x, i) => tra(x, a[i]!, k)) as Forma;
      b.visible = piega(b.geometry, u.forma, false);
      u.alzato *= 0.7;
      b.position.z = pieno(b) ? u.alzato : -0.03;
      if (pieno(b)) this.vesti(b);
    }
    const [da, forzaDa, a, forzaA] = moto.luce;
    this.bagliore.position.lerpVectors(da, a, k);
    this.bagliore.intensity = tra(forzaDa, forzaA, k);
    if (t < 1) return;
    this.fermo();
    // I blocchi che si sono mossi vanno rimisurati, se no il puntatore li cerca dov'erano.
    for (const b of this.blocchi) b.geometry.boundingSphere = b.geometry.boundingBox = null;
    const { coda } = this;
    this.coda = null;
    if (coda) this.pausa = window.setTimeout(coda, 140);
    else this.scrivi();
  }

  private fermo() {
    this.moto = null;
    this.svuota(this.uscenti);
    this.tocchi.stacca?.(false);
  }

  /** La voce tolta: prima si alza dal disco, poi scivola fuori e si dissolve. */
  private stacca(b: Blocco, t: number, giro: number) {
    const via = APRE(lim((t - 0.24) / 0.6)) * 0.42;
    b.position.set(Math.sin(giro) * via, Math.cos(giro) * via, 0.1 * ESCE(lim(t / 0.34)));
    const vede = 1 - lim((t - 0.34) / 0.44);
    b.visible = vede > 0;
    b.castShadow = vede > 0.6;
    for (const m of b.material as Material[]) m.opacity = vede;
  }

  /** Dove sta il blocco indicato, per la sua etichetta. Verso l'esterno: al centro può esserci il suo nome. */
  private segna() {
    const b = this.sopra && this.blocchi.filter(pieno).find(b => b.visible && tocca(b.userData.nodo, this.sopra));
    if (!b || this.lettura) return this.tocchi.segna?.(null);
    const [inizio, fine, r0, r1, h] = b.userData.forma;
    this.tocchi.segna?.(this.sopra, ...this.punto(tra(r0, r1, 0.82), ((inizio + fine) / 2) * GIRO, h + b.userData.alzato));
  }

  /** Una veduta che non continua quella di prima: i blocchi vecchi scendono, i nuovi salgono. */
  private ricomincia(radice: Nodo, intero: number) {
    this.fermo();
    this.radice = radice;
    this.sopra = null;
    this.lettura = null;
    this.sbianca();
    const { strati, pezzi } = disponi(radice, intero);
    this.strati = strati;
    this.svuota(this.uscenti);
    this.uscenti = this.blocchi;
    this.blocchi = [];
    this.piastra();
    const nomi = chiavi(pezzi);
    pezzi.forEach((p, i) => this.metti(p, formaDi(p, strati), nomi[i]!));
    this.accendi();
    if (calmo()) {
      this.svuota(this.uscenti);
      this.partenza = null;
      this.scrivi();
    } else this.partenza = performance.now();
    this.chiedi();
  }

  leggi(letti: Nodo, usati: number, intero: number) {
    if (!this.lettura) {
      this.coda = null;
      clearTimeout(this.pausa);
      this.fermo();
      this.strati = 2.3;
      this.sopra = null;
      this.sbianca();
      this.partenza = null;
      this.svuota(this.uscenti);
    }
    this.radice = letti;
    this.lettura = { mete: letti.figli.map(f => [f, f.peso / intero]), ora: this.lettura?.ora ?? new Map(), usati: usati / intero };
    this.accendi();
    this.chiedi();
  }

  /** Un passo dell'analisi: i gruppi vanno verso il peso letto davvero e la lastra si accorcia. Vero se manca ancora strada. */
  private taglia({ mete, ora, usati }: Lettura): boolean {
    this.svuota(this.blocchi);
    this.piastra();
    let [da, muove] = [0, false];
    mete.forEach(([nodo, meta], i) => {
      const prima = ora.get(nodo.nome) ?? 0;
      const quota = calmo() || Math.abs(meta - prima) < 0.0005 ? meta : prima + (meta - prima) * 0.2;
      ora.set(nodo.nome, quota);
      muove ||= quota !== meta;
      const p = { nodo, da, quota, livello: 1, tono: i % 2 };
      const [inizio, fine, r0, , h] = formaDi(p, this.strati);
      this.metti(p, [inizio, fine, r0, this.raggio(3), h], nodo.chiave);
      da += quota;
    });
    // Quello che manca è ancora intero, e più basso: la pietra si alza dove Orbita ha letto.
    if (usati > da) this.aggiungi([da, usati, this.raggio(1), this.raggio(3), altezza(2)], this.m.toni[3]!, this.m.base, 'da leggere');
    return muove;
  }

  /** La piastra sotto è il disco intero: dove non c'è pietra, c'è spazio libero. */
  private piastra() {
    const p = this.aggiungi(sottoTutto(this.strati), this.m.base, this.m.base, PIASTRA);
    if (p) p.position.z = -0.03;
  }

  private metti(p: Pezzo, forma: Forma, chiave: string) {
    const b = this.aggiungi(forma, this.m.bordo, this.m.bordo, chiave);
    if (!b) return;
    Object.assign(b.userData, p);
    if (pieno(b)) this.vesti(b);
  }

  /** Vero mentre i blocchi si stanno muovendo. */
  get inMovimento() {
    return this.partenza !== null || this.moto !== null;
  }

  evidenzia(n: Nodo | null) {
    if (n === this.sopra) return;
    this.sopra = n;
    this.chiedi();
  }

  private spicca(nodo: Nodo) {
    return tocca(nodo, this.sopra) || tocca(nodo, this.scelto);
  }

  private aggiungi(forma: Forma, faccia: Material, bordo: Material, chiave: string) {
    const [inizio, fine, r0, r1, h] = forma;
    const g = settore(inizio * GIRO, fine * GIRO, r0, r1, h);
    if (!g) return null;
    const b = this.blocco(g, faccia, bordo, { alzato: 0, chiave, forma });
    this.blocchi.push(b);
    return b;
  }

  private blocco(g: BufferGeometry, faccia: Material, bordo: Material, dati: Dati) {
    const b = new Mesh(g, [faccia, bordo]) as unknown as Blocco;
    b.userData = dati;
    b.castShadow = b.receiveShadow = true;
    this.gruppo.add(b);
    return b;
  }

  private svuota(quali: Blocco[]) {
    for (const b of quali) {
      this.gruppo.remove(b);
      b.geometry.dispose();
      if (b.userData.stacca) for (const m of b.material as Material[]) m.dispose();
    }
    quali.length = 0;
  }

  private vesti(b: Pieno) {
    const { nodo, tono } = b.userData;
    const { m } = this;
    const su = this.spicca(nodo);
    b.material = nodo.ignoto ? [su ? m.ignotoSu : m.ignoto, su ? m.bordoSu : m.bordo]
      : nodo.accende === this.luce ? [su ? m.accesoSu : m.acceso, m.bordoAcceso]
      : [su ? m.chiaro : m.toni[tono]!, su ? m.bordoSu : m.bordo];
  }

  /** La luce sta sopra il gruppo acceso più grande; sui blocchi grandi è più debole, così i nomi restano leggibili. */
  private accendi() {
    const accesi = this.blocchi.filter(pieno).filter(b => b.userData.nodo.accende === this.luce);
    const b = accesi.sort((x, y) => y.userData.quota - x.userData.quota)[0];
    this.bagliore.intensity = b ? this.forzaLuce * Math.min(1, 0.045 / b.userData.quota) : 0;
    if (!b) return;
    const { da, quota, livello } = b.userData;
    const a = (da + quota / 2) * GIRO;
    const r = (this.raggio(livello) + this.raggio(livello + 1)) / 2;
    this.bagliore.position.set(r * Math.sin(a), r * Math.cos(a), altezza(livello) + 0.14);
  }

  private chiedi() {
    if (this.giro || !this.tela.isConnected) return;
    this.giro = requestAnimationFrame(t => {
      this.giro = 0;
      this.fotogramma(t);
    });
  }

  private fotogramma(t: number) {
    if (!this.largo || !this.radice || !this.tela.isConnected) return;
    if (this.moto) {
      this.passo(this.moto, t);
      this.disegnatore.render(this.scena, this.camera);
      if (this.moto) this.chiedi();
      return;
    }
    // Il tempo del fotogramma può essere precedente a quello di partenza: mai andare sotto zero.
    const passati = this.partenza === null ? Infinity : Math.max(0, t - this.partenza);
    let ancora = this.lettura ? this.taglia(this.lettura) : false;
    if (passati >= 170) this.svuota(this.uscenti);
    for (const b of this.uscenti) {
      const k = morbido(passati / 170);
      b.scale.z = Math.max(0.001, 1 - k);
      b.position.z = -0.05 * k;
      ancora = true;
    }
    for (const b of this.blocchi) {
      if (!pieno(b)) continue;
      const u = b.userData;
      this.vesti(b);
      const entra = passati === Infinity ? 1 : morbido((passati - 120 - u.da * 150 - u.livello * 45) / 300);
      if (entra < 1) ancora = true;
      b.visible = entra > 0;
      b.scale.z = Math.max(0.001, entra);
      const arrivo = this.spicca(u.nodo) ? 0.035 : 0;
      u.alzato = calmo() || Math.abs(arrivo - u.alzato) < 0.001 ? arrivo : u.alzato + (arrivo - u.alzato) * 0.32;
      if (u.alzato !== arrivo) ancora = true;
      b.position.z = u.alzato;
    }
    if (!ancora && this.partenza !== null) {
      this.partenza = null;
      this.scrivi();
    }
    this.disegnatore.render(this.scena, this.camera);
    this.segna();
    if (!this.disegnata) performance.mark('Mappa: prima immagine');
    this.disegnata = true;
    if (ancora) this.chiedi();
  }

  private sotto(e: MouseEvent): Nodo | null {
    if (!this.largo || this.lettura || this.moto) return null;
    const q = this.tela.getBoundingClientRect();
    this.raggi.setFromCamera(new Vector2(((e.clientX - q.left) / this.largo) * 2 - 1, 1 - ((e.clientY - q.top) / this.alto) * 2), this.camera);
    const [colpito] = this.raggi.intersectObjects(this.blocchi.filter(pieno), false);
    return (colpito?.object as Pieno | undefined)?.userData.nodo ?? null;
  }

  private sbianca() {
    this.scritte.forEach(s => s.remove());
    this.scritte.length = 0;
  }

  /** Scrive i nomi sui blocchi del primo anello, solo dove ci stanno interi. L'elenco accanto li ha tutti. */
  private scrivi() {
    this.sbianca();
    const dove = this.tela.parentElement;
    if (!this.tocchi.nomi || !dove || !this.largo || this.lettura) return;
    const penna = (this.penna ??= document.createElement('canvas').getContext('2d')!);
    penna.font = `500 13px ${getComputedStyle(document.body).fontFamily}`;
    const lungo = (righe: string[]) => Math.max(...righe.map(r => penna.measureText(r).width));
    for (const b of this.blocchi) {
      if (!pieno(b) || b.userData.livello !== 1 || b.userData.quota < 0.012) continue;
      const { nodo, da, quota } = b.userData;
      if (nodo.nome.length > 40) continue;
      const parole = nodo.nome.split(' ');
      // Prima su una riga sola, poi su due, spezzando dove vengono più corte.
      const modi = [[nodo.nome], ...parole.slice(1).map((_, i) => [parole.slice(0, i + 1).join(' '), parole.slice(i + 1).join(' ')]).sort((x, y) => lungo(x) - lungo(y))];
      for (const righe of modi) {
        const [mezzo, meta] = [lungo(righe) / 2 + 4, righe.length * 8 - 1];
        const posto = POSTI.map(([k, t]) => this.punto(tra(this.raggio(1), this.raggio(2), t), (da + quota * k) * GIRO, altezza(1)))
          .find(([x, y]) => CONTORNO.every(([i, j]) => this.dentro(x + i * mezzo, y + j * meta, b.userData)));
        if (!posto) continue;
        const s = document.createElement('span');
        s.className = 'incisa';
        s.setAttribute('aria-hidden', 'true');
        s.textContent = righe.join('\n');
        s.style.left = `${posto[0]}px`;
        s.style.top = `${posto[1]}px`;
        dove.append(s);
        this.scritte.push(s);
        break;
      }
    }
  }

  /** Il punto dello schermo cade sulla faccia di questo blocco? */
  private dentro(x: number, y: number, { da, quota, livello }: Pezzo) {
    const o = this.camera.position;
    const v = new Vector3((x / this.largo) * 2 - 1, 1 - (y / this.alto) * 2, 0.5).unproject(this.camera).sub(o);
    const k = (altezza(livello) - o.z) / v.z;
    const [px, py] = [o.x + v.x * k, o.y + v.y * k];
    const r = Math.hypot(px, py);
    const giro = (Math.atan2(px, py) / GIRO + 1) % 1;
    return r > this.raggio(livello) + 0.01 && r < this.raggio(livello + 1) - 0.01 && giro > da && giro < da + quota;
  }
}

/** La piastra: gira quasi tutto intorno, e sporge appena dal primo anello. */
const sottoTutto = (strati: number): Forma => [0, 1 - 0.00002, raggio(1, strati) - 0.012, raggio(2, strati) + 0.004, 0.022];

/** Righe inclinate, le stesse di «Non spiegato» nell'elenco e nel conto. */
function righe() {
  const c = document.createElement('canvas');
  c.width = c.height = 64;
  const x = c.getContext('2d')!;
  x.fillStyle = '#1c1d1f';
  x.fillRect(0, 0, 64, 64);
  x.strokeStyle = '#fff';
  x.lineWidth = 15;
  for (const da of [-64, 0, 64]) {
    x.beginPath();
    x.moveTo(da - 8, 72);
    x.lineTo(da + 72, -8);
    x.stroke();
  }
  const t = new CanvasTexture(c);
  t.wrapS = t.wrapT = RepeatWrapping;
  t.repeat.set(24, 24);
  t.anisotropy = 8;
  t.colorSpace = SRGBColorSpace;
  return t;
}
