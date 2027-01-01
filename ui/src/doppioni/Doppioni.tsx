import { memo, useCallback, useEffect, useId, useMemo, useRef, useState } from 'react';
import type { StatoAnalisi } from '../disco/analisi';
import { Permesso } from '../disco/Permesso';
import { type Riga, Righe } from '../disco/Righe';
import { Striscia } from '../disco/Striscia';
import { data, quanti } from '../disco/testi';
import { superato } from '../download/elenco';
import { Icona } from '../icone';
import { peso } from '../misure';
import * as motore from '../motore';
import { somma } from '../pulizia/elenco';
import { ALTA, Colonne, Fila, frecce, type Posto, type PropsRiga } from '../pulizia/Fila';
import { type Avvio, Foglio } from '../pulizia/Foglio';
import { Lunga } from '../pulizia/Lunga';
import { Avvisi, Azioni, manca, Testata, Vuota } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import { perche, RECUPERA } from '../pulizia/testi';
import { useStretto } from '../stretto';
import { applica, breve, cartelle, type Copia, type Ferma, ferme, type Gruppo, liberabile, type Regola } from './elenco';
import type { StatoDoppioni } from './stato';

type Props = { stato: StatoAnalisi; doppioni: StatoDoppioni; sistema: string | undefined; prova: Prova; /** Dopo l'analisi Orbita ha spostato qualcosa. */ superata?: boolean; alDisco: () => void; /** Qualcosa è andato nel Cestino. */ dopo: () => void; /** Ferma la rilettura del disco: per l'anteprima serve il motore. */ lascia?: () => Promise<unknown> };
/** Una riga dell'elenco: il capo di un gruppo, o una delle sue copie. */
type Voce = { gruppo: Gruppo; copia?: Copia };

const NESSUNO: Gruppo[] = [];
const REGOLE: [Regola['tieni'], string][] = [['vecchia', 'La più vecchia'], ['download', 'Fuori da Download'], ['cartella', 'In una cartella']];
/** Corte: stanno dopo la cartella, in una riga sola. La scheda dice il resto. */
const PERCHE: Record<Ferma, string> = { sincronizzata: 'Sincronizzata: resta dov’è.', ultima: 'Ne deve restare una.' };

/** I file identici, dal gruppo che libera di più. Orbita non spunta niente da sola. */
export function Doppioni({ stato, doppioni, sistema, prova, superata = false, alDisco, dopo, lascia }: Props) {
  const { letto, corsa, errore, scelti, scegli, scegliTutte, deseleziona, cerca, aggiorna, pausa, annulla } = doppioni;
  const [tieni, setTieni] = useState<Regola['tieni']>('vecchia');
  const [cartella, setCartella] = useState('');
  /** I gruppi dove l'ultima regola usata non ha trovato niente da scegliere. */
  const [intatti, setIntatti] = useState(0);
  const [aperta, setAperta] = useState<number | null>(null);
  const [foglio, setFoglio] = useState<Avvio | 'permesso' | null>(null);
  const stretto = useStretto(1000);
  /** L’anteprima non ha trovato quello che c’era in elenco: chiudendo il foglio si aggiorna. */
  const vecchio = useRef(false);
  const etichetta = useId();
  const mac = sistema !== 'windows';

  const gruppi = letto?.gruppi ?? NESSUNO;
  const righe = useMemo<Voce[]>(() => gruppi.flatMap(gruppo => [{ gruppo }, ...gruppo.copie.map(copia => ({ gruppo, copia }))]), [gruppi]);
  const bloccate = useMemo(() => ferme(gruppi, scelti), [gruppi, scelti]);
  const scelte = useMemo(() => gruppi.flatMap(g => g.copie).filter(c => scelti.has(c.id)), [gruppi, scelti]);
  const dove = useMemo(() => cartelle(gruppi), [gruppi]);
  const scelta = dove.includes(cartella) ? cartella : dove[0] ?? '';
  const posto = righe.findIndex(r => r.copia && r.copia.id === aperta);
  const vista = righe[posto];
  const apri = useCallback((id: number) => setAperta(a => (a === id ? null : id)), []);
  // La rilettura del disco tiene il motore: prima si lascia, altrimenti cercare risponde che è occupato.
  const cercaOra = async () => {
    await lascia?.();
    cerca();
  };
  useEffect(() => {
    setAperta(null);
    setIntatti(0);
  }, [letto]);

  const foglietto = foglio === 'permesso' ? <Permesso chiudi={() => setFoglio(null)} />
    : foglio && <Foglio avvio={foglio} permesso={mac ? () => setFoglio('permesso') : null} chiudi={toccato => {
      setFoglio(f => (f === foglio ? null : f));
      if (toccato) dopo();
      if (toccato || vecchio.current) aggiorna();
      vecchio.current = false;
    }} />;

  if (corsa) {
    return (
      <>
        <Testata titolo="Doppioni" />
        <Vuota titolo={corsa.pausa ? 'In pausa.' : 'Cerco i doppioni.'} testo="Orbita confronta i file byte per byte. Non tocca niente.">
          <div className="grid w-[320px] max-w-full justify-items-center gap-3">
            <progress aria-label="Ricerca dei doppioni" className="sottile" {...(corsa.daLeggere ? { max: corsa.daLeggere, value: corsa.letti } : {})} />
            <p className="text-tenue tabular-nums">{corsa.daLeggere ? `Controllati ${peso(corsa.letti)} di ${peso(corsa.daLeggere)}` : 'Guardo quali file hanno lo stesso peso.'}</p>
            <div className="flex gap-2.5">
              <button type="button" className="bottone" onClick={pausa}>{corsa.pausa ? 'Riprendi' : 'Pausa'}</button>
              <button type="button" className="bottone" onClick={annulla}>Annulla</button>
            </div>
          </div>
        </Vuota>
      </>
    );
  }
  const avvisi = letto && (
    <>
      <Avvisi stato={stato} superata={superata} permesso={() => setFoglio('permesso')} />
      {letto.nonViste.length > 0 && <Striscia testo={`Qui Orbita non può guardare: ${letto.nonViste.join(', ')}.`} />}
      {letto.nonLetti > 0 && <Striscia testo={`${letto.nonLetti === 1 ? 'Una cartella o un file non si è lasciato leggere' : `${letto.nonLetti} cartelle o file non si sono lasciati leggere`}: qui può mancare qualcosa.`} />}
    </>
  );
  if (!letto || !gruppi.length) {
    const senza = !letto && !errore && manca({ stato, titolo: 'Doppioni', serve: 'i file identici', errore: null, riprova: cercaOra, alDisco });
    if (senza) return senza;
    return (
      <>
        <Testata titolo="Doppioni" />
        {avvisi}
        {errore ? <Vuota titolo="La ricerca non è riuscita." testo={errore}><button type="button" className="bottone" onClick={cercaOra}>Riprova</button></Vuota>
          : letto === undefined ? <Vuota titolo="Riprendo l’ultima ricerca." testo="" />
          : letto === null ? (
            <Vuota titolo="Cerca i doppioni." testo={`Orbita confronta byte per byte i file da 1 MB in su in Download, Documenti, Scrivania, Immagini, Musica e ${mac ? 'Filmati' : 'Video'}. Non tocca niente.`}>
              <button type="button" className="bottone-primo" onClick={cercaOra}>Cerca i doppioni</button>
            </Vuota>
          ) : (
            <Vuota titolo="Nessun doppione." testo={letto.annullata ? 'La ricerca è stata fermata prima di finire: nella parte controllata non ce ne sono.' : letto.nonViste.length || letto.nonLetti ? 'In quello che Orbita ha potuto guardare non ce ne sono due identici.' : 'Tra i file da 1 MB in su non ce ne sono due identici.'}>
              <button type="button" className="bottone" onClick={cercaOra}>Cerca di nuovo</button>
            </Vuota>
          )}
        {foglietto}
      </>
    );
  }

  const inPiu = gruppi.reduce((s, g) => s + liberabile(g), 0);
  const inGruppi = quanti(gruppi.length, 'gruppo', 'gruppi');
  const usaRegola = () => {
    const r = applica(gruppi, tieni === 'cartella' ? { tieni, cartella: scelta } : { tieni });
    scegliTutte(r.scelte);
    setIntatti(r.intatti);
  };
  const chiedi = () => {
    const elenco = letto.elenco;
    setFoglio({
      fa: 'sposta',
      chiedi: async ids => {
        await lascia?.();
        const a = await motore.doppioniAnteprima(elenco, ids);
        vecchio.current = superato(a);
        return a;
      },
      scelte: scelte.map(c => ({ id: c.id, nome: `${c.nome} (${breve(c.cartella)})`, peso: c.peso })),
      prova: prova.accesa,
      nota: 'Di ogni file resta una copia identica.',
    });
  };
  return (
    <>
      <Testata titolo="Doppioni" sotto={inPiu ? `${peso(inPiu)} di copie in più, in ${inGruppi}.` : `${inGruppi} di file identici.`}>
        <button type="button" className="bottone" onClick={cercaOra}><Icona nome="aggiorna" />Cerca di nuovo</button>
      </Testata>
      <div className="flex flex-none flex-wrap items-center gap-x-3 gap-y-2 px-6 pb-2">
        <span id={etichetta} className="text-tenue">Tieni la copia</span>
        <div role="group" aria-labelledby={etichetta} className="scelte">
          {REGOLE.map(([r, nome]) => <button key={r} type="button" className="px-[13px] whitespace-nowrap" aria-pressed={tieni === r} onClick={() => setTieni(r)}>{nome}</button>)}
        </div>
        {tieni === 'cartella' && (
          <select className="menu" aria-label="Quale cartella tenere" value={scelta} onChange={e => setCartella(e.target.value)}>
            {dove.map(c => <option key={c} value={c}>{breve(c)}</option>)}
          </select>
        )}
        <button type="button" className="bottone" onClick={usaRegola}>Scegli le copie in più</button>
      </div>
      {errore && <Striscia testo={`La ricerca non è riuscita. ${errore}`} />}
      {avvisi}
      {letto.annullata && <Striscia testo="La ricerca è stata fermata: qui ci sono solo i gruppi controllati fino in fondo." />}
      <p role="status" className={intatti ? 'flex-none px-6 pb-2 text-[13px] text-tenue' : 'sr-only'}>
        {intatti ? `${quanti(intatti, 'gruppo resta com’era', 'gruppi restano com’erano')}: lì questa regola non trova niente da scegliere.` : ''}
      </p>
      <div className="tabella">
        <div className="righe" tabIndex={-1} onKeyDown={frecce}>
          <Colonne />
          <Lunga
            voci={righe}
            alta={ALTA}
            aperta={stretto && posto >= 0 ? posto : null}
            riga={(r, qui) => (r.copia ? (
              <RigaCopia key={r.copia.id} voce={r.copia} ferma={bloccate.get(r.copia.id)} scelta={scelti.has(r.copia.id)} aperta={r.copia.id === aperta} spunta={scegli} apri={apri} {...qui}>
                {stretto && r.copia.id === aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-11"><Scheda gruppo={r.gruppo} copia={r.copia} dentro /></div>}
              </RigaCopia>
            ) : <Capo key={`g${r.gruppo.copie[0]!.id}`} gruppo={r.gruppo} {...qui} />)}
          />
        </div>
        {!stretto && (
          <aside tabIndex={0} aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto border-l border-riga px-[22px] py-1 focus-visible:-outline-offset-2">
            {vista?.copia ? <Scheda gruppo={vista.gruppo} copia={vista.copia} />
              : <p className="text-tenue">Niente è già spuntato. Scegli le copie una per una, o con «Scegli le copie in più». Aprine una per vedere dove sono le altre.</p>}
          </aside>
        )}
        <Azioni scelte={{ quante: scelte.length, peso: somma(scelte) }} deseleziona={deseleziona} prova={prova} vai={chiedi} />
      </div>
      {foglietto}
    </>
  );
}

const RigaCopia = memo(({ ferma, ...p }: PropsRiga<Copia> & { ferma?: Ferma }) => (
  <Fila {...p} detto={`${p.voce.nome} in ${breve(p.voce.cartella)}`} ferma={!!ferma} sotto={<><bdi>{breve(p.voce.cartella)}</bdi>{ferma && `. ${PERCHE[ferma]}`}</>} />
));

/** Il capo di un gruppo: alto come una riga, così l'elenco lungo sa quali si vedono. */
const Capo = ({ gruppo: g, ...posto }: Posto & { gruppo: Gruppo }) => (
  <li {...posto} className={`flex items-end px-6 pb-1.5 ${posto['data-riga'] ? 'border-t border-riga' : ''}`} style={{ height: ALTA }}>
    <h2 className="flex min-w-0 flex-1 items-baseline gap-2.5">
      <bdi className="truncate font-medium">{g.copie[0]!.nome}</bdi>
      <span className="flex-none text-[13px] text-tenue tabular-nums">{g.copie.length} copie da {peso(g.peso)}</span>
    </h2>
  </li>
);

const Scheda = ({ gruppo: g, copia: c, dentro }: { gruppo: Gruppo; copia: Copia; dentro?: boolean }) => {
  const altre = g.copie.filter(x => x.id !== c.id);
  const righe: Riga[] = [
    ['Cos’è', `Una di ${g.copie.length} copie identiche byte per byte.`],
    ['Modificata', c.modificata ? data(c.modificata) : 'Non si sa'],
    ['Dove si trova', c.via],
    [altre.length === 1 ? 'L’altra copia' : 'Le altre copie', altre.map(x => <bdi key={x.id} className="block">{x.via}</bdi>)],
    ...(c.condivide ? [['Spazio', 'Lo condivide con un’altra copia: toglierla da sola non ne libera.'] as Riga] : []),
    ...(c.sincronizzata ? [['Perché resta', perche({ perche: 'sincronizzato' })] as Riga] : [['Se la togli', 'Resta un’altra copia identica.'] as Riga, RECUPERA]),
  ];
  return (
    <div className="grid gap-2.5">
      {!dentro && <div>
        <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{c.nome}</bdi></h3>
        <p className="text-tenue tabular-nums">{peso(c.peso)}</p>
      </div>}
      <Righe stretta={!dentro} righe={righe} />
    </div>
  );
};
