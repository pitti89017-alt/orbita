import { peso } from '../misure';
import type { Analisi } from '../motore';
import { diTroppo, nomeSistema, nonSpiegato } from './testi';

type Riga = { nome: string; peso: number; nota: string; colore: string; aiuto?: boolean };

/** Dove va lo spazio, riga per riga: la somma è sempre lo spazio usato che dichiara il sistema. `permesso`: spiega come darlo, se serve dirlo qui. */
export function Conto({ analisi, sistema, permesso }: { analisi: Analisi; sistema: string; permesso: (() => void) | null }) {
  const { conto: c, letteMale, capienza, liberi } = analisi;
  const righe: Riga[] = [
    { nome: 'File e cartelle', peso: c.file, nota: `Letti uno per uno${sistema === 'windows' ? ', compreso Windows' : ''}.`, colore: 'bg-conto-file' },
    { nome: nomeSistema(sistema), peso: c.sistema + c.servizio, nota: `Il sistema ${peso(c.sistema)}; avvio, recupero e memoria virtuale ${peso(c.servizio)}. Sono parti protette del disco.`, colore: 'bg-conto-sistema' },
    { nome: 'Non spiegato', peso: Math.max(0, c.scarto), nota: nonSpiegato(analisi, sistema), colore: 'tratteggio', aiuto: letteMale.protette > 0 },
  ].filter(r => r.peso > 0);
  // Se le righe pesano più dello spazio usato la barra si adatta: non esce dal bordo e non ha pezzi negativi.
  const intera = Math.max(capienza, liberi + righe.reduce((s, r) => s + r.peso, 0));
  return (
    <section aria-labelledby="conto" className="flex max-w-[620px] flex-col gap-5">
      <h2 id="conto" className="sr-only">Dove va lo spazio</h2>
      <div aria-hidden="true" className="flex h-[22px] gap-[2px] overflow-hidden rounded-[6px]">
        {righe.map(r => <i key={r.nome} className={`min-w-[3px] ${r.colore}`} style={{ width: `${(r.peso / intera) * 100}%` }} />)}
        <i className="flex-1 bg-conto-libero" />
      </div>
      <dl>
        {righe.map(r => (
          <div key={r.nome} className="grid grid-cols-[14px_minmax(0,1fr)_auto] gap-x-3 border-b border-riga py-2.5">
            <dt className="col-span-2 grid grid-cols-subgrid items-center font-medium"><i aria-hidden="true" className={`size-[14px] rounded-[4px] ${r.colore}`} />{r.nome}</dt>
            <dd className="tabular-nums">{peso(r.peso)}</dd>
            <dd className="col-start-2 text-[13px] text-tenue">{r.nota}</dd>
            {r.aiuto && permesso && <dd className="col-start-2 mt-2"><button type="button" className="bottone" onClick={permesso}>Come dare il permesso</button></dd>}
          </div>
        ))}
        <Totale nome="Spazio usato" valore={c.usati} nota={c.scarto < 0 ? diTroppo(c) : ''} />
        <Totale nome="Spazio libero" valore={liberi} nota={c.liberabili ? `Se serve, macOS può liberarne altri ${peso(c.liberabili)} da solo.` : ''} />
      </dl>
    </section>
  );
}

const Totale = ({ nome, valore, nota }: { nome: string; valore: number; nota: string }) => (
  <div className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 pt-2.5">
    <dt>{nome}</dt>
    <dd className="tabular-nums">{peso(valore)}</dd>
    {nota && <dd className="text-[13px] text-tenue">{nota}</dd>}
  </div>
);
