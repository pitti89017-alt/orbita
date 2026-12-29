import { type ReactNode, type Ref, useEffect, useImperativeHandle, useRef } from 'react';
import { Disco3D } from '../mappa/disco3d';
import type { Disegno } from '../mappa/disegno';
import type { Nodo } from '../mappa/nodo';
import { Rettangoli } from '../mappa/rettangoli';
import { peso } from '../misure';
import type { Luce } from './testi';

export type Forma = 'anelli' | 'rettangoli';
/** Cosa mostrare. `intero` è il peso che vale tutto il giro; con `usati` l'analisi non è finita e `radice` ha i gruppi letti finora. */
export type Veduta = { radice: Nodo; intero: number; usati?: number };
export type Maniglia = { evidenzia: (id: number | null) => void };

type Props = {
  ref?: Ref<Maniglia>;
  forma: Forma;
  /** `null`: resta quello che c'è. */
  veduta: Veduta | null;
  /** Quale livello si accende. */
  luce: Luce;
  scelta: number | null;
  punta: (n: Nodo | null) => void;
  scegli: (n: Nodo) => void;
  /** Il 3D su questo computer non va. */
  caduta: () => void;
  /** Cosa scrivere nel foro degli anelli. */
  children: ReactNode;
};

/** La mappa dello spazio. Chi usa la tastiera o un lettore di schermo trova le stesse voci nell'elenco accanto. */
export default function Mappa({ ref, forma, veduta, luce, scelta, punta, scegli, caduta, children }: Props) {
  const tela = useRef<HTMLDivElement>(null);
  const cornice = useRef<HTMLDivElement>(null);
  const fumetto = useRef<HTMLDivElement>(null);
  const disegno = useRef<Disegno | null>(null);
  const ultima = useRef<Veduta | null>(null);
  const accesa = useRef(luce);
  // Il disegno vive più a lungo di un aggiornamento della pagina: chiama sempre le funzioni di adesso.
  const chiama = useRef({ punta, scegli, caduta });
  chiama.current = { punta, scegli, caduta };

  useEffect(() => {
    // Presi adesso: lasciando la pagina React svuota i riferimenti prima di chiamare la pulizia qui sotto.
    const f = fumetto.current!;
    const t = tela.current!;
    const spiega = (n: Nodo | null, e?: PointerEvent) => {
      chiama.current.punta(n);
      f.hidden = !n || !e || e.pointerType === 'touch';
      if (f.hidden || !n || !e) return;
      f.replaceChildren(Object.assign(document.createElement('bdi'), { textContent: n.nome }), ` ${peso(n.peso)}`);
      f.style.left = `${Math.max(8, Math.min(e.clientX + 14, innerWidth - f.offsetWidth - 8))}px`;
      f.style.top = `${Math.max(8, Math.min(e.clientY + 18, innerHeight - f.offsetHeight - 8))}px`;
    };
    const scegli = (n: Nodo) => {
      spiega(null);
      chiama.current.scegli(n);
    };
    const foro = (x: number, y: number, raggio: number) => {
      t.style.setProperty('--cx', `${x}px`);
      t.style.setProperty('--cy', `${y}px`);
      t.style.setProperty('--foro', `${raggio}px`);
      // Se il foro è troppo piccolo il peso coprirebbe i blocchi: è scritto anche sotto la mappa.
      t.toggleAttribute('data-piccola', raggio < 38);
    };
    let d: Disegno;
    try {
      d = forma === 'anelli' ? new Disco3D({ punta: spiega, scegli, foro, nomi: true, perso: () => chiama.current.caduta() }, true) : new Rettangoli({ punta: spiega, scegli });
    } catch {
      return chiama.current.caduta();
    }
    disegno.current = d;
    d.luce = accesa.current;
    d.attacca(cornice.current!);
    if (ultima.current) mostra(d, ultima.current);
    // Il tema cambia insieme al sistema, anche a finestra aperta.
    const tema = new MutationObserver(() => d.tema());
    tema.observe(document.documentElement, { attributeFilter: ['data-tema'] });
    return () => {
      tema.disconnect();
      d.chiudi();
      disegno.current = null;
      spiega(null);
    };
  }, [forma]);

  useEffect(() => {
    accesa.current = luce;
    const d = disegno.current;
    if (!d || d.luce === luce) return;
    d.luce = luce;
    d.tema();
  }, [luce]);

  useEffect(() => {
    if (!veduta) return;
    ultima.current = veduta;
    if (disegno.current) mostra(disegno.current, veduta);
  }, [veduta]);

  const voce = (id: number | null) => (id === null ? null : ultima.current?.radice.figli.find(f => f.id === id) ?? null);
  useEffect(() => {
    if (disegno.current) disegno.current.scelto = voce(scelta);
  }, [scelta, veduta, forma]);
  useImperativeHandle(ref, () => ({ evidenzia: id => disegno.current?.evidenzia(voce(id)) }), []);

  return (
    <div ref={tela} data-forma={forma} className="tela">
      <div ref={cornice} role="img" aria-label="Mappa dello spazio. Le stesse voci sono nell’elenco." className="absolute inset-0" />
      {forma === 'anelli' && children}
      <div ref={fumetto} hidden aria-hidden="true" className="fumetto tabular-nums" />
    </div>
  );
}

const mostra = (d: Disegno, { radice, intero, usati }: Veduta) => (usati === undefined ? d.vai(radice, intero) : d.leggi(radice, usati, intero));
