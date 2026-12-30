import { useLayoutEffect, useRef } from 'react';
import { nomeVisibile } from '../disco/testi';
import { peso } from '../misure';
import type { Fatte, Tornate } from '../motore';
import { conNome, type Nomi } from './Conferma';
import { type Cosa, Mucchio, Rimasti, Titolo } from './Mucchio';
import { eliminati, type Guardata, percheResta, rimessi, spostati } from './testi';

const inCose = (voci: Tornate['voci']): Cosa[] => voci.map(v => ({ id: v.id, nome: nomeVisibile(v.nome), peso: v.peso, perche: v.resta ? percheResta(v.resta) : undefined }));

export function Spostati({ fatte, nomi, guardata }: { fatte: Fatte; nomi: Nomi; guardata?: Guardata }) {
  const r = spostati(fatte.voci, guardata);
  return (
    <>
      <Titolo>{r.titolo}</Titolo>
      {r.testo && <p>{r.testo}</p>}
      <Mucchio voci={conNome(r.fatti, nomi)} nome="Nel Cestino" />
      <Rimasti titolo={r.resto} voci={conNome(r.restano, nomi)} />
    </>
  );
}

export function Rimessi({ tornate }: { tornate: Tornate }) {
  const r = rimessi(tornate.voci);
  return (
    <>
      <Titolo>{r.titolo}</Titolo>
      <Rimasti titolo={r.resto} voci={inCose(r.restano)} />
    </>
  );
}

export function Eliminati({ tornate, ora }: { tornate: Tornate; ora: { liberi: number; capienza: number } | null }) {
  const r = eliminati(tornate, ora);
  return (
    <>
      <Titolo>{r.liberato ? <><span className="sr-only">{r.titolo}</span><span aria-hidden="true">Hai liberato <Sale byte={r.liberato} />.</span></> : r.titolo}</Titolo>
      {r.testo && <p>{r.testo}</p>}
      <Rimasti titolo={r.resto} voci={inCose(r.restano)} />
    </>
  );
}

const DURA = 800;
/** Un peso che sale fino a quello vero, in meno di un secondo. Fermo se si è chiesto meno movimento. */
export function Sale({ byte }: { byte: number }) {
  const scritta = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const inizio = performance.now();
    let giro = 0;
    const passo = () => {
      const t = Math.min(1, (performance.now() - inizio) / DURA);
      scritta.current!.textContent = peso(Math.round(byte * (1 - (1 - t) ** 3)));
      if (t < 1) giro = requestAnimationFrame(passo);
    };
    passo();
    return () => cancelAnimationFrame(giro);
  }, [byte]);
  return <span ref={scritta} className="tabular-nums">{peso(byte)}</span>;
}
