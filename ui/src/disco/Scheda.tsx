import { useEffect, useState } from 'react';
import { peso } from '../misure';
import * as motore from '../motore';
import type { Voce } from '../pulizia/elenco';
import { Consiglio } from '../pulizia/Consiglio';
import { Livello } from '../pulizia/Livello';
import { seSiToglie } from '../pulizia/testi';
import { type Riga, Righe } from './Righe';
import { contiene, data, lettura, nomeVisibile, nonSpiegato, quanti } from './testi';

type Props = { voce: motore.VoceVista; /** Quando è stata fatta l'analisi che ha dato il numero a questa voce. */ di: number; analisi: motore.Analisi; sistema: string; stretta?: boolean; /** Cosa ne dice la pulizia, se si può togliere. */ pulizia?: Voce };

/** Tutto quello che si sa di una voce. `stretta`: ogni nome sta sopra il suo valore. */
export function Scheda({ voce: v, di, analisi, sistema, stretta, pulizia }: Props) {
  const [via, setVia] = useState<string | null>(null);
  useEffect(() => {
    let vale = true;
    setVia(null);
    if (v.id != null) motore.via(di, v.id).then(x => vale && setVia(x), () => {});
    return () => void (vale = false);
  }, [di, v.id]);

  if (v.genere === 'non-spiegato') return <p className="text-tenue">{nonSpiegato(analisi, sistema)}</p>;
  if (v.genere === 'volume') return <p className="text-tenue">Una parte del disco che {sistema === 'macos' ? 'macOS' : 'il sistema'} usa da solo. Orbita ne conosce il peso, non il contenuto.</p>;

  const diverse = Math.abs(v.logica - v.peso) > Math.max(1e6, v.peso * 0.02);
  const perche = v.logica < v.peso
    ? 'Occupa di più perché il disco assegna lo spazio a blocchi interi.'
    : v.condivisa || v.soloCloud ? '' : 'Occupa di meno perché una parte è compressa o vuota.';
  const righe: Riga[] = pulizia ? [['Cos’è', pulizia.cosa ?? pulizia.nome], ['Creato da', pulizia.chi]] : [];
  if (v.haFigli || v.genere === 'cartella') righe.push(['Contiene', contiene(v) || 'Niente']);
  if (diverse) righe.push([v.genere === 'file' ? 'Dimensione' : 'Dimensione dei file', peso(v.logica), perche]);
  if (v.condivisa) righe.push(['Copie', peso(v.condivisa), 'Non occupano altro spazio: lo dividono con l’originale.']);
  if (v.soloCloud) righe.push(['Solo nel cloud', quanti(v.soloCloud, 'file', 'file'), 'Orbita non li scarica.']);
  if (v.modificata) righe.push([v.genere === 'file' ? 'Modificato' : 'Modificata', data(v.modificata)]);
  if (via) righe.push(['Dove si trova', nomeVisibile(via)]);
  if (pulizia) righe.push(...seSiToglie(pulizia));
  const avviso = lettura(v.lettura, sistema);
  return (
    <div className="grid gap-3">
      {v.livello && <Livello quale={v.livello} />}
      {pulizia && <Consiglio voce={pulizia} />}
      {avviso && <p>{avviso}</p>}
      <Righe righe={righe} stretta={stretta} />
    </div>
  );
}
