import { useState } from 'react';
import { type Riga as Coppia, Righe } from '../disco/Righe';
import { data, intero } from '../disco/testi';
import { Icona } from '../icone';
import * as motore from '../motore';
import { Riquadro } from '../pulizia/Consiglio';
import { LIVELLI } from '../pulizia/testi';
import { nomeRiga } from './righe';
import { cheData, chiusi, DETTO, nota, quantoPesa } from './testi';

type Props = { riga: motore.RigaStrumento; /** Sta sotto la sua riga, che dice già nome e peso. */ dentro?: boolean; /** L'elenco si sta rileggendo: quello che si vede non vale più. */ ferma: boolean; togli: (r: motore.RigaStrumento) => void };

/** Cos'è, cosa conviene farne, cosa si perde, e il tasto per toglierla. Quello che Orbita non toglie non ha il tasto. */
export function Scheda({ riga: r, dentro, ferma, togli }: Props) {
  const [guasto, setGuasto] = useState('');
  const { icona, colore } = LIVELLI[r.livello];
  const [avviso, protetti] = [nota(r), chiusi(r)];
  const pesa = quantoPesa(r).replace(/^./, l => l.toUpperCase());
  const apri = () => {
    setGuasto('');
    motore.apriBackup().catch(e => setGuasto(String(e)));
  };
  const righe: Coppia[] = [
    ...(r.nome ? [['Cos’è', r.cosa] as Coppia] : []),
    ...(r.livello === 'rosso' && r.quante ? [['Quanti sono', intero(r.quante)] as Coppia] : []),
    [r.livello === 'rosso' ? 'Si vedono con' : 'Creato da', r.chi],
    ['Se lo togli', r.seTolgo],
    ...(r.livello === 'rosso' ? [] : [['Si recupera?', 'No: non passa dal Cestino.'] as Coppia]),
    ...(r.quando ? [[cheData(r), data(r.quando)] as Coppia] : []),
  ];
  return (
    <div className="grid gap-2.5">
      {!dentro && <div>
        <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{nomeRiga(r)}</bdi></h3>
        <p className="text-tenue tabular-nums">{pesa}</p>
      </div>}
      {dentro && (r.stima || r.peso === null) && <p className="text-tenue tabular-nums">{pesa}</p>}
      <p className="flex items-center gap-1.5"><Icona nome={icona} className={`size-4 ${colore}`} />{r.livello === 'rosso' ? 'Dati tuoi' : LIVELLI[r.livello].nome}</p>
      {avviso && <p className="flex gap-1.5"><Icona nome="avviso" className="mt-0.5 size-4 text-attento" /><span>{avviso}</span></p>}
      {protetti && <p className="flex gap-1.5"><Icona nome="lucchettoPieno" className="mt-0.5 size-4 text-tenue" /><span>{protetti}</span></p>}
      <Riquadro cosa={r.consiglio} perche={r.perche} detto={DETTO[r.consiglio]} />
      <Righe stretta={!dentro} righe={righe} />
      {r.toglie && <div className="flex flex-wrap items-center gap-x-3 gap-y-1"><button type="button" className="bottone" disabled={ferma} onClick={() => togli(r)}>Togli…</button>{ferma && <p className="text-tenue">Rileggo l’elenco…</p>}</div>}
      {r.regola === 'backup-telefoni' && !protetti && <div><button type="button" className="bottone" onClick={apri}>Apri nel Finder</button></div>}
      {guasto && <p role="alert" className="text-attento">{guasto}</p>}
    </div>
  );
}
