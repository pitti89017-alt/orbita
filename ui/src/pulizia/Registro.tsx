import { useEffect, useState } from 'react';
import { Striscia } from '../disco/Striscia';
import { nomeVisibile, quando } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import * as motore from '../motore';
import { somma } from './elenco';
import { ALTA, frecce, type Posto } from './Fila';
import { type Avvio, Foglio } from './Foglio';
import { Lunga } from './Lunga';
import { Interruttore, Testata, Vuota } from './Pagina';
import type { Prova } from './prova';
import { siElimina, siRimette, type StatoRegistro } from './storia';
import { comeSta, statoVoce, titoloOperazione } from './testi';

type Props = { registro: StatoRegistro; /** Si sta leggendo il disco: intanto non si sposta niente. */ corsa: boolean; prova: Prova; dopo: () => void };

/** Tutto quello che Orbita ha spostato: com'è andata, dov'è adesso, e come tornare indietro. */
export function Registro({ registro: { letto, errore, nelCestino, rileggi }, corsa, prova, dopo }: Props) {
  const operazioni = letto?.operazioni ?? [];
  const [aperta, setAperta] = useState<number | null>(operazioni[0]?.numero ?? null);
  const [foglio, setFoglio] = useState<Avvio | null>(null);
  const [guasto, setGuasto] = useState<string | null>(null);
  const posto = operazioni.findIndex(o => o.numero === aperta);
  // L'ultima si apre da sola: di solito si viene qui per quella.
  const ultima = operazioni[0]?.numero;
  useEffect(() => setAperta(ultima ?? null), [ultima]);

  if (errore) return <Vuota capo titolo="Il registro non si apre." testo={errore}><button type="button" className="bottone" onClick={rileggi}>Riprova</button></Vuota>;
  const apriCestino = () => {
    setGuasto(null);
    motore.apriCestino().catch(e => setGuasto(String(e)));
  };
  const cose = (voci: motore.VoceRegistro[]) => voci.map(v => ({ id: v.id, nome: nomeVisibile(v.nome), peso: v.peso }));
  return (
    <>
      <Testata titolo="Registro" sotto={letto && operazioni.length ? (nelCestino ? `${peso(nelCestino)} ancora nel Cestino.` : 'Niente di suo nel Cestino.') : ''}>
        {prova.accesa && <Interruttore prova={prova} />}
        <button type="button" className="bottone" onClick={apriCestino}>Apri il Cestino</button>
      </Testata>
      {letto?.ricominciato && <Striscia testo="Il registro di prima era rovinato: Orbita l’ha messo da parte e ne ha cominciato uno nuovo. Quello che aveva già spostato, se c’è ancora, lo trovi nel Cestino." />}
      {prova.accesa && nelCestino > 0 && <Striscia testo="La modalità prova è accesa: per rimettere a posto o eliminare, spegnila." />}
      {guasto && <p role="alert" className="mx-6 mb-2 text-attento">{guasto}</p>}
      {letto && (operazioni.length ? (
        <div className="righe flex-1" tabIndex={-1} onKeyDown={frecce}>
          <Lunga
            voci={operazioni}
            alta={ALTA}
            aperta={posto >= 0 ? posto : null}
            riga={(o, dove) => (
              <Operazione
                key={o.numero}
                operazione={o}
                aperta={o.numero === aperta}
                apri={() => setAperta(a => (a === o.numero ? null : o.numero))}
                ferma={corsa || prova.accesa}
                perche={corsa ? 'Aspetta che l’analisi finisca.' : ''}
                rimetti={() => setFoglio({ fa: 'rimetti', operazione: o.numero, voci: cose(siRimette(o)) })}
                elimina={() => setFoglio({ fa: 'elimina', operazione: o.numero, voci: cose(siElimina(o)) })}
                posto={dove}
              />
            )}
          />
        </div>
      ) : <Vuota titolo="Ancora niente" testo="Qui trovi tutto quello che Orbita sposta nel Cestino, e da qui lo rimetti a posto." />)}
      {foglio && <Foglio avvio={foglio} permesso={null} chiudi={toccato => { setFoglio(null); toccato ? dopo() : void rileggi(); }} />}
    </>
  );
}

type PropsOperazione = { operazione: motore.Operazione; aperta: boolean; apri: () => void; ferma: boolean; /** Perché i pulsanti sono fermi. */ perche: string; rimetti: () => void; elimina: () => void; posto: Posto };

function Operazione({ operazione: o, aperta, apri, ferma, perche, rimetti, elimina, posto }: PropsOperazione) {
  const [tornano, vanno] = [siRimette(o).length, siElimina(o).length];
  return (
    <li {...posto} className="riga pl-6!">
      <button type="button" aria-expanded={aperta} onClick={apri}>
        <Icona nome="avanti" className={`size-4 text-tenue transition-transform motion-reduce:transition-none ${aperta ? 'rotate-90' : ''}`} />
        <span className="grid min-w-0 flex-1 leading-[1.36]">
          <bdi className="truncate">{titoloOperazione(o)}</bdi>
          <span className="truncate text-[13px] text-tenue">{comeSta(o)}</span>
        </span>
        <span className="col-quando w-auto! truncate">{quando(o.quando)}</span>
        <span className="col-peso">{peso(somma(o.voci.filter(v => v.stato !== 'saltato')))}</span>
      </button>
      {aperta && (
        <div className="grid basis-full gap-3 pt-1 pr-3 pb-5 pl-[35px]">
          <div role="group" tabIndex={0} aria-label="Cosa c’era" className="mucchio max-h-[44vh]!">
            <Lunga
              voci={o.voci}
              alta={76}
              riga={(v, dove) => (
                <li key={v.id} {...dove} className="flex items-center gap-3 px-3.5" style={{ height: 76 }}>
                  <span className="grid min-w-0 flex-1 leading-[1.36]">
                    <bdi className="truncate">{nomeVisibile(v.nome)}</bdi>
                    <span className="truncate text-[13px] text-tenue" title={statoVoce(v)}>{statoVoce(v)}</span>
                    <span className="truncate text-[13px] text-tenue select-text" title={nomeVisibile(v.via)}>Era in <bdi>{nomeVisibile(v.via)}</bdi></span>
                  </span>
                  <span className="text-tenue tabular-nums">{peso(v.peso)}</span>
                </li>
              )}
            />
          </div>
          {vanno > 0 && (
            <div className="flex flex-wrap items-center gap-2">
              {tornano > 0 && <button type="button" className="bottone" disabled={ferma} onClick={rimetti}>Rimetti a posto</button>}
              <button type="button" className="bottone" disabled={ferma} onClick={elimina}>Elimina per sempre…</button>
              {perche && <p className="ml-1 text-tenue">{perche}</p>}
            </div>
          )}
        </div>
      )}
    </li>
  );
}
