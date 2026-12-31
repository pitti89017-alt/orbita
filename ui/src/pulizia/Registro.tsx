import { type ReactNode, useEffect, useRef, useState } from 'react';
import { Striscia } from '../disco/Striscia';
import { nomeVisibile, quando } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import * as motore from '../motore';
import type { StatoStoria } from '../strumenti/stato';
import { comeSta as comeStaAttrezzo, raccontoDi } from '../strumenti/testi';
import { somma } from './elenco';
import { ALTA, frecce, type Posto } from './Fila';
import { type Avvio, Foglio } from './Foglio';
import { Lunga } from './Lunga';
import { Interruttore, Testata, Vuota } from './Pagina';
import type { Prova } from './prova';
import { siElimina, siRimette, type StatoRegistro } from './storia';
import { comeSta, statoVoce, titoloOperazione } from './testi';

type Props = { registro: StatoRegistro; /** Quello che non è passato dal Cestino. */ attrezzi: StatoStoria; /** Si sta leggendo il disco: intanto non si sposta niente. */ corsa: boolean; prova: Prova; dopo: () => void };

type Fatto = { chiave: string; quando: number; operazione: motore.Operazione } | { chiave: string; quando: number; attrezzo: motore.VoceStrumento } | { chiave: string; quando: number; cambio: motore.CambioAvvio };

/** Tutto quello che Orbita ha spostato o tolto: com'è andata, dov'è adesso, e come tornare indietro se si può. */
export function Registro({ registro: { letto, errore, nelCestino, rileggi }, attrezzi, corsa, prova, dopo }: Props) {
  const operazioni = letto?.operazioni ?? [];
  // Un elenco solo, dalla cosa più recente.
  const fatti: Fatto[] = [
    ...operazioni.map(o => ({ chiave: `cestino ${o.numero}`, quando: o.quando, operazione: o })),
    ...(attrezzi.letta?.voci ?? []).map(v => ({ chiave: `strumento ${v.numero}`, quando: v.quando, attrezzo: v })),
    ...(letto?.avvio ?? []).map(c => ({ chiave: `avvio ${c.numero}`, quando: c.quando, cambio: c })),
  ].sort((a, b) => b.quando - a.quando);
  const ultima = fatti[0]?.chiave ?? null;
  // Un elenco a metà, o un «Ancora niente» detto prima di sapere, non si mostra.
  const pronto = letto && (attrezzi.letta || attrezzi.errore);
  const [aperta, setAperta] = useState(ultima);
  const [foglio, setFoglio] = useState<Avvio | null>(null);
  const [guasto, setGuasto] = useState<string | null>(null);
  const riaccendendo = useRef(false);
  const posto = fatti.findIndex(f => f.chiave === aperta);
  // L'ultima si apre da sola: di solito si viene qui per quella.
  useEffect(() => setAperta(ultima), [ultima]);

  if (errore) return <Vuota capo titolo="Il registro non si apre." testo={errore}><button type="button" className="bottone" onClick={rileggi}>Riprova</button></Vuota>;
  const apriCestino = () => {
    setGuasto(null);
    motore.apriCestino().catch(e => setGuasto(String(e)));
  };
  const riaccendi = async (numero: number) => {
    // Un doppio clic chiede una volta sola.
    if (riaccendendo.current) return;
    riaccendendo.current = true;
    setGuasto(null);
    const riuscita = await motore.avvioRiaccendi(numero).then(() => true, e => (setGuasto(String(e)), false));
    // Anche quando non si sa com'è andata, la riga nuova c'è.
    await rileggi();
    riaccendendo.current = false;
    // Il tasto premuto non c'è più: il fuoco va alla riga nuova, che dice com'è andata.
    if (riuscita) requestAnimationFrame(() => document.querySelector<HTMLElement>('main .riga > button')?.focus());
  };
  const cose = (voci: motore.VoceRegistro[]) => voci.map(v => ({ id: v.id, nome: nomeVisibile(v.nome), peso: v.peso }));
  return (
    <>
      <Testata titolo="Registro" sotto={letto && operazioni.length ? (nelCestino ? `${peso(nelCestino)} ancora nel Cestino.` : 'Niente di suo nel Cestino.') : ''}>
        {prova.accesa && <Interruttore prova={prova} />}
        <button type="button" className="bottone" onClick={apriCestino}>Apri il Cestino</button>
      </Testata>
      {letto?.ricominciato && <Striscia testo="Il registro di prima era rovinato: Orbita l’ha messo da parte e ne ha cominciato uno nuovo. Quello che aveva già spostato, se c’è ancora, lo trovi nel Cestino." />}
      {prova.accesa && (nelCestino > 0 || letto?.avvio.some(c => c.riaccendibile)) && <Striscia testo="La modalità prova è accesa: per rimettere a posto, riaccendere o eliminare, spegnila." />}
      {guasto && <p role="alert" className="mx-6 mb-2 text-attento">{guasto}</p>}
      {attrezzi.letta?.ricominciato && <Striscia testo="Il registro di quello che non passa dal Cestino era rovinato: Orbita l’ha messo da parte e ne ha cominciato uno nuovo." />}
      {attrezzi.errore && <Striscia testo={`Non si vede quello che non è passato dal Cestino. ${attrezzi.errore}`} />}
      {pronto && (fatti.length ? (
        <div className="righe flex-1" tabIndex={-1} onKeyDown={frecce}>
          <Lunga
            voci={fatti}
            alta={ALTA}
            aperta={posto >= 0 ? posto : null}
            riga={(f, dove) => {
              const riga = { aperta: f.chiave === aperta, apri: () => setAperta(a => (a === f.chiave ? null : f.chiave)), posto: dove };
              if ('cambio' in f) return <Cambio key={f.chiave} cambio={f.cambio} ferma={prova.accesa} riaccendi={() => void riaccendi(f.cambio.numero)} {...riga} />;
              return 'attrezzo' in f ? <Attrezzo key={f.chiave} voce={f.attrezzo} chiarisce={attrezzi.chiarisce} {...riga} /> : (
                <Operazione
                  key={f.chiave}
                  operazione={f.operazione}
                  {...riga}
                  ferma={corsa || prova.accesa}
                  perche={corsa ? 'Aspetta che l’analisi finisca.' : ''}
                  rimetti={() => setFoglio({ fa: 'rimetti', operazione: f.operazione.numero, voci: cose(siRimette(f.operazione)) })}
                  elimina={() => setFoglio({ fa: 'elimina', operazione: f.operazione.numero, voci: cose(siElimina(f.operazione)) })}
                />
              );
            }}
          />
        </div>
      ) : attrezzi.errore ? <Vuota titolo="Nel Cestino ancora niente" testo="Quello che Orbita ci sposta lo trovi qui, e da qui lo rimetti a posto." />
        : <Vuota titolo="Ancora niente" testo="Qui trovi tutto quello che Orbita toglie. Quello che è nel Cestino, da qui lo rimetti a posto." />)}
      {foglio && <Foglio avvio={foglio} permesso={null} chiudi={toccato => { setFoglio(null); toccato ? dopo() : void rileggi(); }} />}
    </>
  );
}

type Aperta = { aperta: boolean; apri: () => void; posto: Posto };
type PropsRigaDi = Aperta & { nome: string; sotto: string; quando: number; peso: string; children: ReactNode };

/** Una cosa fatta. Si apre, e mostra il resto. */
const RigaDi = ({ nome, sotto, quando: q, peso: p, aperta, apri, posto, children }: PropsRigaDi) => (
  <li {...posto} className="riga pl-6!">
    <button type="button" aria-expanded={aperta} onClick={apri}>
      <Icona nome="avanti" className={`size-4 text-tenue transition-transform motion-reduce:transition-none ${aperta ? 'rotate-90' : ''}`} />
      <span className="grid min-w-0 flex-1 leading-[1.36]">
        <bdi className="truncate">{nome}</bdi>
        <span className="truncate text-[13px] text-tenue">{sotto}</span>
      </span>
      <span className="col-quando w-auto! truncate">{quando(q)}</span>
      <span className="col-peso">{p}</span>
    </button>
    {aperta && <div className="grid basis-full gap-3 pt-1 pr-3 pb-5 pl-[35px]">{children}</div>}
  </li>
);

/** Tolta con lo strumento di chi l'ha fatta: non si rimette a posto, e si dice perché. */
const Attrezzo = ({ voce: v, chiarisce, ...riga }: Aperta & { voce: motore.VoceStrumento; chiarisce: boolean }) => (
  <RigaDi {...riga} nome={nomeVisibile(v.nome)} sotto={comeStaAttrezzo(v, chiarisce)} quando={v.quando} peso={v.peso === null || v.stato === 'rimasta' ? '' : peso(v.peso)}>
    <p className="text-tenue [overflow-wrap:anywhere]">{raccontoDi(v, chiarisce)}</p>
  </RigaDi>
);

/** Una voce all'avvio spenta o riaccesa. Si può riaccendere solo dall'ultimo cambio. */
const Cambio = ({ cambio: c, ferma, riaccendi, ...riga }: Aperta & { cambio: motore.CambioAvvio; ferma: boolean; riaccendi: () => void }) => (
  <RigaDi {...riga} nome={nomeVisibile(c.nome)} sotto={`${c.accesa ? 'Riaccesa' : 'Spenta'} all’avvio${c.nome === c.etichetta ? '' : `: ${nomeVisibile(c.etichetta)}`}`} quando={c.quando} peso="">
    <p className="text-tenue [overflow-wrap:anywhere]">La voce <bdi className="select-text">{nomeVisibile(c.etichetta)}</bdi>. Vale dal prossimo accesso.</p>
    {c.riaccendibile && <div><button type="button" className="bottone" disabled={ferma} onClick={riaccendi}>Riaccendi</button></div>}
  </RigaDi>
);

type PropsOperazione = Aperta & { operazione: motore.Operazione; ferma: boolean; /** Perché i pulsanti sono fermi. */ perche: string; rimetti: () => void; elimina: () => void };

function Operazione({ operazione: o, ferma, perche, rimetti, elimina, ...riga }: PropsOperazione) {
  const [tornano, vanno] = [siRimette(o).length, siElimina(o).length];
  return (
    <RigaDi {...riga} nome={titoloOperazione(o)} sotto={comeSta(o)} quando={o.quando} peso={peso(somma(o.voci.filter(v => v.stato !== 'saltato')))}>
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
    </RigaDi>
  );
}
