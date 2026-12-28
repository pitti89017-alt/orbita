import {
  BackSide, BoxGeometry, Color, DirectionalLight, DoubleSide, Group, type Material, Mesh, MeshBasicMaterial, MeshStandardMaterial,
  NeutralToneMapping, PCFSoftShadowMap, PerspectiveCamera, PlaneGeometry, PMREMGenerator, PointLight, Raycaster, RepeatWrapping,
  Scene, ShadowMaterial, SRGBColorSpace, Texture, Vector2, Vector3, WebGLRenderer,
} from 'three';
import type { Nodo } from './nodo';
import coloreUrl from './pietra.jpg';
import rilievoUrl from './rilievo.jpg';
import { GIRO, settore } from './settore';

type Blocco = Mesh & { userData: { nodo?: Nodo; da: number; quota: number; livello: number; alzato: number } };
type Tocchi = { punta?: (n: Nodo | null, e?: PointerEvent) => void; scegli?: (n: Nodo) => void; perso?: () => void };

const STRATI_MASSIMI = 5;
const lim = (x: number) => Math.min(1, Math.max(0, x));
const morbido = (x: number) => 1 - (1 - lim(x)) ** 3;
const calmo = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/**
 * Il disco come oggetto: ogni cartella è un blocco di ardesia con i bordi in metallo e i pezzi che si possono togliere
 * sono accesi. Si disegna solo quando qualcosa cambia: da fermo non consuma niente.
 */
export class Disco3D {
  luce: 'g' | 'y' = 'g';
  scelto: Nodo | null = null;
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
  private blocchi: Blocco[] = [];
  private uscenti: Blocco[] = [];
  private radice: Nodo | null = null;
  private sopra: Nodo | null = null;
  private strati = 3;
  private largo = 0;
  private alto = 0;
  private giro = 0;
  private partenza: number | null = null;
  private forzaLuce = 0;
  private disegnata = false;

  /** Errore se la scheda grafica non è adatta: chi chiama passa al disegno piatto. */
  constructor({ punta, scegli, perso }: Tocchi = {}) {
    const r = (this.disegnatore = new WebGLRenderer({ canvas: this.tela, antialias: true, alpha: true, powerPreference: 'low-power' }));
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

    this.tela.addEventListener('pointermove', e => {
      const n = this.sotto(e);
      this.evidenzia(n);
      this.tela.style.cursor = n ? 'pointer' : '';
      punta?.(n, e);
    });
    this.tela.addEventListener('pointerleave', () => {
      this.evidenzia(null);
      punta?.(null);
    });
    this.tela.addEventListener('click', e => {
      const n = this.sotto(e);
      if (n) scegli?.(n);
    });
    if (perso) this.tela.addEventListener('webglcontextlost', perso, { once: true });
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
    this.osserva.disconnect();
    cancelAnimationFrame(this.giro);
    this.svuota(this.blocchi);
    this.svuota(this.uscenti);
    this.disegnatore.dispose();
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
    this.fotogramma(performance.now());
  }

  /** Raggio interno di ogni livello: gli anelli sono sempre più sottili verso fuori. */
  private raggio(livello: number) {
    const [calo, foro] = [0.75, 0.3];
    return foro + ((1 - foro) * (1 - calo ** (livello - 1))) / (1 - calo ** this.strati);
  }

  private altezza(livello: number) {
    return [0.13, 0.13, 0.092, 0.064, 0.046, 0.034][livello] ?? 0.03;
  }

  /** Mostra il contenuto di `radice`. `intero` è il peso che corrisponde al giro completo. */
  vai(radice: Nodo, intero = radice.peso) {
    this.radice = radice;
    this.sopra = null;
    const fondo = (n: Nodo): number => Math.max(n.profondo, ...n.figli.map(fondo));
    this.strati = Math.max(2.3, Math.min(STRATI_MASSIMI, fondo(radice) - radice.profondo));
    this.svuota(this.uscenti);
    this.uscenti = this.blocchi;
    this.blocchi = [];

    // La piastra sotto è il disco intero: dove non c'è pietra, c'è spazio libero.
    const piastra = this.aggiungi(settore(0, GIRO - 0.0001, this.raggio(1) - 0.012, this.raggio(2) + 0.004, 0.022), this.m.base, this.m.base);
    if (piastra) piastra.position.z = -0.03;
    const metti = (nodo: Nodo, da: number, quota: number, livello: number) => {
      const g = settore(da * GIRO, (da + quota) * GIRO, this.raggio(livello), this.raggio(livello + 1), this.altezza(livello));
      const b = this.aggiungi(g, this.m.bordo, this.m.bordo);
      if (!b) return;
      b.userData = { nodo, da, quota, livello, alzato: 0 };
      this.vesti(b);
    };
    const giu = (n: Nodo, inizio: number) => {
      const livello = n.profondo - radice.profondo + 1;
      if (livello > STRATI_MASSIMI) return;
      const largo = (quota: number) => quota * GIRO * this.raggio(livello + 1);
      let [da, resto] = [inizio, 0];
      for (const f of n.figli.toSorted((a, b) => b.peso - a.peso)) {
        const quota = f.peso / intero;
        // I pezzi troppo piccoli per vederli diventano un blocco solo, che appartiene alla cartella.
        if (largo(quota) < 0.022) {
          resto += quota;
          continue;
        }
        metti(f, da, quota, livello);
        giu(f, da);
        da += quota;
      }
      if (largo(resto) > 0.01) metti(n, da, resto, livello);
    };
    giu(radice, 0);
    this.accendi();
    if (calmo()) {
      this.svuota(this.uscenti);
      this.partenza = null;
    } else this.partenza = performance.now();
    this.chiedi();
  }

  /** Vero mentre i blocchi si stanno muovendo. */
  get inMovimento() {
    return this.partenza !== null;
  }

  evidenzia(n: Nodo | null) {
    if (n === this.sopra) return;
    this.sopra = n;
    this.chiedi();
  }

  private aggiungi(g: ReturnType<typeof settore>, faccia: Material, bordo: Material) {
    if (!g) return null;
    const b = new Mesh(g, [faccia, bordo]) as unknown as Blocco;
    b.castShadow = b.receiveShadow = true;
    this.gruppo.add(b);
    this.blocchi.push(b);
    return b;
  }

  private svuota(quali: Blocco[]) {
    for (const b of quali) {
      this.gruppo.remove(b);
      b.geometry.dispose();
    }
    quali.length = 0;
  }

  private vesti(b: Blocco) {
    const { nodo } = b.userData;
    if (!nodo) return;
    const { m } = this;
    const su = nodo === this.sopra || nodo === this.scelto;
    const tono = Math.min(4, nodo.profondo - 1 + ((nodo.su?.figli.indexOf(nodo) ?? 0) % 2));
    b.material = nodo.accende === this.luce
      ? [su ? m.accesoSu : m.acceso, m.bordoAcceso]
      : [su ? m.chiaro : m.toni[Math.max(0, tono)]!, su ? m.bordoSu : m.bordo];
  }

  /** La luce sta sopra il gruppo acceso più grande; sui blocchi grandi è più debole, così i nomi restano leggibili. */
  private accendi() {
    const accesi = this.blocchi.filter(b => b.userData.nodo?.accende === this.luce);
    const b = accesi.sort((x, y) => y.userData.quota - x.userData.quota)[0];
    this.bagliore.intensity = b ? this.forzaLuce * Math.min(1, 0.045 / b.userData.quota) : 0;
    if (!b) return;
    const { da, quota, livello } = b.userData;
    const a = (da + quota / 2) * GIRO;
    const r = (this.raggio(livello) + this.raggio(livello + 1)) / 2;
    this.bagliore.position.set(r * Math.sin(a), r * Math.cos(a), this.altezza(livello) + 0.14);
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
    // Il tempo del fotogramma può essere precedente a quello di partenza: mai andare sotto zero.
    const passati = this.partenza === null ? Infinity : Math.max(0, t - this.partenza);
    let ancora = false;
    if (passati >= 170) this.svuota(this.uscenti);
    for (const b of this.uscenti) {
      const k = morbido(passati / 170);
      b.scale.z = Math.max(0.001, 1 - k);
      b.position.z = -0.05 * k;
      ancora = true;
    }
    for (const b of this.blocchi) {
      const u = b.userData;
      if (!u.nodo) continue;
      this.vesti(b);
      const entra = passati === Infinity ? 1 : morbido((passati - 120 - u.da * 150 - u.livello * 45) / 300);
      if (entra < 1) ancora = true;
      b.visible = entra > 0;
      b.scale.z = Math.max(0.001, entra);
      const arrivo = u.nodo === this.sopra || u.nodo === this.scelto ? 0.035 : 0;
      u.alzato = calmo() || Math.abs(arrivo - u.alzato) < 0.001 ? arrivo : u.alzato + (arrivo - u.alzato) * 0.32;
      if (u.alzato !== arrivo) ancora = true;
      b.position.z = u.alzato;
    }
    if (!ancora) this.partenza = null;
    this.disegnatore.render(this.scena, this.camera);
    if (!this.disegnata) performance.mark('Mappa: prima immagine');
    this.disegnata = true;
    if (ancora) this.chiedi();
  }

  private sotto(e: MouseEvent): Nodo | null {
    if (!this.largo) return null;
    const q = this.tela.getBoundingClientRect();
    this.raggi.setFromCamera(new Vector2(((e.clientX - q.left) / this.largo) * 2 - 1, 1 - ((e.clientY - q.top) / this.alto) * 2), this.camera);
    const [colpito] = this.raggi.intersectObjects(this.blocchi.filter(b => b.userData.nodo), false);
    return (colpito?.object as Blocco | undefined)?.userData.nodo ?? null;
  }
}
