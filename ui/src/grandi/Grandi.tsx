import { memo, useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import type { StatoAnalisi } from '../disco/analisi';
import { Permesso } from '../disco/Permesso';
import { type Riga, Righe } from '../disco/Righe';
import { data, quanti } from '../disco/testi';
import { peso } from '../misure';
import * as motore from '../motore';
import { somma } from '../pulizia/elenco';
import { ALTA, Colonne, Fila, frecce, type PropsRiga } from '../pulizia/Fila';
import { type Avvio, Foglio } from '../pulizia/Foglio';
import { Livello } from '../pulizia/Livello';
import { Lunga } from '../pulizia/Lunga';
import { Avvisi, Azioni, Cerca, manca, Testata, Vuota } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import { RECUPERA } from '../pulizia/testi';
import { useStretto } from '../stretto';
import { type Filtro, filtra, sincronizzati, type Voce } from './elenco';
import type { StatoGrandi } from './stato';

const FILTRI: [Filtro, string][] = [['tutti', 'Tutti'], ['video', 'Video'], ['archivio', 'Archivi']];
const COSE = { video: 'Un video', archivio: 'Un archivio o un’immagine disco' };

type Props = { stato: StatoAnalisi; grandi: StatoGrandi; prova: Prova; superata: boolean; alDisco: () => void; dopo: () => void };

/** I file più pesanti dell'utente. Orbita non sa se servono: si scelgono uno per uno. */
export function Grandi({ stato, grandi, prova, superata, alDisco, dopo }: Props) {
  const { letto, errore, scelti, scegli, deseleziona, riprova, trova } = grandi;
  const [cercato, setCercato] = useState('');
  const [filtro, setFiltro] = useState<Filtro>('tutti');
  const [aperta, setAperta] = useState<number | null>(null);
  const [foglio, setFoglio] = useState<Avvio | 'permesso' | null>(null);
  const stretto = useStretto(1000);
  const campo = useRef<HTMLInputElement>(null);

  const q = useDeferredValue(cercato);
  const voci = useMemo(() => filtra(letto?.voci ?? [], filtro, q), [letto, filtro, q]);
  const scelte = useMemo(() => letto?.voci.filter(v => scelti.has(v.id)) ?? [], [letto, scelti]);
  const vista = aperta === null ? undefined : trova.get(aperta);
  const apri = useCallback((id: number) => setAperta(a => (a === id ? null : id)), []);
  useEffect(() => setAperta(null), [letto]);

  const altro = manca({ stato, titolo: 'File grandi', serve: 'i tuoi file più pesanti', errore, riprova, alDisco });
  if (altro) return altro;
  const nota = letto && sincronizzati(letto.sincronizzati);
  const posto = voci.findIndex(v => v.id === aperta);
  const chiedi = () => setFoglio({ fa: 'sposta', chiedi: ids => motore.anteprima(letto!.analisi, ids), scelte, prova: prova.accesa });
  return (
    <>
      <Testata titolo="File grandi" sotto={letto ? (letto.voci.length ? `${peso(somma(letto.voci))} in ${quanti(letto.voci.length, 'file', 'file')}.` : 'Niente sopra i 100 MB.') : ''}>
        {!!letto?.voci.length && (
          <>
            <div role="group" aria-label="Che tipo di file" className="scelte">
              {FILTRI.map(([f, nome]) => <button key={f} type="button" className="px-[13px] whitespace-nowrap" aria-pressed={filtro === f} onClick={() => setFiltro(f)}>{nome}</button>)}
            </div>
            <Cerca ref={campo} testo={cercato} scrivi={setCercato} />
          </>
        )}
      </Testata>
      {letto && <Avvisi stato={stato} superata={superata} permesso={() => setFoglio('permesso')} />}
      <p role="status" className="sr-only">{!letto ? 'Preparo l’elenco' : q || filtro !== 'tutti' ? quanti(voci.length, 'risultato', 'risultati') : ''}</p>
      {letto && !letto.voci.length ? <Vuota titolo="Nessun file grande" testo={['Nella tua cartella non ci sono file da 100 MB in su.', nota].filter(Boolean).join(' ')} /> : letto && (
        <div className="tabella">
          <div className="righe" tabIndex={-1} onKeyDown={frecce}>
            <Colonne />
            {voci.length ? (
              <Lunga
                voci={voci}
                alta={ALTA}
                aperta={stretto && posto >= 0 ? posto : null}
                riga={(v, dove) => (
                  <RigaGrande key={v.id} voce={v} scelta={scelti.has(v.id)} aperta={v.id === aperta} spunta={scegli} apri={apri} {...dove}>
                    {stretto && v.id === aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-11"><Scheda voce={v} dentro /></div>}
                  </RigaGrande>
                )}
              />
            ) : (
              <Vuota titolo="Nessun risultato" testo={q ? `Tra questi file non c’è niente con “${q}”.` : 'Tra i file grandi non ce n’è nessuno di questo tipo.'}>
                <button type="button" className="bottone" onClick={() => { setCercato(''); setFiltro('tutti'); campo.current?.focus(); }}>Mostra tutti</button>
              </Vuota>
            )}
            {nota && voci.length > 0 && <p className="max-w-[68ch] px-6 pt-4 pb-2 text-tenue">{nota}</p>}
          </div>
          {!stretto && (
            <aside tabIndex={0} aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto focus-visible:-outline-offset-2 border-l border-riga px-[22px] py-1">
              {vista ? <Scheda voce={vista} /> : <p className="text-tenue">Sono file tuoi: Orbita non sa se ti servono ancora. Scegline uno per vedere dov’è.</p>}
            </aside>
          )}
          <Azioni scelte={{ quante: scelte.length, peso: somma(scelte) }} deseleziona={deseleziona} prova={prova} vai={chiedi} />
        </div>
      )}
      {foglio && foglio !== 'permesso' && <Foglio avvio={foglio} permesso={stato.situazione?.sistema === 'macos' ? () => setFoglio('permesso') : null} chiudi={toccato => { setFoglio(f => (f === foglio ? null : f)); if (toccato) dopo(); }} />}
      {foglio === 'permesso' && <Permesso chiudi={() => setFoglio(null)} />}
    </>
  );
}

const RigaGrande = memo((p: PropsRiga<Voce>) => <Fila {...p} sotto={<bdi>{p.voce.dove}</bdi>} />);

const Scheda = ({ voce: v, dentro }: { voce: Voce; dentro?: boolean }) => {
  const righe: Riga[] = [
    ['Cos’è', v.tipo ? COSE[v.tipo] : 'Un file'],
    ['Creato da', 'Te o un’app: Orbita non lo sa.'],
    ['Se lo togli', 'Non si ricrea: se non ne hai una copia altrove, quando lo elimini per sempre lo perdi.'],
    RECUPERA,
    ['Modificato', data(v.modificata)],
    ['Dove si trova', v.via],
  ];
  return (
    <div className="grid gap-2.5">
      {!dentro && <div>
        <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{v.nome}</bdi></h3>
        <p className="text-tenue tabular-nums">{peso(v.peso)}</p>
      </div>}
      <Livello quale="rosso" />
      <Righe stretta={!dentro} righe={righe} />
    </div>
  );
};
