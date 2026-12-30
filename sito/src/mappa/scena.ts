import {
  BackSide, BoxGeometry, Color, DirectionalLight, DoubleSide, Group, type Material, Mesh, MeshBasicMaterial, MeshStandardMaterial, NeutralToneMapping,
  PCFShadowMap, PerspectiveCamera, PlaneGeometry, PMREMGenerator, PointLight, RepeatWrapping, Scene, ShadowMaterial, SRGBColorSpace, type Texture,
  TextureLoader, Vector2, Vector3, WebGLRenderer,
} from 'three';
import { disponi, raggio } from '../dallapp/mappa/anelli';
import { calmo } from '../dallapp/mappa/disegno';
import type { Nodo } from '../dallapp/mappa/nodo';
import { GIRO, settore } from '../dallapp/mappa/settore';
import { peso } from '../dallapp/misure';
import { CAPIENZA, ESEMPIO, USATI } from './esempio';
import { pietra as coloreUrl, rilievo as rilievoUrl } from './immagini';
import { acceso, dolce, lim, mescola, nelCestino, posa, POSE, strada, uscita } from './percorso';

/** I pezzi verdi che si muovono insieme: una cartella e tutto quello che contiene. */
type Mucchio = { nodo: Nodo; gruppo: Group; angolo: number; centro: Vector3 };
type Scritta = { el: HTMLElement; dove: () => Vector3; da: number; a: number };

const ALTO = [0.13, 0.13, 0.092, 0.064, 0.046, 0.034];
const altezza = (livello: number) => ALTO[livello] ?? 0.03;
const VERDE = '#35c98f';

/**
 * Il disco dell'app come protagonista della pagina: stessa pietra, stesso metallo, stesse luci. Qui però lo muove lo scorrimento:
 * i pezzi verdi escono, si posano accanto e tornano al loro posto. Da fermo non disegna.
 */
export class Scena {
  readonly tela = document.createElement('canvas');
  /** Si chiama alla prima immagine: da lì in poi la foto di riserva non serve più. */
  pronta: () => void = () => {};

  private readonly disegnatore: WebGLRenderer;
  private readonly scena = new Scene();
  private readonly camera = new PerspectiveCamera(22, 1, 0.1, 40);
  private readonly disco = new Group();
  private readonly sole = new DirectionalLight('#fffbf6', 2.7);
  private readonly bagliore = new PointLight(VERDE, 0, 1.3, 1.6);
  private readonly m;
  private readonly mucchi: Mucchio[] = [];
  private readonly fermi: { mesh: Mesh; da: number; livello: number }[] = [];
  private readonly scritte: Scritta[] = [];
  private readonly ascolta = new AbortController();
  private readonly osserva = new ResizeObserver(() => this.misura());
  private readonly vista = new IntersectionObserver(([v]) => { this.inVista = !!v?.isIntersecting; this.chiedi(); });
  private inVista = true;
  private largo = 0;
  private alto = 0;
  private meta = 0;
  private ora = 0;
  private readonly mira = new Vector2();
  private readonly occhio = new Vector2();
  private giro = 0;
  private prima = 0;
  private entrata: number | null = null;
  private lenti = 0;
  private nitida = 2;
  private caricata = false;

  /** Errore se la scheda grafica non c'è o se il 3D lo farebbe il processore: allora la pagina tiene le immagini. */
  constructor(private readonly dove: HTMLElement, conEntrata: () => boolean) {
    const r = (this.disegnatore = new WebGLRenderer({ canvas: this.tela, antialias: true, alpha: true, failIfMajorPerformanceCaveat: true }));
    const stretto = innerWidth < 800;
    this.nitida = Math.min(devicePixelRatio || 1, stretto ? 1.75 : 2);
    r.toneMapping = NeutralToneMapping;
    r.toneMappingExposure = 1.22;
    r.shadowMap.enabled = true;
    r.shadowMap.type = PCFShadowMap;
    r.setClearAlpha(0);

    const { sole } = this;
    sole.position.set(-1.9, 1.5, 2.5);
    sole.castShadow = true;
    sole.shadow.mapSize.setScalar(stretto ? 1024 : 2048);
    sole.shadow.radius = 5;
    sole.shadow.bias = -0.0004;
    sole.shadow.normalBias = 0.006;
    Object.assign(sole.shadow.camera, { left: -2, right: 2, top: 2, bottom: -2, near: 0.3, far: 8 });
    const terra = new Mesh(new PlaneGeometry(9, 9), new ShadowMaterial({ opacity: 0.6 }));
    terra.position.z = -0.04;
    terra.receiveShadow = true;
    this.scena.add(sole, terra, this.disco);
    this.disco.add(this.bagliore);
    this.scena.environment = this.studio();
    this.scena.environmentIntensity = 0.95;

    const carica = new TextureLoader();
    Promise.all([carica.loadAsync(coloreUrl), carica.loadAsync(rilievoUrl)]).then(([colore, rilievo]) => {
      if (this.ascolta.signal.aborted) return;
      this.vesti(colore, rilievo);
      this.caricata = true;
      if (conEntrata() && !calmo()) this.entrata = performance.now();
      this.fotogramma(performance.now());
      this.pronta();
    }, () => {});

    this.m = this.materiali();
    this.costruisci();
    this.dove.prepend(this.tela);
    this.osserva.observe(this.dove);
    this.vista.observe(this.dove);
    this.misura();
    addEventListener('pointermove', e => {
      if (e.pointerType !== 'mouse' || calmo()) return;
      this.mira.set((e.clientX / innerWidth) * 2 - 1, (e.clientY / innerHeight) * 2 - 1);
      this.chiedi();
    }, { signal: this.ascolta.signal, passive: true });
  }

  /** Porta il racconto a questo passo. Con «riduci movimento» si salta al passo intero, senza viaggio. */
  vai(p: number) {
    this.meta = calmo() ? Math.round(p) : p;
    if (calmo()) this.ora = this.meta;
    this.chiedi();
  }

  chiudi() {
    this.ascolta.abort();
    this.osserva.disconnect();
    this.vista.disconnect();
    cancelAnimationFrame(this.giro);
    this.scena.traverse(o => {
      if (!(o instanceof Mesh)) return;
      o.geometry.dispose();
      for (const m of [o.material].flat()) (m as Material).dispose();
    });
    this.scena.environment?.dispose();
    this.m.verde.map?.dispose();
    this.m.verde.normalMap?.dispose();
    this.disegnatore.dispose();
    this.disegnatore.forceContextLoss();
    this.scritte.forEach(s => s.el.remove());
    this.tela.remove();
  }

  /** Le luci da studio dell'app: servono solo a dare riflessi al metallo. */
  private studio() {
    const s = new Scene();
    s.add(new Mesh(new BoxGeometry(12, 12, 12), new MeshBasicMaterial({ color: '#0c0d0f', side: BackSide })));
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
    // I blocchi non hanno il fondo: l'ombra va calcolata su entrambe le facce.
    const comuni = { shadowSide: DoubleSide } as const;
    const pietra = (colore: Color) => new MeshStandardMaterial({ ...comuni, color: colore, normalScale: new Vector2(1.15, 1.15), roughness: 0.74, metalness: 0.08 });
    const luce = new Color(VERDE);
    return {
      toni: Array.from({ length: 5 }, (_, i) => pietra(new Color('#93979e').multiplyScalar(1 - i * 0.1))),
      verde: Object.assign(pietra(new Color('#93979e').multiplyScalar(0.8)), { emissive: luce.clone(), emissiveIntensity: 0 }),
      bordoVerde: new MeshStandardMaterial({ ...comuni, color: '#c4bbb0', roughness: 0.4, metalness: 1, emissive: luce.clone(), emissiveIntensity: 0 }),
      bordo: new MeshStandardMaterial({ ...comuni, color: '#c4bbb0', roughness: 0.27, metalness: 1 }),
      base: new MeshStandardMaterial({ ...comuni, color: '#55565a', roughness: 0.5, metalness: 1 }),
    };
  }

  private vesti(colore: Texture, rilievo: Texture) {
    for (const t of [colore, rilievo]) {
      t.wrapS = t.wrapT = RepeatWrapping;
      t.repeat.set(0.9, 0.9);
      t.anisotropy = 8;
    }
    colore.colorSpace = SRGBColorSpace;
    for (const m of [...this.m.toni, this.m.verde]) Object.assign(m, { map: colore, normalMap: rilievo, needsUpdate: true });
    this.m.verde.emissiveMap = colore;
  }

  private costruisci() {
    const { m, disco } = this;
    const { strati, pezzi } = disponi(ESEMPIO, CAPIENZA);
    const r = (livello: number) => raggio(livello, strati);
    const metti = (g: ReturnType<typeof settore>, faccia: Material, bordo: Material, dentro: Group) => {
      if (!g) return null;
      const b = new Mesh(g, [faccia, bordo]);
      b.castShadow = b.receiveShadow = true;
      dentro.add(b);
      return b;
    };
    // La piastra sotto è il disco intero: dove non c'è pietra, c'è spazio libero.
    const piastra = metti(settore(0, GIRO - 0.0001, r(1) - 0.012, r(2) + 0.004, 0.022), m.base, m.base, disco);
    if (piastra) piastra.position.z = -0.03;

    const centro = (da: number, quota: number, livello: number) => {
      const [a, q] = [(da + quota / 2) * GIRO, (r(livello) + r(livello + 1)) / 2];
      return new Vector3(q * Math.sin(a), q * Math.cos(a), altezza(livello));
    };
    /** La cartella verde più grande che contiene questo pezzo. */
    const cima = (n: Nodo) => {
      let verde: Nodo | null = null;
      for (let x: Nodo | null = n; x; x = x.su) if (x.accende === 'g') verde = x;
      return verde;
    };
    for (const p of pezzi) {
      const { nodo, da, quota, livello, tono } = p;
      const verde = cima(nodo);
      let mucchio = this.mucchi.find(x => x.nodo === verde);
      if (verde && !mucchio) {
        mucchio = { nodo: verde, gruppo: new Group(), angolo: (da + quota / 2) * GIRO, centro: centro(da, quota, livello) };
        disco.add(mucchio.gruppo);
        this.mucchi.push(mucchio);
      }
      const mesh = metti(
        settore(da * GIRO, (da + quota) * GIRO, r(livello), r(livello + 1), altezza(livello) * (nodo.ignoto ? 0.4 : 1)),
        verde ? m.verde : m.toni[tono]!, verde ? m.bordoVerde : m.bordo, mucchio?.gruppo ?? disco,
      );
      if (mesh) this.fermi.push({ mesh, da, livello });
      if (livello === 1 && quota > 0.05) this.scrivi(nodo.nome.split(' '), () => centro(da, quota, 1), 1, 1);
    }
    for (const x of this.mucchi) this.scrivi([x.nodo.nome, peso(x.nodo.peso)], () => x.centro.clone().applyMatrix4(x.gruppo.matrix), 2, 3, 'alta');
    this.mucchi.sort((x, y) => (x.angolo > y.angolo ? 1 : -1));
    const vuoto = 1 - USATI / CAPIENZA;
    this.scrivi(['Libero', peso(CAPIENZA - USATI)], () => centro(1 - vuoto, vuoto, 1).setZ(0), 1, 1);
    this.scrivi([peso(USATI), 'usati'], () => new Vector3(0, 0, 0.02), 1, 4, 'foro');
  }

  private scrivi(righe: string[], dove: () => Vector3, da: number, a: number, classe = '') {
    const el = document.createElement('span');
    el.className = `scritta ${classe}`;
    el.append(...righe.map(t => Object.assign(document.createElement('span'), { textContent: t })));
    this.dove.append(el);
    this.scritte.push({ el, dove, da, a });
  }

  private misura() {
    if (!this.dove.clientWidth || !this.dove.clientHeight) return;
    this.largo = this.dove.clientWidth;
    this.alto = this.dove.clientHeight;
    this.disegnatore.setPixelRatio(this.nitida);
    this.disegnatore.setSize(this.largo, this.alto, false);
    if (this.caricata) this.fotogramma(performance.now());
  }

  private chiedi() {
    if (this.giro || !this.caricata || !this.inVista) return;
    this.giro = requestAnimationFrame(t => {
      this.giro = 0;
      this.fotogramma(t);
    });
  }

  private fotogramma(t: number) {
    if (!this.largo || !this.caricata) return;
    const passati = t - this.prima;
    const dt = lim(passati / 1000, 0.001, 0.05);
    this.prima = t;
    // Lo scorrimento arriva a scatti: il disco lo insegue, senza dipendere da quanti fotogrammi fa lo schermo.
    const insegue = 1 - Math.exp(-dt * 9);
    this.ora = Math.abs(this.meta - this.ora) < 0.0005 ? this.meta : mescola(this.ora, this.meta, insegue);
    this.occhio.lerp(this.mira, 1 - Math.exp(-dt * 4));
    if (this.occhio.distanceTo(this.mira) < 0.002) this.occhio.copy(this.mira);

    const alzati = this.entrata === null ? Infinity : t - this.entrata;
    for (const { mesh, da, livello } of this.fermi) {
      const k = alzati === Infinity ? 1 : 1 - (1 - lim((alzati - da * 700 - livello * 90) / 620)) ** 3;
      mesh.visible = k > 0;
      mesh.scale.z = Math.max(0.001, k);
    }
    if (alzati > 1900) this.entrata = null;

    this.accendi(alzati === Infinity ? 1 : dolce((alzati - 1000) / 800));
    this.sposta();
    this.inquadra();
    this.disegnatore.render(this.scena, this.camera);
    this.etichette();

    const ancora = this.entrata !== null || this.ora !== this.meta || !this.occhio.equals(this.mira);
    // Su un computer lento si perde un po' di nitidezza, non la fluidità.
    this.lenti = ancora && passati > 30 && passati < 400 ? this.lenti + 1 : Math.max(0, this.lenti - 0.5);
    if (this.lenti > 14 && this.nitida > 1) {
      this.nitida = Math.max(1, this.nitida - 0.5);
      this.lenti = 0;
      this.disegnatore.setPixelRatio(this.nitida);
    }
    if (ancora) this.chiedi();
  }

  /** Il verde è acceso all'inizio, si spegne mentre si guarda solo la pietra e torna quando si parla di lui. */
  private accendi(entra: number) {
    const p = this.ora;
    const quanto = entra * (p < 1 ? 1 - dolce(p * 1.4) : p < 2 ? dolce((p - 1.2) / 0.7) : 1);
    const forte = p > 1.5 && p < 3.5 ? 1.3 : 1;
    const { verde, bordoVerde, bordo } = this.m;
    verde.color.set('#93979e').multiplyScalar(0.8).lerp(new Color(VERDE).multiplyScalar(0.24), quanto);
    verde.emissiveIntensity = 1.2 * quanto * forte;
    bordoVerde.color.copy(bordo.color).lerp(new Color(VERDE).multiplyScalar(0.5), quanto);
    bordoVerde.emissiveIntensity = 0.34 * quanto;
    bordoVerde.metalness = mescola(1, 0.3, quanto);
    this.bagliore.intensity = 0.32 * quanto;
  }

  /** I pezzi si alzano, girano attorno al disco e si posano in fila lì davanti. */
  private sposta() {
    const { mucchi } = this;
    mucchi.forEach(({ gruppo, angolo, centro }, i) => {
      const { fuori, su } = strada(uscita(this.ora, i, mucchi.length));
      const gira = (nelCestino(i, mucchi.length) - POSE.largo[3]!.giro - angolo) * fuori;
      // Si posano tutti alla stessa distanza dal centro, qualunque fosse il loro anello.
      const viaggio = fuori * ((this.largo < 800 ? 1.6 : 1.42) - Math.hypot(centro.x, centro.y));
      gruppo.rotation.z = -gira;
      gruppo.position.set(Math.sin(angolo + gira) * viaggio, Math.cos(angolo + gira) * viaggio, su * 0.3 - fuori * 0.03);
      gruppo.updateMatrix();
      if (i === 0) this.bagliore.position.copy(centro).applyMatrix4(gruppo.matrix).add(new Vector3(0, 0, 0.16));
    });
  }

  private inquadra() {
    const { camera: c, largo, alto } = this;
    const stretto = largo < 800;
    const q = posa(this.ora, stretto ? 'stretto' : 'largo');
    const spazio = stretto ? Math.min(largo, alto * mescola(0.5, 0.62, dolce(this.ora))) : Math.min(alto, largo * 0.62);
    const distanza = alto / (q.grande * spazio * Math.tan((c.fov * Math.PI) / 360));
    const a = ((q.alta - this.occhio.y * 2.2) * Math.PI) / 180;
    c.aspect = largo / alto;
    c.position.set(0, -Math.cos(a) * distanza, Math.sin(a) * distanza);
    c.up.set(0, 0, 1);
    c.lookAt(0, 0, 0);
    c.setViewOffset(largo, alto, -q.x * largo, -q.y * alto, largo, alto);
    c.updateMatrixWorld();
    // Un giro positivo porta i blocchi in senso orario, come si legge la mappa.
    this.disco.rotation.z = -q.giro + this.occhio.x * 0.05;
    this.disco.updateMatrixWorld(true);
  }

  private etichette() {
    for (const { el, dove, da, a } of this.scritte) {
      // Sul telefono il totale nel foro si scontra con i nomi dei blocchi: arriva quando i nomi se ne vanno.
      const quanto = acceso(this.ora, this.largo < 800 && el.classList.contains('foro') ? 3 : da, a);
      el.style.opacity = String(quanto);
      if (!quanto) continue;
      const v = dove().applyMatrix4(this.disco.matrixWorld).project(this.camera);
      el.style.transform = `translate(${((v.x + 1) / 2) * this.largo}px, ${((1 - v.y) / 2) * this.alto}px) translate(-50%, -50%)`;
    }
  }
}
