import { useEffect, useState } from 'react';

/** La finestra è larga meno di così? */
export function useStretto(meno: number) {
  const domanda = `(max-width: ${meno - 1}px)`;
  const [si, setSi] = useState(() => matchMedia(domanda).matches);
  useEffect(() => {
    const m = matchMedia(domanda);
    const cambia = () => setSi(m.matches);
    cambia();
    m.addEventListener('change', cambia);
    return () => m.removeEventListener('change', cambia);
  }, [domanda]);
  return si;
}
