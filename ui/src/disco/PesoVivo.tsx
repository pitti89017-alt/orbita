import { useEffect, useState } from 'react';
import { calmo } from '../mappa/disegno';
import { peso } from '../misure';

/** Un peso che scende fino a quello nuovo mentre la voce tolta se ne va. Cambia chiave quando comincia un'altra storia. */
export function PesoVivo({ da, a, attesa }: { da: number; a: number; attesa: number }) {
  const [ora, setOra] = useState(da);
  useEffect(() => {
    if (ora === a || calmo()) return setOra(a);
    let giro = 0;
    const inizio = performance.now() + attesa;
    const passo = (t: number) => {
      const k = Math.min(1, Math.max(0, (t - inizio) / 480));
      setOra(ora + (a - ora) * (1 - (1 - k) ** 3));
      if (k < 1) giro = requestAnimationFrame(passo);
    };
    giro = requestAnimationFrame(passo);
    return () => cancelAnimationFrame(giro);
  }, [a]);
  return peso(ora);
}
