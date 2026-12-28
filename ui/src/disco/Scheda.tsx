import { useEffect, useState } from 'react';
import { peso } from '../misure';
import * as motore from '../motore';
import { data, lettura, nomeVisibile, nonSpiegato, quanti } from './testi';

/** Tutto quello che si sa di una voce. `stretta`: ogni nome sta sopra il suo valore. */
export function Scheda({ voce: v, analisi, sistema, stretta }: { voce: motore.VoceVista; analisi: motore.Analisi; sistema: string; stretta?: boolean }) {
  const [via, setVia] = useState<string | null>(null);
  useEffect(() => {
    let vale = true;
    setVia(null);
    if (v.id != null) motore.via(v.id).then(x => vale && setVia(x), () => {});
    return () => void (vale = false);
  }, [v.id]);

  if (v.genere === 'non-spiegato') return <p className="text-tenue">{nonSpiegato(analisi, sistema)}</p>;
  if (v.genere === 'volume') return <p className="text-tenue">Una parte del disco che {sistema === 'macos' ? 'macOS' : 'il sistema'} usa da solo. Orbita ne conosce il peso, non il contenuto.</p>;

  const diverse = Math.abs(v.logica - v.peso) > Math.max(1e6, v.peso * 0.02);
  const perche = v.logica < v.peso
    ? 'Occupa di più perché il disco assegna lo spazio a blocchi interi.'
    : v.condivisa || v.soloCloud ? '' : 'Occupa di meno perché una parte è compressa o vuota.';
  const righe: [nome: string, valore: string, nota?: string][] = [];
  if (v.haFigli || v.genere === 'cartella') righe.push(['Contiene', quanti(v.file, 'file', 'file') + (v.cartelle ? ` in ${quanti(v.cartelle, 'cartella', 'cartelle')}` : '')]);
  if (diverse) righe.push([v.genere === 'file' ? 'Dimensione' : 'Dimensione dei file', peso(v.logica), perche]);
  if (v.condivisa) righe.push(['Copie', peso(v.condivisa), 'Non occupano altro spazio: lo dividono con l’originale.']);
  if (v.soloCloud) righe.push(['Solo nel cloud', quanti(v.soloCloud, 'file', 'file'), 'Orbita non li scarica.']);
  if (v.modificata) righe.push([v.genere === 'file' ? 'Modificato' : 'Modificata', data(v.modificata)]);
  if (via) righe.push(['Dove si trova', nomeVisibile(via)]);
  const avviso = lettura(v.lettura, sistema);
  return (
    <div className="grid gap-3">
      {avviso && <p>{avviso}</p>}
      <dl className={`grid gap-x-4 ${stretta ? 'gap-y-2.5 pb-1' : 'grid-cols-[auto_minmax(0,1fr)] gap-y-1.5'}`}>
        {righe.map(([nome, valore, nota]) => (
          <div key={nome} className={stretta ? '' : 'col-span-2 grid grid-cols-subgrid'}>
            <dt className="text-tenue">{nome}</dt>
            <dd className="tabular-nums [overflow-wrap:anywhere] select-text"><bdi>{valore}</bdi>{nota && <span className="block text-[13px] text-tenue">{nota}</span>}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
