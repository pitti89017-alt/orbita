import { type KeyboardEvent, type ReactNode, useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import type { StatoAnalisi } from '../disco/analisi';
import { Permesso } from '../disco/Permesso';
import { Striscia } from '../disco/Striscia';
import { mancaPermesso, quanti } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import { useStretto } from '../stretto';
import { Anteprima } from './Anteprima';
import { aGruppi, cerca, daTogliere, quantiScelti, somma } from './elenco';
import { Lunga } from './Lunga';
import type { StatoPulizia } from './stato';
import { ALTA, Riga } from './Riga';
import { SchedaVoce } from './SchedaVoce';
import { avvisoElenco, LIVELLI } from './testi';

type Props = { stato: StatoAnalisi; pulizia: StatoPulizia; alDisco: () => void };

/** Cosa si può togliere, e cosa conviene. I consigliati che si ricreano da soli si scelgono anche tutti insieme; il resto solo uno per uno. */
export function Pulizia({ stato, pulizia, alDisco }: Props) {
  const { situazione: s, corsa, analizza } = stato;
  const { letto, errore, conviene, scelti, scegli, scegliInsieme, deseleziona, riprova } = pulizia;
  const [cercato, setCercato] = useState('');
  const [aperta, setAperta] = useState<number | null>(null);
  const [anteprima, setAnteprima] = useState(false);
  const [permesso, setPermesso] = useState(false);
  // Sotto questa larghezza la scheda non sta a fianco: si apre dentro la riga.
  const stretto = useStretto(1000);
  const campo = useRef<HTMLInputElement>(null);
  const analisi = corsa ? null : s?.analisi ?? null;

  // Con migliaia di voci scrivere resta fluido: l'elenco si aggiorna un attimo dopo.
  const q = useDeferredValue(cercato);
  const mostrate = useMemo(() => cerca(letto?.voci ?? [], q), [letto, q]);
  const gruppi = useMemo(() => aGruppi(mostrate), [mostrate]);
  const scelte = useMemo(() => letto?.voci.filter(v => scelti.has(v.id)) ?? [], [letto, scelti]);
  const vista = aperta === null ? undefined : pulizia.trova.get(aperta);
  const apri = useCallback((id: number) => setAperta(a => (a === id ? null : id)), []);
  useEffect(() => setAperta(null), [letto]);

  if (corsa) return <Vuota capo titolo="Analisi in corso." testo="Questa lista si riempie quando l’analisi è finita."><button type="button" className="bottone" onClick={alDisco}>Guarda l’analisi</button></Vuota>;
  if (!s) return <Vuota capo titolo="Pulizia" testo={stato.esito ? 'Orbita non riesce a misurare il disco.' : ''}>{stato.esito && <button type="button" className="bottone" onClick={stato.rileggi}>Riprova</button>}</Vuota>;
  if (!analisi) return <Vuota capo titolo="Prima serve un’analisi." testo="Orbita legge nomi e dimensioni dei file, poi mostra qui cosa si può togliere."><button type="button" className="bottone-primo" onClick={analizza}>Analizza il disco</button></Vuota>;
  if (errore) return <Vuota capo titolo="L’elenco non è riuscito." testo={errore}><button type="button" className="bottone" onClick={riprova}>Riprova</button></Vuota>;

  const vecchia = letto && avvisoElenco(analisi, letto.incompleta);
  const manca = mancaPermesso(analisi.letteMale, s.sistema);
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
      <header className="flex min-h-[66px] flex-none items-center gap-2.5 px-6 pt-3.5 pb-2 pr-[18px] max-[559px]:flex-wrap">
        <h1 tabIndex={-1} className="min-w-0 flex-1 text-[28px] leading-[1.15] font-[450] tracking-[-0.035em] outline-none max-[999px]:text-[23px] max-[559px]:basis-full">
          Pulizia. {letto && <span className="text-tenue">{conviene ? `Conviene togliere ${peso(conviene)}.` : 'Niente che convenga togliere.'}</span>}
        </h1>
        {!!letto?.voci.length && (
          <label className="cerca">
            <Icona nome="cerca" />
            <input ref={campo} type="search" placeholder="Cerca" aria-label="Cerca nell’elenco" spellCheck={false} value={cercato} onChange={e => setCercato(e.target.value)} onKeyDown={e => e.key === 'Escape' && setCercato('')} />
          </label>
        )}
      </header>
      {vecchia && <Striscia testo={vecchia}><button type="button" className="bottone" onClick={analizza}><Icona nome="aggiorna" />Analizza di nuovo</button></Striscia>}
      {manca && letto && <Striscia testo="macOS non ha lasciato leggere alcune cartelle protette: qui può mancare qualcosa."><button type="button" className="bottone" onClick={() => setPermesso(true)}>Come dare il permesso</button></Striscia>}
      <p role="status" className="sr-only">{!letto ? 'Preparo l’elenco' : q ? quanti(mostrate.length, 'risultato', 'risultati') : ''}</p>
      {letto && !letto.voci.length ? <Vuota titolo="Qui non c’è niente da togliere" testo="Quando ci sarà qualcosa, lo troverai in questa lista." /> : letto && (
        <div className="tabella">
          <div className="righe" tabIndex={-1} onKeyDown={frecce}>
            <div className="colonne" aria-hidden="true"><span className="flex-1 pl-[44px]">Nome</span><span className="col-chi">Creato da</span><span className="col-quando">Modificato</span><span className="col-peso">Dimensione</span></div>
            {mostrate.length ? (
              <>
                {gruppo('verde', 'Si ricreano da soli', 'Le app li rifanno quando servono.')}
                {gruppo('giallo', 'Da controllare', 'Si scelgono uno per uno.')}
              </>
            ) : (
              <Vuota titolo="Nessun risultato" testo={`Nell’elenco non c’è niente con “${q}”.`}>
                <button type="button" className="bottone" onClick={() => { setCercato(''); campo.current?.focus(); }}>Cancella la ricerca</button>
              </Vuota>
            )}
          </div>
          {!stretto && (
            <aside aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto border-l border-riga px-[22px] py-1">
              {vista ? <SchedaVoce voce={vista} /> : <p className="text-tenue">Scegli una voce per vedere cos’è, chi l’ha creata e cosa succede se la togli.</p>}
            </aside>
          )}
          <div className="azioni">
            <p role="status" className="flex-1">{scelte.length ? <><b>{peso(somma(scelte))}</b> in {quanti(scelte.length, 'elemento', 'elementi')}</> : <span className="text-tenue">Nessun elemento selezionato</span>}</p>
            {scelte.length > 0 && <button type="button" className="bottone" onClick={deseleziona}>Deseleziona</button>}
            <button type="button" className="bottone-primo" disabled={!scelte.length} onClick={() => setAnteprima(true)}>Guarda l’anteprima</button>
          </div>
        </div>
      )}
      {anteprima && letto && <Anteprima analisi={letto.analisi} scelte={scelte} chiudi={() => setAnteprima(false)} />}
      {permesso && <Permesso chiudi={() => setPermesso(false)} />}
    </>
  );
}

/** La casella di un gruppo intero. Ce l'ha solo quello che si ricrea da solo. */
function Tutti({ stato, cambia }: { stato: 'nessuno' | 'alcuni' | 'tutti'; cambia: (si: boolean) => void }) {
  return (
    <label className="casella">
      <input type="checkbox" aria-label="Seleziona quelli da togliere che si ricreano da soli" checked={stato === 'tutti'} ref={c => void (c && (c.indeterminate = stato === 'alcuni'))} onChange={e => cambia(e.target.checked)} />
    </label>
  );
}

/** Una pagina senza elenco. `capo`: il titolo è quello della pagina. */
const Vuota = ({ capo, titolo, testo, children }: { capo?: boolean; titolo: string; testo: string; children?: ReactNode }) => {
  const Titolo = capo ? 'h1' : 'h2';
  return (
    <div className="m-auto grid max-w-[420px] justify-items-center gap-2.5 px-5 py-8 text-center">
      <Titolo tabIndex={capo ? -1 : undefined} className="text-[28px] leading-[1.15] font-[450] tracking-[-0.035em] outline-none">{titolo}</Titolo>
      {testo && <p className="text-tenue [overflow-wrap:anywhere]">{testo}</p>}
      {children && <div className="mt-2.5">{children}</div>}
    </div>
  );
};

/** Su e giù passano alla riga vicina, restando sulla casella o sul nome. */
function frecce(e: KeyboardEvent<HTMLElement>) {
  const passo = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  const qui = e.target as HTMLElement;
  const riga = qui.closest('li');
  if (!passo || !riga) return;
  e.preventDefault();
  const tutte = [...e.currentTarget.querySelectorAll('li')];
  tutte[tutte.indexOf(riga) + passo]?.querySelector<HTMLElement>(qui.matches('input') ? 'input' : 'button')?.focus();
}
