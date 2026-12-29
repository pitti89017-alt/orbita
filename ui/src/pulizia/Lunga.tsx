import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { fetta } from './fetta';

type Props<T> = {
  voci: T[];
  /** Quanto è alta ogni riga chiusa, in pixel. */
  alta: number;
  /** La riga aperta, che può essere alta quanto vuole. */
  aperta?: number | null;
  /** Una riga: deve essere un `<li>` con le proprietà che riceve. */
  riga: (v: T, posto: { 'aria-setsize': number; 'aria-posinset': number; 'data-riga': number }) => ReactNode;
};

/** Un elenco che può avere migliaia di righe: disegna solo quelle che si vedono, e al posto delle altre lascia lo spazio vuoto. */
export function Lunga<T>({ voci, alta, aperta = null, riga }: Props<T>) {
  const elenco = useRef<HTMLUListElement>(null);
  const n = voci.length;
  const [visto, setVisto] = useState<[number, number]>([0, 40]);
  const [extra, setExtra] = useState(0);

  useLayoutEffect(() => {
    const guarda = () => {
      const ul = elenco.current;
      if (!ul) return;
      const nuova = fetta({ n, alta, scorso: -ul.getBoundingClientRect().top, visto: innerHeight, aperta, extra });
      setVisto(v => (v[0] === nuova[0] && v[1] === nuova[1] ? v : nuova));
    };
    guarda();
    // Le righe nuove devono esserci già in questo fotogramma: un attimo dopo si vedrebbe il vuoto.
    const subito = () => flushSync(guarda);
    // Lo scorrimento non risale fino alla finestra, ma si può ascoltare mentre scende: così va bene qualunque cosa scorra.
    addEventListener('scroll', subito, { capture: true, passive: true });
    addEventListener('resize', subito);
    return () => {
      removeEventListener('scroll', subito, { capture: true });
      removeEventListener('resize', subito);
    };
  }, [n, alta, aperta, extra]);

  // La riga che si stava usando può sparire scorrendo: i tasti devono continuare a muovere l'elenco.
  const dentro = useRef(false);
  useLayoutEffect(() => {
    if (dentro.current && document.activeElement === document.body) elenco.current?.closest<HTMLElement>('[tabindex]')?.focus({ preventScroll: true });
  }, [visto]);

  useEffect(() => {
    const li = aperta === null ? null : elenco.current?.querySelector(`[data-riga="${aperta}"]`);
    if (aperta === null) setExtra(0);
    if (!li) return;
    const o = new ResizeObserver(() => setExtra(li.getBoundingClientRect().height - alta));
    o.observe(li);
    return () => o.disconnect();
  }, [aperta, alta, visto]);

  const [da, a] = [Math.min(visto[0], n), Math.min(visto[1], n)];
  const vuoto = (dalla: number, alla: number) => (alla - dalla) * alta + (aperta !== null && aperta >= dalla && aperta < alla ? extra : 0);
  return (
    <ul role="list" ref={elenco} onFocus={() => void (dentro.current = true)} onBlur={() => void (dentro.current = false)} style={{ paddingTop: vuoto(0, da), paddingBottom: vuoto(a, n) }}>
      {voci.slice(da, a).map((v, i) => riga(v, { 'aria-setsize': n, 'aria-posinset': da + i + 1, 'data-riga': da + i }))}
    </ul>
  );
}
