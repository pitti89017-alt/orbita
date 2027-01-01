import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Aggiornamenti } from './aggiornamenti/Aggiornamenti';
import { PaginaApp } from './app/PaginaApp';
import { useInstallate } from './app/stato';
import { useAnalisi } from './disco/analisi';
import { Disco } from './disco/Disco';
import { Doppioni } from './doppioni/Doppioni';
import { useDoppioni } from './doppioni/stato';
import { Download } from './download/Download';
import { useDownload } from './download/stato';
import { Grandi } from './grandi/Grandi';
import { useGrandi } from './grandi/stato';
import { Icona, type NomeIcona } from './icone';
import { peso } from './misure';
import * as motore from './motore';
import { useProva } from './pulizia/prova';
import { Pulizia } from './pulizia/Pulizia';
import { useRegistro } from './pulizia/storia';
import { Registro } from './pulizia/Registro';
import { usePulizia } from './pulizia/stato';
import { useStoria, useStrumenti } from './strumenti/stato';

// Le prove servono di rado: si caricano solo quando si aprono.
const Prove = lazy(() => import('./prove/Prove'));
type Pagina = 'disco' | 'pulizia' | 'grandi' | 'download' | 'doppioni' | 'app' | 'registro' | 'prove';

export function App() {
  const [pagina, setPagina] = useState<Pagina>('disco');
  const [prima, setPrima] = useState<motore.Pronta | null>(null);
  const stato = useAnalisi();
  const s = stato.situazione;
  const analisi = s?.analisi ?? null;
  const pulizia = usePulizia(analisi);
  const grandi = useGrandi(analisi, pagina === 'grandi');
  const download = useDownload(pagina === 'download');
  const doppioni = useDoppioni(pagina === 'doppioni');
  const strumenti = useStrumenti(analisi, pagina === 'pulizia');
  const registro = useRegistro(analisi);
  const installate = useInstallate(pagina === 'app', analisi?.quando);
  const attrezzi = useStoria(pagina === 'registro');
  const prova = useProva();
  /** Si cambia pagina con un pulsante che sta dentro la pagina: sparisce con lei, e il fuoco passa al nuovo titolo. */
  const daDentro = useRef(false);
  const porta = (p: Pagina) => () => {
    daDentro.current = true;
    setPagina(p);
  };
  useEffect(() => {
    if (daDentro.current) document.querySelector<HTMLElement>('main h1')?.focus();
    daDentro.current = false;
  }, [pagina]);

  // Qualcosa si è mosso: i pesi si rileggono dal disco, non si calcolano.
  const { analizza } = stato;
  const { rileggi } = registro;
  const mossi = useRef(false);
  const dopo = useCallback(() => {
    mossi.current = true;
    void rileggi();
    void analizza();
  }, [rileggi, analizza]);
  // Dalla pagina App il disco si rilegge quando la si lascia: intanto se ne può togliere un'altra, e l'elenco resta fermo.
  const { rinfresca, lascia, rileggi: situazione } = stato;
  const arretrato = useRef(false);
  const dopoApp = useCallback(() => {
    arretrato.current = true;
    void rileggi();
    void situazione();
  }, [rileggi, situazione]);
  const lasciaPerApp = useCallback(async () => {
    if (await lascia() === 'fermata') arretrato.current = true;
  }, [lascia]);
  // Mentre si cercano i doppioni il motore è loro: la rilettura aspetta che finiscano.
  const cercaDoppioni = !!doppioni.corsa;
  useEffect(() => {
    if (pagina === 'app' || cercaDoppioni || !arretrato.current) return;
    arretrato.current = false;
    void rinfresca();
  }, [pagina, cercaDoppioni, rinfresca]);
  // Dopo un'eliminazione dalla mappa il disco si rilegge mentre la si guarda. Le altre pagine aspettano i numeri nuovi, come per ogni analisi.
  const inCorso = !!stato.corsa || stato.rilegge;
  const altrove = useMemo(() => (stato.rilegge ? { ...stato, corsa: { avanza: null, pausa: false } } : stato), [stato]);
  useEffect(() => {
    // Intanto la pagina cambia sotto le dita: se il pulsante che aveva il fuoco non c'è più, si riparte dal titolo.
    if (mossi.current && document.activeElement === document.body) document.querySelector<HTMLElement>('main h1')?.focus();
    if (!inCorso) mossi.current = false;
  }, [inCorso]);

  useEffect(() => {
    // Il primo fotogramma è sullo schermo quando arriva il secondo.
    requestAnimationFrame(() => requestAnimationFrame(async () => {
      const p = await motore.pronta().catch(() => null);
      setPrima(p);
      // La finestra era chiusa per le prove: si torna dove si era.
      if (p?.tenuto) setPagina('prove');
    }));
  }, []);
  useEffect(() => {
    if (s) document.documentElement.dataset.os = s.sistema;
  }, [s]);

  return (
    <div className="grid h-full grid-cols-[186px_minmax(0,1fr)] max-[999px]:grid-cols-[62px_minmax(0,1fr)]">
      <nav aria-label="Sezioni" className="flex min-w-0 flex-col px-2.5 pt-3 pb-[18px]">
        <Sezione nome="Disco" icona="disco" piena="discoPieno" qui={pagina === 'disco'} vai={() => setPagina('disco')} />
        <Sezione nome="Pulizia" icona="pulizia" piena="puliziaPiena" qui={pagina === 'pulizia'} vai={() => setPagina('pulizia')} accanto={!inCorso && pulizia.conviene ? peso(pulizia.conviene) : ''} cosa="da togliere" luce />
        <Sezione nome="File grandi" icona="grandi" piena="grandiPieno" qui={pagina === 'grandi'} vai={() => setPagina('grandi')} />
        <Sezione nome="Download" icona="download" piena="downloadPieno" qui={pagina === 'download'} vai={() => setPagina('download')} />
        <Sezione nome="Doppioni" icona="doppioni" piena="doppioniPieno" qui={pagina === 'doppioni'} vai={() => setPagina('doppioni')} />
        <Sezione nome="App" icona="app" piena="appPiena" qui={pagina === 'app'} vai={() => setPagina('app')} />
        <Sezione nome="Registro" icona="registro" piena="registroPieno" qui={pagina === 'registro'} vai={() => setPagina('registro')} accanto={registro.nelCestino ? peso(registro.nelCestino) : ''} cosa="nel Cestino" />
        <Sezione nome="Prove tecniche" icona="prove" piena="provePieno" qui={pagina === 'prove'} vai={() => setPagina('prove')} ferma={inCorso} />
        <div className="mt-auto px-2.5 max-[999px]:px-0">
        {s && (
          <div className="grid gap-px tabular-nums max-[999px]:sr-only">
            <div role="img" aria-label={`${peso(s.usati)} usati su ${peso(s.capienza)}`} className="mb-[9px] h-[3px] rounded-[2px] bg-metro">
              <i className="block h-full rounded-[2px] bg-testo" style={{ width: `${(s.usati / s.capienza) * 100}%` }} />
            </div>
            <b className="font-medium">{peso(s.liberi)} liberi</b>
            <span className="text-[13px] text-tenue">su {peso(s.capienza)}</span>
          </div>
        )}
        <Aggiornamenti />
        </div>
      </nav>
      <main className="corpo mt-2.5 mr-2.5 mb-2.5 flex min-h-0 min-w-0 flex-col overflow-hidden">
        {pagina === 'disco' ? <Disco stato={stato} pulizia={pulizia} nelCestino={registro.nelCestino} prova={prova.accesa} inPulizia={porta('pulizia')} inRegistro={porta('registro')} mosso={rileggi} />
          : pagina === 'pulizia' ? <Pulizia stato={altrove} pulizia={pulizia} strumenti={strumenti} prova={prova} superata={registro.superata} alDisco={porta('disco')} dopo={dopo} />
          : pagina === 'grandi' ? <Grandi stato={altrove} grandi={grandi} prova={prova} superata={registro.superata} alDisco={porta('disco')} dopo={dopo} />
          // Senza un'analisi non se ne fa partire una: basta rileggere il registro.
          : pagina === 'download' ? <Download download={download} sistema={s?.sistema} prova={prova} dopo={analisi ? dopoApp : () => void rileggi()} lascia={lasciaPerApp} />
          : pagina === 'doppioni' ? <Doppioni stato={altrove} doppioni={doppioni} sistema={s?.sistema} prova={prova} superata={registro.superata} alDisco={porta('disco')} dopo={analisi ? dopoApp : () => void rileggi()} lascia={lasciaPerApp} />
          : pagina === 'app' ? <PaginaApp installate={installate} prova={prova} dopo={analisi ? dopoApp : () => void rileggi()} lascia={lasciaPerApp} cambiato={() => void rileggi()} />
          : pagina === 'registro' ? <Registro registro={registro} attrezzi={attrezzi} corsa={inCorso} prova={prova} dopo={dopo} />
          : <Suspense><Prove prima={prima} /></Suspense>}
      </main>
    </div>
  );
}

type Voce = { nome: string; icona: NomeIcona; piena: NomeIcona; qui: boolean; vai: () => void; ferma?: boolean; /** Un peso già scritto, e cosa vuol dire per chi ascolta. */ accanto?: string; cosa?: string; luce?: boolean };
const Sezione = ({ nome, icona, piena, qui, vai, ferma, accanto, cosa, luce }: Voce) => (
  <button
    type="button"
    title={ferma ? 'Disponibile quando l’analisi è finita' : nome}
    aria-current={qui ? 'page' : undefined}
    disabled={ferma}
    onClick={vai}
    className="flex h-[38px] w-full items-center gap-[11px] rounded-[10px] px-2.5 text-tenue enabled:hover:text-testo disabled:opacity-50 aria-[current]:bg-scelta aria-[current]:text-testo max-[999px]:justify-center max-[999px]:px-0"
  >
    <Icona nome={qui ? piena : icona} /><span className="whitespace-nowrap max-[999px]:sr-only">{nome}</span>
    {accanto && <span className={`ml-auto text-[13px] whitespace-nowrap tabular-nums max-[999px]:sr-only ${luce ? 'text-luce-testo' : ''}`}>{accanto}<span className="sr-only"> {cosa}</span></span>}
  </button>
);
