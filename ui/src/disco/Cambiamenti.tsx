import { type PointerEvent, useEffect, useRef, useState } from 'react';
import { peso } from '../misure';
import type { Cambiamenti as Dati, Cambio } from '../motore';
import { data, nomeVisibile, rispettoA } from './testi';

const differenza = (n: number) => `${n > 0 ? '+' : '−'}${peso(Math.abs(n))}`;

/** C'è solo quando c'è un'analisi con cui confrontare, e finché quello che dice è ancora vero. */
export function TastoCambiamenti({ dati, superato, apri }: { dati: Dati | null; superato?: boolean; apri: () => void }) {
  return dati && !superato && <button type="button" className="bottone" onClick={apri}>Cosa è cambiato</button>;
}

/** Le cartelle cresciute e calate dall'analisi di prima, e lo spazio libero nel tempo. */
export function Cambiamenti({ dati, apri, chiudi }: { dati: Dati; apri: (id: number) => void; chiudi: () => void }) {
  const foglio = useRef<HTMLDialogElement>(null);
  useEffect(() => foglio.current?.showModal(), []);
  const vai = (id: number) => { foglio.current?.close(); apri(id); };
  const parti: [string, Cambio[]][] = [['Cresciute', dati.righe.filter(c => c.delta > 0)], ['Calate', dati.righe.filter(c => c.delta < 0)]];
  return (
    <dialog ref={foglio} onClose={chiudi} aria-labelledby="cambiamenti" className="foglio overflow-y-auto">
      <h2 id="cambiamenti" className="titolo">Cosa è cambiato</h2>
      <p className="text-tenue">{rispettoA(dati.da)}</p>
      {!dati.righe.length && <p>Nessuna cartella è cambiata di almeno 200 MB.</p>}
      {parti.map(([titolo, righe]) => !!righe.length && (
        <section key={titolo}>
          <h3 className="pb-1 font-medium">{titolo}</h3>
          <ul>{righe.map(c => <Riga key={`${c.via}\n${c.delta}`} c={c} vai={vai} />)}</ul>
        </section>
      ))}
      {dati.liberi.length > 1 && <Liberi punti={dati.liberi} />}
      <form method="dialog" className="mt-2 flex justify-end"><button className="bottone" autoFocus>Chiudi</button></form>
    </dialog>
  );
}

function Riga({ c, vai }: { c: Cambio; vai: (id: number) => void }) {
  // Il disco intero e le cartelle sparite non hanno dove portare.
  const id = c.via && c.id !== null ? c.id : null;
  // Senza numero non è più fra le cartelle dell'analisi. Il peso a zero non basta: sotto i 20 MB non si ricorda.
  const nota = !c.via ? null : c.resto ? 'Il resto di questa cartella' : c.id === null ? 'Non c’è più' : null;
  const dentro = (
    <>
      <span className="min-w-0 flex-1 [overflow-wrap:anywhere]">
        <bdi>{c.via ? nomeVisibile(c.via) : 'Sparso in tante cartelle'}</bdi>
        {nota && <span className="block text-[13px] text-tenue">{nota}</span>}
      </span>
      <span className="flex-none tabular-nums">{differenza(c.delta)}</span>
    </>
  );
  const riga = 'flex w-full items-baseline gap-4 py-2 text-left';
  return (
    <li className="border-t border-riga">
      {id === null ? <span className={riga}>{dentro}</span> : <button type="button" data-cartella={id} className={`${riga} hover:bg-passa`} onClick={() => vai(id)}>{dentro}</button>}
    </li>
  );
}

const LARGO = 432, ALTO = 140, BORDO = 6, SOPRA = 20, SOTTO = 40, BASE = 118;

/** Lo spazio libero giorno per giorno: una linea sola, e i numeri anche in tabella. */
function Liberi({ punti }: { punti: [number, number][] }) {
  const [sopra, setSopra] = useState<number | null>(null);
  const quando = punti.map(p => p[0]), liberi = punti.map(p => p[1]);
  const primo = quando[0]!, durata = quando.at(-1)! - primo || 1;
  const basso = Math.min(...liberi), alto = Math.max(...liberi);
  // La scala non parte da zero: pochi GB di differenza su centinaia non si vedrebbero. I numeri sono scritti.
  const margine = (alto - basso) * 0.15 || alto * 0.02 || 1;
  const x = (s: number) => BORDO + ((s - primo) / durata) * (LARGO - 2 * BORDO);
  const y = (b: number) => SOPRA + (1 - (b - basso + margine) / (alto - basso + 2 * margine)) * (ALTO - SOPRA - SOTTO);
  // Il numero sta accanto al suo punto, dalla parte dove la linea non passa.
  const accanto = (i: number, vicino: number) => y(liberi[i]!) + (liberi[vicino]! > liberi[i]! ? 18 : -9);
  const punta = (e: PointerEvent<SVGSVGElement>) => {
    const r = e.currentTarget.getBoundingClientRect(), qui = ((e.clientX - r.left) / r.width) * LARGO;
    setSopra(punti.reduce((m, p, i) => (Math.abs(x(p[0]) - qui) < Math.abs(x(punti[m]![0]) - qui) ? i : m), 0));
  };
  const scelto = punti[sopra ?? punti.length - 1]!;
  return (
    <section className="border-t border-riga pt-3">
      <h3 className="font-medium">Spazio libero</h3>
      <p className="text-[13px] text-tenue tabular-nums">{data(scelto[0])}: {peso(scelto[1])}</p>
      <svg viewBox={`0 0 ${LARGO} ${ALTO}`} className="block w-full touch-none" role="img" aria-label={`Spazio libero: da ${peso(liberi[0]!)} a ${peso(liberi.at(-1)!)}`} onPointerMove={punta} onPointerLeave={() => setSopra(null)}>
        <line x1={0} x2={LARGO} y1={BASE} y2={BASE} stroke="var(--riga)" />
        {sopra !== null && <line x1={x(scelto[0])} x2={x(scelto[0])} y1={SOPRA - 8} y2={BASE} stroke="var(--asta)" />}
        <polyline points={punti.map(p => `${x(p[0])},${y(p[1])}`).join(' ')} fill="none" stroke="var(--conto-file)" strokeWidth={2} strokeLinejoin="round" />
        {[0, punti.length - 1].map(i => <circle key={i} cx={x(quando[i]!)} cy={y(liberi[i]!)} r={4} fill="var(--conto-file)" stroke="var(--foglio)" strokeWidth={2} />)}
        {sopra !== null && <circle cx={x(scelto[0])} cy={y(scelto[1])} r={4} fill="var(--testo)" stroke="var(--foglio)" strokeWidth={2} />}
        <g fill="var(--tenue)" fontSize={12}>
          <text x={0} y={accanto(0, 1)}>{peso(liberi[0]!)}</text>
          <text x={LARGO} y={accanto(punti.length - 1, punti.length - 2)} textAnchor="end">{peso(liberi.at(-1)!)}</text>
          <text x={0} y={ALTO - 6}>{data(primo)}</text>
          <text x={LARGO} y={ALTO - 6} textAnchor="end">{data(quando.at(-1)!)}</text>
        </g>
      </svg>
      <details className="text-[13px]">
        <summary className="cursor-pointer text-tenue">I numeri</summary>
        <table className="mt-1 w-full tabular-nums">
          <thead className="sr-only"><tr><th>Giorno</th><th>Spazio libero</th></tr></thead>
          <tbody>{punti.map(([s, b]) => <tr key={s} className="border-t border-riga"><td className="py-1">{data(s)}</td><td className="text-right">{peso(b)}</td></tr>)}</tbody>
        </table>
      </details>
    </section>
  );
}
