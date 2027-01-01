import { memo, useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import { Permesso } from '../disco/Permesso';
import { type Riga, Righe } from '../disco/Righe';
import { Striscia } from '../disco/Striscia';
import { data, quanti } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import * as motore from '../motore';
import { somma } from '../pulizia/elenco';
import { ALTA, Colonne, Fila, frecce, type PropsRiga } from '../pulizia/Fila';
import { type Avvio, Foglio } from '../pulizia/Foglio';
import { Livello } from '../pulizia/Livello';
import { Lunga } from '../pulizia/Lunga';
import { Azioni, Cerca, Testata, Vuota } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import { perche, RECUPERA } from '../pulizia/testi';
import { useStretto } from '../stretto';
import { COSE, type Filtro, filtra, presenti, sotto, superato, type Voce } from './elenco';
import type { StatoDownload } from './stato';

type Props = { download: StatoDownload; sistema: string | undefined; prova: Prova; /** Qualcosa è andato nel Cestino. */ dopo: () => void; /** Ferma la rilettura del disco: per l'anteprima serve il motore. */ lascia?: () => Promise<unknown> };

/** Quello che c'è nella cartella Download, dal più pesante. Orbita non spunta niente da sola. */
export function Download({ download, sistema, prova, dopo, lascia }: Props) {
  const { letto, errore, scelti, scegli, deseleziona, rileggi } = download;
  const [cercato, setCercato] = useState('');
  const [filtro, setFiltro] = useState<Filtro>('tutti');
  const [vecchi, setVecchi] = useState(false);
  const [aperta, setAperta] = useState<number | null>(null);
  const [foglio, setFoglio] = useState<Avvio | 'permesso' | null>(null);
  const stretto = useStretto(1000);
  /** L’anteprima non ha trovato quello che c’era in elenco: chiudendo il foglio si rilegge. */
  const vecchio = useRef(false);
  const campo = useRef<HTMLInputElement>(null);
  const mac = sistema !== 'windows';

  const q = useDeferredValue(cercato);
  const voci = useMemo(() => filtra(letto?.voci ?? [], filtro, vecchi, q, Date.now() / 1000), [letto, filtro, vecchi, q]);
  const tipi = useMemo(() => presenti(letto?.voci ?? []), [letto]);
  const scelte = useMemo(() => letto?.voci.filter(v => scelti.has(v.id)) ?? [], [letto, scelti]);
  const vista = aperta === null ? undefined : letto?.voci[aperta];
  const apri = useCallback((id: number) => setAperta(a => (a === id ? null : id)), []);
  // Un elenco nuovo numera da capo: la riga aperta e il filtro di un tipo che non c'è più non valgono.
  useEffect(() => {
    setAperta(null);
    setFiltro(f => (presenti(letto?.voci ?? []).some(([t]) => t === f) ? f : 'tutti'));
  }, [letto]);

  const foglietto = foglio === 'permesso' ? <Permesso chiudi={() => setFoglio(null)} />
    : foglio && <Foglio avvio={foglio} permesso={mac ? () => setFoglio('permesso') : null} chiudi={toccato => {
      setFoglio(f => (f === foglio ? null : f));
      if (toccato) dopo();
      if (toccato || vecchio.current) rileggi();
      vecchio.current = false;
    }} />;

  if (errore || !letto || letto.negato || !letto.voci.length) {
    return (
      <>
        <Testata titolo="Download" />
        {errore ? <Vuota titolo="L’elenco non è riuscito." testo={errore}><button type="button" className="bottone" onClick={rileggi}>Riprova</button></Vuota>
          : !letto ? <Vuota titolo="Leggo la cartella Download." testo=""><progress aria-label="Elenco in preparazione" className="sottile" /></Vuota>
          : letto.negato ? (
            <Vuota titolo="Orbita non può leggere la cartella Download." testo="Il sistema non le dà il permesso.">
              <div className="flex justify-center gap-2.5">
                {mac && <button type="button" className="bottone" onClick={() => setFoglio('permesso')}>Come dare il permesso</button>}
                <button type="button" className="bottone" onClick={rileggi}>Riprova</button>
              </div>
            </Vuota>
          ) : <Vuota titolo="La cartella Download è vuota." testo="Quello che scarichi compare qui."><button type="button" className="bottone" onClick={rileggi}>Rileggi</button></Vuota>}
        {foglietto}
      </>
    );
  }

  const posto = voci.findIndex(v => v.id === aperta);
  const chiedi = () => {
    const elenco = letto.elenco;
    setFoglio({
      fa: 'sposta',
      chiedi: async ids => {
        await lascia?.();
        const a = await motore.downloadAnteprima(elenco, ids);
        vecchio.current = superato(a);
        return a;
      },
      scelte,
      prova: prova.accesa,
    });
  };
  const azzera = () => {
    setCercato('');
    setFiltro('tutti');
    setVecchi(false);
    campo.current?.focus();
  };
  return (
    <>
      <Testata titolo="Download" sotto={`${peso(somma(letto.voci))} in ${quanti(letto.voci.length, 'elemento', 'elementi')}.`}>
        <Cerca ref={campo} testo={cercato} scrivi={setCercato} />
      </Testata>
      <div className="flex flex-none flex-wrap items-center gap-x-4 gap-y-2 px-6 pb-2">
        <div role="group" aria-label="Che tipo di file" className="scelte">
          {tipi.map(([f, nome]) => <button key={f} type="button" className="px-[13px] whitespace-nowrap" aria-pressed={filtro === f} onClick={() => setFiltro(f)}>{nome}</button>)}
        </div>
        <button type="button" role="switch" aria-checked={vecchi} onClick={() => setVecchi(v => !v)} className="interruttore"><i />Più vecchi di 30 giorni</button>
        <button type="button" className="bottone ml-auto" onClick={rileggi}><Icona nome="aggiorna" />Rileggi</button>
      </div>
      {letto.incompleto && <Striscia testo="Qualcosa non si è potuto leggere: nell’elenco può mancare qualcosa." />}
      <p role="status" className="sr-only">{q || vecchi || filtro !== 'tutti' ? quanti(voci.length, 'risultato', 'risultati') : ''}</p>
      <div className="tabella">
        <div className="righe" tabIndex={-1} onKeyDown={frecce}>
          <Colonne quando="Data" />
          {voci.length ? (
            <Lunga
              voci={voci}
              alta={ALTA}
              aperta={stretto && posto >= 0 ? posto : null}
              riga={(v, dove) => (
                <RigaDownload key={v.id} voce={v} scelta={scelti.has(v.id)} aperta={v.id === aperta} spunta={scegli} apri={apri} {...dove}>
                  {stretto && v.id === aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-11"><Scheda voce={v} dentro /></div>}
                </RigaDownload>
              )}
            />
          ) : (
            <Vuota titolo="Nessun risultato" testo={q ? `Tra questi download non c’è niente con “${q}”.` : 'Nessun download con questi filtri.'}>
              <button type="button" className="bottone" onClick={azzera}>Mostra tutto</button>
            </Vuota>
          )}
        </div>
        {!stretto && (
          <aside tabIndex={0} aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto border-l border-riga px-[22px] py-1 focus-visible:-outline-offset-2">
            {vista ? <Scheda voce={vista} /> : <p className="text-tenue">Sono file tuoi: Orbita non ne spunta nessuno da sola. Scegline uno per vedere cos’è e da dove viene.</p>}
          </aside>
        )}
        <Azioni scelte={{ quante: scelte.length, peso: somma(scelte) }} deseleziona={deseleziona} prova={prova} vai={chiedi} />
      </div>
      {foglietto}
    </>
  );
}

const RigaDownload = memo((p: PropsRiga<Voce>) => <Fila {...p} ferma={!!p.voce.fermo} sotto={<bdi>{sotto(p.voce)}</bdi>} />);

const Scheda = ({ voce: v, dentro }: { voce: Voce; dentro?: boolean }) => {
  const righe: Riga[] = [
    ['Cos’è', v.installerDi ? `Sembra un installer di ${v.installerDi}. L’app c’è già, forse in un’altra versione.` : COSE[v.tipo]],
    ['Ultima data', v.arrivato ? data(v.arrivato) : 'Non si sa'],
    ['Da dove viene', v.sito ?? 'Il sistema non lo dice'],
    ...(v.haUnaCopia ? [['Copie', 'C’è un file identico da un’altra parte: lo trovi in Doppioni.'] as Riga] : []),
    ...(v.fermo ? [['Perché resta', perche(v.fermo)] as Riga] : [['Se lo togli', 'Non si ricrea: se non ne hai una copia altrove, quando lo elimini per sempre lo perdi.'] as Riga, RECUPERA]),
    ['Dove si trova', v.via],
  ];
  return (
    <div className="grid gap-2.5">
      {!dentro && <div>
        <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{v.nome}</bdi></h3>
        <p className="text-tenue tabular-nums">{v.parziale && 'almeno '}{peso(v.peso)}</p>
      </div>}
      {!v.fermo && <Livello quale="rosso" />}
      <Righe stretta={!dentro} righe={righe} />
    </div>
  );
};
