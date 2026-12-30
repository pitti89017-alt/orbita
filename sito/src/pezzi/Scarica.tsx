'use client';
import { useEffect, useState } from 'react';
import type { Sistema } from '../versione';

const NOMI = { mac: 'Mac', windows: 'Windows' } as const;

/** I due pulsanti. Restano sempre tutti e due: davanti va il sistema di chi guarda, se il browser lo dice. */
export function Scarica() {
  const [primo, setPrimo] = useState<Sistema>('mac');
  useEffect(() => { if (/Windows/.test(navigator.userAgent)) setPrimo('windows'); }, []);
  const ordine: Sistema[] = primo === 'mac' ? ['mac', 'windows'] : ['windows', 'mac'];
  return (
    <div className="flex flex-wrap gap-3">
      {ordine.map((s, i) => <a key={s} href={`/scarica/${s}`} rel="nofollow" className={i ? 'bottone' : 'bottone-primo'}>{i ? NOMI[s] : `Scarica per ${NOMI[s]}`}{i > 0 && <span className="sr-only">, scarica</span>}</a>)}
    </div>
  );
}
