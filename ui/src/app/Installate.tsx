import { useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import { Permesso } from '../disco/Permesso';
import { quanti } from '../disco/testi';
import { peso } from '../misure';
import * as motore from '../motore';
import { ALTA, frecce, type Posto } from '../pulizia/Fila';
import { type Avvio, Foglio } from '../pulizia/Foglio';
import { Lunga } from '../pulizia/Lunga';
import { Cerca, Interruttore, Testata, Vuota } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import { useStretto } from '../stretto';
import { cerca, type Riga } from './elenco';
import { BarraApp, daTogliere, Figura, SchedaApp } from './SchedaApp';
import type { StatoInstallate } from './stato';
import { aperta as quandoAperta, COSE_APP } from './testi';
import { useScheda } from './scheda';

type Props = { installate: StatoInstallate; prova: Prova; dopo: () => void; /** Ferma la rilettura del disco: per l'anteprima serve il motore. */ lascia?: () => Promise<unknown>; /** La scelta tra le parti della pagina. */ parti?: React.ReactNode };

/** Le app installate, dalla più pesante. Se ne toglie una per volta, guardando cosa lascia. */
export function Installate({ installate: { letto, errore, righe, pesate, pesando, rileggi, scaduto }, prova, dopo, lascia, parti }: Props) {
  const [cercato, setCercato] = useState('');
  const [foglio, setFoglio] = useState<Avvio | 'permesso' | null>(null);
  const stretto = useStretto(1000);
  const campo = useRef<HTMLInputElement>(null);
  const q = useDeferredValue(cercato);
  const voci = useMemo(() => cerca(righe, q), [righe, q]);
  const s = useScheda(letto?.elenco);
  const vista = righe.find(r => r.id === s.aperta);
  const posto = voci.findIndex(v => v.id === s.aperta);
  const mac = letto?.sistema !== 'windows';
  // Il suo programma di rimozione può averla tolta anche se nessuno torna a dirlo.
  useEffect(() => {
    if (s.avviato) scaduto();
  }, [s.avviato, scaduto]);

  if (errore || !letto) {
    return (
      <>
        <Testata titolo="App">{parti}</Testata>
        {errore ? <Vuota titolo="L’elenco non è riuscito." testo={errore}><button type="button" className="bottone" onClick={rileggi}>Riprova</button></Vuota>
          : <Vuota titolo="Cerco le app installate." testo=""><progress aria-label="Elenco in preparazione" className="sottile" /></Vuota>}
      </>
    );
  }

  const togli = (app: Riga) => {
    const scelte = mac
      ? daTogliere(s.scheda!, s.scelti, s.rimasta).map(v => ({ id: v.n, nome: v.cosa === 'app' ? app.nome : COSE_APP[v.cosa][0], peso: v.peso }))
      // Su Windows resta una cosa sola: la sua cartella.
      : [{ id: 0, nome: app.nome, peso: 0 }];
    const elenco = letto.elenco;
    const chiedi = async (ids: number[]) => {
      await lascia?.();
      return motore.appAnteprima(elenco, app.id, ids);
    };
    setFoglio({ fa: 'sposta', chiedi, scelte, prova: prova.accesa });
  };
  const scheda = (app: Riga, dentro?: boolean) => (
    <SchedaApp
      app={app}
      mac={mac}
      scheda={s.scheda}
      errore={s.errore}
      scelti={s.scelti}
      scegli={s.scegli}
      prova={prova.accesa}
      avviato={s.avviato}
      rimasta={s.rimasta}
      togli={() => togli(app)}
      mostra={s.mostra}
      rimuovi={s.rimuovi}
      controlla={s.controlla}
      permesso={() => setFoglio('permesso')}
      rileggi={rileggi}
      dentro={dentro}
    />
  );
  const tutte = letto.app.length;
  const totale = righe.reduce((n, r) => n + (r.peso ?? 0), 0);
  const quante = quanti(tutte, 'app', 'app');
  return (
    <>
      <Testata titolo="App" sotto={!tutte ? '' : pesando ? `${quante}. Misuro: ${pesate} di ${tutte}.` : totale ? `${peso(totale)} in ${quante}.` : `${quante}.`}>
        {parti}
        {tutte > 0 && <Cerca ref={campo} testo={cercato} scrivi={setCercato} />}
      </Testata>
      <p role="status" className="sr-only">{q ? quanti(voci.length, 'risultato', 'risultati') : ''}</p>
      {!tutte ? <Vuota titolo="Nessuna app" testo={mac ? 'Nelle cartelle Applicazioni non c’è niente da togliere. Quelle di Apple restano dove sono.' : 'Windows non ha app da disinstallare da elencare.'} /> : (
        <div className="tabella">
          <div className="righe" tabIndex={-1} onKeyDown={frecce}>
            <div className="colonne" aria-hidden="true"><span className="flex-1 pl-[51px]">Nome</span>{mac && <span className="col-quando">Aperta</span>}<span className="col-peso">Dimensione</span></div>
            {voci.length ? (
              <Lunga
                voci={voci}
                alta={ALTA}
                aperta={stretto && posto >= 0 ? posto : null}
                riga={(v, dove) => (
                  <RigaApp key={v.id} app={v} mac={mac} aperta={v.id === s.aperta} apri={() => s.apri(v.id)} posto={dove}>
                    {stretto && v.id === s.aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-[51px]">{scheda(v, true)}</div>}
                  </RigaApp>
                )}
              />
            ) : (
              <Vuota titolo="Nessun risultato" testo={`Tra le app non c’è niente con “${q}”.`}>
                <button type="button" className="bottone" onClick={() => { setCercato(''); campo.current?.focus(); }}>Mostra tutte</button>
              </Vuota>
            )}
          </div>
          {!stretto && (
            <aside tabIndex={0} aria-label="Dettagli" className="mt-2 mb-3.5 overflow-y-auto border-l border-riga px-[22px] py-1 focus-visible:-outline-offset-2">
              {vista ? scheda(vista) : <p className="text-tenue">Scegli un’app per vedere cosa ha sul disco e toglierla.</p>}
            </aside>
          )}
          <div className="azioni">
            {mac && vista && s.scheda?.voci.length && !(s.rimasta?.rimossa && !s.rimasta.restano.length) ? (
              <BarraApp scheda={s.scheda} scelti={s.scelti} rimasta={s.rimasta} prova={prova} togli={() => togli(vista)} />
            ) : (
              <>
                <p className="flex-1 basis-[200px] text-tenue">{mac ? 'Quello che togli va nel Cestino, e dal Registro torna al suo posto.' : 'Ogni app si toglie con il suo programma di rimozione.'}</p>
                <Interruttore prova={prova} />
              </>
            )}
          </div>
        </div>
      )}
      {foglio && foglio !== 'permesso' && <Foglio avvio={foglio} permesso={mac ? () => setFoglio('permesso') : null} chiudi={toccato => { setFoglio(f => (f === foglio ? null : f)); if (toccato) { rileggi(); dopo(); } }} />}
      {foglio === 'permesso' && <Permesso chiudi={() => setFoglio(null)} />}
    </>
  );
}

type PropsRigaApp = { app: Riga; mac: boolean; aperta: boolean; apri: () => void; posto: Posto; children?: React.ReactNode };
const Ignoto = () => <><span aria-hidden="true">—</span><span className="sr-only">non si sa</span></>;
const RigaApp = ({ app, mac, aperta, apri, posto, children }: PropsRigaApp) => (
  <li {...posto} className="riga">
    <button type="button" aria-expanded={aperta} onClick={apri}>
      <Figura icona={app.icona} />
      <span className="grid min-w-0 flex-1 leading-[1.36]">
        <bdi className="truncate">{app.nome}</bdi>
        <span className="truncate text-[13px] text-tenue">{app.editore || app.versione}</span>
      </span>
      {mac && <span className="col-quando truncate">{quandoAperta(app.usata) ?? <Ignoto />}</span>}
      <span className="col-peso">{app.peso === null ? <Ignoto /> : peso(app.peso)}</span>
    </button>
    {children}
  </li>
);
