'use client';
import { useEffect, useRef, useState } from 'react';
import type { Disegno } from '../dallapp/mappa/disegno';
import type { Etichetta } from '../dallapp/mappa/etichetta';
import type { Nodo } from '../dallapp/mappa/nodo';
import { peso } from '../dallapp/misure';
import { CAPIENZA, ESEMPIO, USATI, verdi } from '../mappa/esempio';

const gialli = (n: Nodo): number => (n.figli.length ? n.figli.reduce((s, f) => s + gialli(f), 0) : n.accende === 'y' ? n.peso : 0);
const strada = (n: Nodo): Nodo[] => (n.su ? [...strada(n.su), n] : [n]);
const LUCI = [['g', 'Si ricrea da solo'], ['y', 'Da controllare']] as const;

/** La mappa dell'app, con lo stesso codice, su un disco inventato. Se il 3D non va si usano i rettangoli, come nell'app. */
export function Prova() {
  const tela = useRef<HTMLDivElement>(null);
  const cornice = useRef<HTMLDivElement>(null);
  const segno = useRef<HTMLDivElement>(null);
  const titolo = useRef<HTMLHeadingElement>(null);
  const disegno = useRef<Disegno | null>(null);
  const [qui, setQui] = useState(ESEMPIO);
  const [luce, setLuce] = useState<'g' | 'y'>('g');
  const [forma, setForma] = useState<'anelli' | 'rettangoli'>('anelli');
  const [sopra, setSopra] = useState<number | null>(null);
  const [vicina, setVicina] = useState(false);
  const adesso = useRef({ qui, luce });
  adesso.current = { qui, luce };

  useEffect(() => {
    const o = new IntersectionObserver(([v]) => { if (v?.isIntersecting) { setVicina(true); o.disconnect(); } }, { rootMargin: '500px' });
    o.observe(tela.current!);
    return () => o.disconnect();
  }, []);

  const mostra = (d: Disegno, n: Nodo) => d.vai(n, n === ESEMPIO ? CAPIENZA : n.peso);
  useEffect(() => {
    if (!vicina) return;
    let via = false;
    let etichetta: Etichetta | null = null;
    const t = tela.current!;
    const punta = (n: Nodo | null) => {
      while (n && n.su !== adesso.current.qui) n = n.su;
      setSopra(n?.id ?? null);
    };
    const scegli = (n: Nodo) => setQui(n.haFigli ? n : n.su ?? ESEMPIO);
    const foro = (x: number, y: number, raggio: number) => {
      t.style.setProperty('--cx', `${x}px`);
      t.style.setProperty('--cy', `${y}px`);
      t.toggleAttribute('data-piccola', raggio < 38);
    };
    void (async () => {
      let d: Disegno;
      try {
        if (forma === 'anelli') {
          const [{ Disco3D }, { Etichetta }] = await Promise.all([import('../dallapp/mappa/disco3d'), import('../dallapp/mappa/etichetta')]);
          if (via) return;
          etichetta = new Etichetta(segno.current!);
          d = new Disco3D({ punta, scegli, foro, segna: (n, x, y) => etichetta?.segna(n, x, y), nomi: true, perso: () => via || setForma('rettangoli') }, true);
        } else {
          const { Rettangoli } = await import('../dallapp/mappa/rettangoli');
          if (via) return;
          d = new Rettangoli({ punta, scegli });
        }
      } catch {
        etichetta?.chiudi();
        return void (via || forma === 'rettangoli' || setForma('rettangoli'));
      }
      disegno.current = d;
      d.luce = adesso.current.luce;
      d.attacca(cornice.current!);
      mostra(d, adesso.current.qui);
    })();
    return () => {
      via = true;
      disegno.current?.chiudi();
      disegno.current = null;
      etichetta?.chiudi();
    };
  }, [vicina, forma]);

  const primo = useRef(true);
  useEffect(() => {
    if (primo.current) return void (primo.current = false);
    if (disegno.current) mostra(disegno.current, qui);
  }, [qui]);
  useEffect(() => {
    const d = disegno.current;
    if (!d) return;
    d.luce = luce;
    d.tema();
  }, [luce]);

  /** Il pulsante premuto sparisce con la cartella di prima: il fuoco passa al nuovo titolo. */
  const apri = (n: Nodo) => {
    setSopra(null);
    setQui(n);
    titolo.current?.focus({ preventScroll: true });
  };
  const accesi = luce === 'g' ? verdi(qui) : gialli(qui);
  const frase = accesi
    ? luce === 'g' ? [`${peso(accesi)} si ricreano da soli.`, 'Il resto resta dov’è.'] : [`${peso(accesi)} da controllare.`, 'Decidi tu, uno per uno.']
    : [luce === 'g' ? 'Qui niente si ricrea da solo.' : 'Qui non c’è niente da controllare.', ''];

  return (
    <div className="lastra grid overflow-hidden lg:grid-cols-[minmax(0,1fr)_360px]">
      <div className="flex min-w-0 flex-col p-5 sm:p-7">
        <nav aria-label="Dove sei nel disco di esempio" className="flex min-h-11 flex-wrap items-center gap-x-2 text-[15px]">
          {strada(qui).map((n, i, tutte) => i < tutte.length - 1
            ? <span key={n.id} className="flex items-center gap-2 text-tenue"><button type="button" onClick={() => apri(n)} className="min-h-11 hover:text-testo">{n.nome}</button><span aria-hidden="true">›</span></span>
            : <h3 key="qui" ref={titolo} tabIndex={-1} className="text-[15px] font-medium outline-none">{n.nome}</h3>)}
        </nav>
        <div ref={tela} className="tela h-[min(92vw,420px)] sm:h-[520px]" data-forma={forma}>
          <div ref={cornice} role="img" aria-label="Mappa del disco di esempio. Le stesse voci sono nell’elenco." className="absolute inset-0" />
          {forma === 'anelli' && vicina && <p className="centro"><span className="text-[18px] tracking-[-0.035em] sm:text-[22px]">{peso(qui.peso)}</span><br /><span className="text-[14px] text-tenue">{qui === ESEMPIO ? 'usati' : 'in tutto'}</span></p>}
          <div ref={segno} aria-hidden="true" className="segno" />
        </div>
        <div className="mt-4 flex flex-wrap items-end justify-between gap-5">
          <p role="status" className="text-[clamp(24px,2.5vw,34px)] leading-[1.12] tracking-[-0.04em]">{frase[0]}<span className="piano">{frase[1]}</span></p>
          <div role="group" aria-label="Cosa accendere nella mappa" className="flex rounded-full bg-[var(--passa)] p-1 shadow-[var(--filo)]">
            {LUCI.map(([v, nome]) => <button key={v} type="button" aria-pressed={luce === v} onClick={() => setLuce(v)} className="min-h-10 rounded-full px-4 text-[15px] text-tenue hover:text-testo aria-pressed:bg-[image:var(--bot)] aria-pressed:text-testo aria-pressed:shadow-[var(--bot-filo)]">{nome}</button>)}
          </div>
        </div>
      </div>
      <ul className="border-riga p-3 max-lg:border-t sm:p-5 lg:border-l" aria-label={`Cosa contiene: ${qui.nome}`}>
        {qui.figli.map(f => {
          const parte = (luce === 'g' ? verdi(f) : gialli(f)) / f.peso;
          const dentro = (
            <>
              <span className="flex justify-between gap-4"><span>{f.nome}</span><span className="tabular-nums">{peso(f.peso)}</span></span>
              <span className="mt-2 flex h-[3px] gap-px" aria-hidden="true" style={{ width: `${Math.max(3, (f.peso / qui.figli[0]!.peso) * 100)}%` }}>
                {parte < 1 && <i className="h-full rounded-full bg-[var(--asta)]" style={{ flexGrow: 1 - parte }} />}
                {parte > 0 && <i className={`h-full rounded-full ${luce === 'g' ? 'bg-luce' : 'bg-attento'}`} style={{ flexGrow: parte }} />}
              </span>
              {parte > 0 && <span className="sr-only">, {luce === 'g' ? 'si ricreano da soli' : 'da controllare'}: {peso(parte * f.peso)}</span>}
            </>
          );
          const punta = { onPointerEnter: () => disegno.current?.evidenzia(f), onPointerLeave: () => disegno.current?.evidenzia(null) };
          const forma = `block w-full rounded-[10px] px-3 py-3 text-left text-[15px] ${sopra === f.id ? 'bg-[var(--scelta)]' : ''}`;
          return (
            <li key={f.id} {...punta}>
              {f.haFigli ? <button type="button" onClick={() => apri(f)} onFocus={punta.onPointerEnter} onBlur={punta.onPointerLeave} className={`${forma} hover:bg-[var(--passa)]`}>{dentro}</button> : <div className={forma}>{dentro}</div>}
            </li>
          );
        })}
        {qui === ESEMPIO && <li className="mt-2 flex justify-between border-t border-riga px-3 pt-4 text-[15px] text-tenue"><span>Spazio libero</span><span className="tabular-nums">{peso(CAPIENZA - USATI)}</span></li>}
      </ul>
    </div>
  );
}
