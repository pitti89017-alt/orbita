import { memo, useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import type { StatoAnalisi } from '../disco/analisi';
import { Permesso } from '../disco/Permesso';
import { quanti } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import { useStretto } from '../stretto';
import * as motore from '../motore';
import type { RigaStrumento } from '../motore';
import { Foglio as FoglioStrumento } from '../strumenti/Foglio';
import { cercaRighe, inRighe, mute } from '../strumenti/righe';
import { Scheda } from '../strumenti/Scheda';
import { Sezione } from '../strumenti/Sezione';
import type { StatoStrumenti } from '../strumenti/stato';
import { aGruppi, cerca, daTogliere, quantiScelti, somma, type Voce } from './elenco';
import { ALTA, Colonne, Fila, frecce, type PropsRiga } from './Fila';
import { type Avvio, Foglio } from './Foglio';
import { Lunga } from './Lunga';
import { Avvisi, Azioni, Cerca, manca, Testata, Vuota } from './Pagina';
import type { Prova } from './prova';
import { SchedaVoce } from './SchedaVoce';
import type { StatoPulizia } from './stato';
import { consiglio, LIVELLI } from './testi';

type Props = { stato: StatoAnalisi; pulizia: StatoPulizia; /** Quello che non passa dal Cestino. */ strumenti: StatoStrumenti; prova: Prova; /** Dopo l'analisi Orbita ha spostato qualcosa. */ superata: boolean; alDisco: () => void; /** Da chiamare quando qualcosa si è mosso. */ dopo: () => void };

/** Cosa si può togliere, e cosa conviene. I consigliati che si ricreano da soli si scelgono anche tutti insieme; il resto solo uno per uno. */
export function Pulizia({ stato, pulizia, strumenti, prova, superata, alDisco, dopo }: Props) {
  const { letto, errore, conviene, scelti, scegli, scegliInsieme, deseleziona, riprova } = pulizia;
  const [cercato, setCercato] = useState('');
  const [aperta, setAperta] = useState<number | null>(null);
  /** Come `aperta`, ma tra le righe degli strumenti. Insieme non lo sono mai. */
  const [attrezzo, setAttrezzo] = useState<number | null>(null);
  const [foglio, setFoglio] = useState<Avvio | 'permesso' | null>(null);
  const [togliere, setTogliere] = useState<{ riga: RigaStrumento; lettura: number } | null>(null);
  // Sotto questa larghezza la scheda non sta a fianco: si apre dentro la riga.
  const stretto = useStretto(1000);
  const campo = useRef<HTMLInputElement>(null);

  // Con migliaia di voci scrivere resta fluido: l'elenco si aggiorna un attimo dopo.
  const q = useDeferredValue(cercato);
  const mostrate = useMemo(() => cerca(letto?.voci ?? [], q), [letto, q]);
  const gruppi = useMemo(() => aGruppi(mostrate), [mostrate]);
  const scelte = useMemo(() => letto?.voci.filter(v => scelti.has(v.id)) ?? [], [letto, scelti]);
  const vista = aperta === null ? undefined : pulizia.trova.get(aperta);
  const apri = useCallback((id: number) => { setAttrezzo(null); setAperta(a => (a === id ? null : id)); }, []);
  const apriAttrezzo = useCallback((id: number) => { setAperta(null); setAttrezzo(a => (a === id ? null : id)); }, []);
  useEffect(() => setAperta(null), [letto]);

  const { letti } = strumenti;
  const righe = useMemo(() => inRighe(letti), [letti]);
  const righeMostrate = useMemo(() => cercaRighe(righe, q), [righe, q]);
  const muti = useMemo(() => mute(letti), [letti]);
  const vistoAttrezzo = righe.find(r => r.id === attrezzo);
  /** L'elenco si rilegge perché lo ha chiesto un tasto che può sparire. */
  const chiesto = useRef(false);
  useEffect(() => {
    setAttrezzo(null);
    // Il tasto non c'è più: si riparte dal titolo.
    if (chiesto.current && document.activeElement === document.body) document.querySelector<HTMLElement>('main h1')?.focus();
    chiesto.current = false;
  }, [letti]);
  const togli = (riga: RigaStrumento) => letti && setTogliere({ riga, lettura: letti.lettura });
  const rileggi = () => {
    chiesto.current = true;
    void strumenti.rileggi();
  };
  const chiudi = (usata: boolean) => {
    setTogliere(null);
    if (!usata) return;
    rileggi();
    void stato.rileggi();
  };
  const finita = () => {
    void strumenti.rileggi();
    void stato.rileggi();
  };

  // Quello che conviene togliere può essere tutto più sotto, dove il Cestino non c'entra.
  const altrove = righe.some(r => r.toglie && r.consiglio === 'togli');
  const altro = manca({ stato, titolo: 'Pulizia', serve: 'cosa si può togliere', errore, riprova, alDisco });
  if (altro) return altro;
  const gruppo = (quale: 'verde' | 'giallo', titolo: string, sotto: string) => {
    const voci = quale === 'verde' ? gruppi.verdi : gruppi.gialli;
    if (!voci.length) return null;
    // Insieme si scelgono solo i verdi che conviene togliere: se non ce ne sono, la casella non c'è.
    const consigliati = quale === 'verde' ? daTogliere(voci) : [];
    const insieme = consigliati.length ? consigliati : null;
    const posto = voci.findIndex(v => v.id === aperta);
    return (
      <section aria-label={titolo} className="mt-[18px] first-of-type:mt-0">
        <div className="gruppo">
          {insieme && <Tutti stato={quantiScelti(insieme, scelti)} cambia={si => scegliInsieme(voci, si)} />}
          <h2 className={insieme ? '' : 'pl-2.5'}><Icona nome={LIVELLI[quale].icona} className={`size-[18px] ${LIVELLI[quale].colore}`} />{titolo}</h2>
          <p className="min-[560px]:truncate">{sotto}</p>
          <span className={`tabular-nums ${quale === 'verde' ? 'text-luce-testo' : ''}`}>{peso(somma(voci))}</span>
        </div>
        <Lunga
          voci={voci}
          alta={ALTA}
          aperta={stretto && posto >= 0 ? posto : null}
          riga={(v, dove) => (
            <Riga key={v.id} voce={v} scelta={scelti.has(v.id)} aperta={v.id === aperta} spunta={scegli} apri={apri} {...dove}>
              {stretto && v.id === aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-11"><SchedaVoce voce={v} dentro /></div>}
            </Riga>
          )}
        />
      </section>
    );
  };

  return (
    <>
      <Testata titolo="Pulizia" sotto={!letto ? '' : conviene ? `Conviene togliere ${peso(conviene)}.` : strumenti.prima ? '' : `Niente che convenga ${altrove ? 'spostare nel Cestino' : 'togliere'}.`}>
        {(!!letto?.voci.length || righe.length > 0) && <Cerca ref={campo} testo={cercato} scrivi={setCercato} />}
      </Testata>
      {letto && <Avvisi stato={stato} incompleta={letto.incompleta} superata={superata} permesso={() => setFoglio('permesso')} />}
      <p role="status" className="sr-only">{!letto ? 'Preparo l’elenco' : q ? quanti(mostrate.length + righeMostrate.length, 'risultato', 'risultati') : ''}</p>
      {letto && !letto.voci.length && !righe.length && !muti.length && !strumenti.prima ? <Vuota titolo="Qui non c’è niente da togliere" testo="Quando ci sarà qualcosa, lo troverai in questa lista." /> : letto && (
        <div className="tabella">
          <div className="righe" tabIndex={-1} onKeyDown={frecce}>
            <Colonne chi />
            {mostrate.length || righeMostrate.length || !q ? (
              <>
                {gruppo('verde', 'Si ricreano da soli', 'Le app li rifanno quando servono.')}
                {gruppo('giallo', 'Da controllare', 'Si scelgono uno per uno.')}
                <Sezione righe={righeMostrate} mute={q ? [] : muti} legge={strumenti.legge} prima={!q && strumenti.prima} sistema={stato.situazione?.sistema ?? ''} aperta={attrezzo} apri={apriAttrezzo} stretto={stretto} togli={togli} riprova={rileggi} />
              </>
            ) : (
              <Vuota titolo="Nessun risultato" testo={`Nell’elenco non c’è niente con “${q}”.`}>
                <button type="button" className="bottone" onClick={() => { setCercato(''); campo.current?.focus(); }}>Cancella la ricerca</button>
              </Vuota>
            )}
          </div>
          {!stretto && (
            <aside tabIndex={0} aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto focus-visible:-outline-offset-2 border-l border-riga px-[22px] py-1">
              {vista ? <SchedaVoce voce={vista} /> : vistoAttrezzo ? <Scheda key={vistoAttrezzo.id} riga={vistoAttrezzo} ferma={strumenti.legge} togli={togli} /> : <p className="text-tenue">Scegli una voce per vedere cos’è, chi l’ha creata e cosa succede se la togli.</p>}
            </aside>
          )}
          <Azioni scelte={{ quante: scelte.length, peso: somma(scelte) }} deseleziona={deseleziona} prova={prova} vai={() => setFoglio({ fa: 'sposta', chiedi: ids => motore.anteprima(letto.analisi, ids), scelte, prova: prova.accesa })} />
        </div>
      )}
      {foglio && foglio !== 'permesso' && <Foglio avvio={foglio} permesso={stato.situazione?.sistema === 'macos' ? () => setFoglio('permesso') : null} chiudi={toccato => { setFoglio(f => (f === foglio ? null : f)); if (toccato) dopo(); }} />}
      {togliere && <FoglioStrumento {...togliere} prova={prova.accesa} chiudi={chiudi} finita={finita} />}
      {foglio === 'permesso' && <Permesso chiudi={() => setFoglio(null)} />}
    </>
  );
}

/** Sotto il nome c'è il consiglio, in due parole. */
const Riga = memo(function Riga(p: PropsRiga<Voce>) {
  const c = consiglio(p.voce);
  return <Fila {...p} sotto={<><span className={c.scritta}>{c.verbo}</span>{c.corto && `: ${c.corto}`}</>} />;
});

/** La casella di un gruppo intero. Ce l'ha solo quello che si ricrea da solo. */
function Tutti({ stato, cambia }: { stato: 'nessuno' | 'alcuni' | 'tutti'; cambia: (si: boolean) => void }) {
  return (
    <label className="casella">
      <input type="checkbox" aria-label="Seleziona quelli da togliere che si ricreano da soli" checked={stato === 'tutti'} ref={c => void (c && (c.indeterminate = stato === 'alcuni'))} onChange={e => cambia(e.target.checked)} />
    </label>
  );
}
