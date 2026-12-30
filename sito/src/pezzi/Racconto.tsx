'use client';
import { type ReactNode, useEffect, useRef, useState } from 'react';
import type { Scena } from '../mappa/scena';
import { passo } from '../mappa/percorso';

/** La prima parte della pagina. I testi (`children`) sono già nella pagina: qui si aggiunge il disco che li segue. */
export function Racconto({ children }: { children: ReactNode }) {
  const sezione = useRef<HTMLElement>(null);
  const dove = useRef<HTMLDivElement>(null);
  const [pronto, setPronto] = useState(false);
  /** Il passo intero, per la foto che fa le veci del 3D. */
  const [fermo, setFermo] = useState(0);
  const [senza, setSenza] = useState(false);

  useEffect(() => {
    let scena: Scena | null = null;
    let via = false;
    const nato = performance.now();
    const riquadri = [...sezione.current!.querySelectorAll('[data-passo]')];
    const segui = () => {
      const p = passo(riquadri.map(r => r.getBoundingClientRect().top), innerHeight);
      scena?.vai(p);
      setFermo(Math.round(p));
    };
    // Prima il testo e i pulsanti, poi il motore 3D.
    import('../mappa/scena').then(({ Scena }) => {
      if (via) return;
      // Se la foto si vede già, il disco le si mette sopra uguale. Se no, si alza dal niente.
      scena = new Scena(dove.current!, () => performance.now() - nato < 1500 && scrollY < innerHeight / 2);
      scena.pronta = () => setPronto(true);
      scena.tela.addEventListener('webglcontextlost', () => { if (!via) { setPronto(false); setSenza(true); } });
      segui();
    }).catch(() => via || setSenza(true));
    segui();
    addEventListener('scroll', segui, { passive: true });
    addEventListener('resize', segui);
    return () => {
      via = true;
      removeEventListener('scroll', segui);
      removeEventListener('resize', segui);
      scena?.chiudi();
    };
  }, []);

  return (
    <section ref={sezione} className="racconto relative" data-pronto={pronto ? 'si' : 'no'}>
      <div className="absolute inset-0" aria-hidden="true"><div className="palco">
        {[0, 1, 2, 3, 4].map(i => (i === 0 || senza) && (
          <picture key={i}>
            <source media="(max-width: 799px)" srcSet={`/disco/${i}-stretto.webp`} />
            <img src={`/disco/${i}.webp`} alt="" className="riserva" data-qui={i === (senza ? fermo : 0) || undefined} fetchPriority={i ? 'low' : 'auto'} />
          </picture>
        ))}
        <div ref={dove} className="scena" hidden={senza} />
        <p className="largo absolute inset-x-0 bottom-5 text-right text-[13px] text-tenue">Disco di esempio, con cartelle inventate</p>
      </div></div>
      <div>{children}</div>
    </section>
  );
}
