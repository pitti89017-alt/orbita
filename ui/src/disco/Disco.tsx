import { type FocusEvent, lazy, type MouseEvent as Clic, type PointerEvent, Suspense, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Icona } from '../icone';
import { albero, inElenco, type Nodo, percorso } from '../mappa/nodo';
import * as motore from '../motore';
import { type Avvio, type Fine, Foglio } from '../pulizia/Foglio';
import type { StatoPulizia } from '../pulizia/stato';
import { LIVELLI } from '../pulizia/testi';
import type { StatoAnalisi } from './analisi';
import { aperture, clicRipetuto, type Poi, ritrova } from './aperture';
import { Cambiamenti, TastoCambiamenti } from './Cambiamenti';
import { Dettagli } from './Dettagli';
import { Elenco } from './Elenco';
import { Elimina } from './Elimina';
import { Avanza, Frase } from './Frase';
import type { Forma, Maniglia, Uscita, Veduta } from './Mappa';
import { Percorso } from './Percorso';
import { Permesso } from './Permesso';
import { Scheda } from './Scheda';
import { PesoVivo } from './PesoVivo';
import { Striscia } from './Striscia';
import { aspetta, avviso, frase, intero, type Luce, mancaPermesso, nomeVoce } from './testi';
import { type Aperto, senza } from './tolte';

// Il 3D pesa più di tutto il resto e, mentre si prepara, ferma la pagina: parte quando la prima immagine è già sullo schermo.
const Mappa = lazy(async () => {
  for (let i = 0; i < 2; i++) await new Promise(requestAnimationFrame);
  return import('./Mappa');
});
/** Quanti livelli di cartelle servono alla mappa. */
const STRATI = 5;

type Props = { stato: StatoAnalisi; pulizia: StatoPulizia; /** I byte che Orbita ha spostato nel Cestino e sono ancora lì. */ nelCestino: number; /** In prova si guarda soltanto. */ prova: boolean; inPulizia: () => void; inRegistro: () => void; /** Qualcosa si è mosso: il registro va riletto. */ mosso: () => void };
/** Una voce appena tolta, e la cartella che la conteneva com'era prima. */
type Tolto = { prima: Aperto; id: number; /** Dopo quanti millesimi il peso comincia a scendere: quando la voce se ne va dalla mappa. */ attesa: number };

export function Disco({ stato, pulizia, nelCestino, prova, inPulizia, inRegistro, mosso }: Props) {
  const { situazione: s, corsa, esito, rilegge, seguita, tolte, segnaTolta, rinfresca, lascia, rileggi, analizza, pausa, annulla } = stato;
  const analisi = s?.analisi ?? null;
  const sistema = s?.sistema ?? '';
  const [letto, setLetto] = useState<Aperto | null>(null);
  /** La cartella aperta, senza quello che si è eliminato dopo l'ultima analisi. */
  const ramo = useMemo(() => letto && senza(letto, tolte, sistema), [letto, tolte, sistema]);
  const [tolto, setTolto] = useState<Tolto | null>(null);
  const [scelta, setScelta] = useState<motore.VoceVista | null>(null);
  const [guasto, setGuasto] = useState<string | null>(null);
  const [foglio, setFoglio] = useState<'dettagli' | 'cambiamenti' | 'permesso' | Avvio | null>(null);
  const [cambi, setCambi] = useState<motore.Cambiamenti | null>(null);
  const [zitto, setZitto] = useState(false);
  const [voluta, setVoluta] = useState<Forma>(formaRicordata);
  const [senza3D, setSenza3D] = useState(false);
  const [luce, setLuce] = useState<Luce>('g');
  const forma = senza3D ? 'rettangoli' : voluta;
  const elenco = useRef<HTMLUListElement>(null);
  const mappa = useRef<Maniglia>(null);
  /** Dove rimettere il fuoco della tastiera quando arriva il nuovo elenco: su una voce, o sulla prima. */
  const fuoco = useRef<Poi['fuoco']>(undefined);

  /** Quello che si vede adesso, per chi arriva dopo. */
  const vista = useRef({ ramo, scelta, tolte, sistema });
  vista.current = { ramo, scelta, tolte, sistema };
  const [chiedi] = useState(() => aperture(
    (analisi, id) => motore.ramo(analisi, id, STRATI).then((r): Aperto => ({ ...r, analisi })),
    (r, poi) => {
      const stesse = poi.segue ? corrispondenti(vista.current.ramo, r) : null;
      const accesa = (document.activeElement as HTMLElement | null)?.closest<HTMLElement>('[data-voce]')?.dataset.voce;
      fuoco.current = stesse && accesa ? stesse(Number(accesa))?.id ?? undefined : poi.fuoco;
      setLetto(r);
      setScelta(prima => (stesse ? prima && stesse(prima.id) : r.nodo.figli.find(f => f.id !== null && f.id === poi.scegli)) ?? null);
      const { tolte, sistema } = vista.current;
      setTolto(poi.via === undefined ? null : { prima: senza(r, tolte.filter(t => t.voce.id !== poi.via), sistema), id: poi.via, attesa: 850 });
      setGuasto(null);
    },
    setGuasto,
  ));
  const [ripetuto] = useState(clicRipetuto);
  const vai = (id: number, poi?: Poi) => (!ramo || ramo.nodo.id === id ? setScelta(null) : chiedi(ramo.analisi, id, poi));

  // Ogni analisi ha i suoi numeri: quando ne arriva un'altra si riparte dal disco. Se il disco si è riletto sotto la mappa, invece,
  // si ritrova per nome la cartella aperta, e quella di prima resta finché non arriva.
  useEffect(() => {
    const segue = !!analisi && seguita === analisi.quando && !!vista.current.ramo;
    if (!segue) {
      setLetto(null);
      setScelta(null);
    }
    if (!analisi) return;
    let vale = true;
    void ritrova(analisi.radice, segue ? vista.current.ramo!.strada : [], id => motore.ramo(analisi.quando, id, 1)).then(id => vale && chiedi(analisi.quando, id, { segue }));
    return () => void (vale = false);
  }, [analisi?.quando, analisi?.radice, chiedi]);

  // Il confronto è di un'analisi precisa: quando ne arriva un'altra, quello di prima non vale più.
  useEffect(() => {
    setCambi(null);
    setFoglio(f => (f === 'cambiamenti' ? null : f));
    if (!analisi) return;
    let vale = true;
    motore.cambiamenti(analisi.quando).then(c => vale && setCambi(c), () => {});
    return () => void (vale = false);
  }, [analisi?.quando]);

  useEffect(() => {
    const dove = fuoco.current;
    fuoco.current = undefined;
    if (dove === undefined) {
      // Il pulsante «Elimina» è sparito insieme alla voce: si riparte dal titolo.
      if (tolto && document.activeElement === document.body) document.querySelector<HTMLElement>('main h1')?.focus();
      return;
    }
    const riga = dove === 'prima' ? null : elenco.current?.querySelector<HTMLElement>(`[data-voce="${dove}"]`);
    (riga ?? elenco.current?.querySelector('button'))?.focus();
  }, [ramo, tolto]);

  const sopra = corsa ? undefined : ramo?.strada.at(-2);
  const su = useCallback(() => {
    if (corsa || !ramo) return;
    if (scelta) setScelta(null);
    else if (sopra) chiedi(ramo.analisi, sopra.id, { fuoco: ramo.nodo.id ?? undefined });
  }, [corsa, ramo, scelta, sopra, chiedi]);

  useEffect(() => {
    const tasto = (e: KeyboardEvent) => {
      if ((e.key !== 'Backspace' && e.key !== 'Escape') || document.querySelector('dialog[open]')) return;
      e.preventDefault();
      su();
    };
    addEventListener('keydown', tasto);
    return () => removeEventListener('keydown', tasto);
  }, [su]);

  const scegli = (v: motore.VoceVista) => {
    if (v.haFigli) vai(v.id!, { fuoco: 'prima' });
    else setScelta(scelta?.id === v.id ? null : v);
  };
  /** Un blocco della mappa può stare più in fondo dell'elenco: un file si mostra nella sua cartella. */
  const dallaMappa = (n: Nodo) => {
    if (n.haFigli) return vai(n.id!);
    const riga = ramo?.nodo.figli.find(f => f.id === n.id);
    if (riga) scegli(riga);
    else if (n.su?.id != null) vai(n.su.id, { scegli: n.id! });
  };
  // Le righe possono essere cinquecento: accenderne una non deve ridisegnarle tutte.
  const accendi = (n: Nodo | null) => {
    elenco.current?.querySelector('[data-sopra]')?.removeAttribute('data-sopra');
    const id = inElenco(n)?.id;
    if (id != null) elenco.current?.querySelector(`[data-voce="${id}"]`)?.setAttribute('data-sopra', '');
  };
  const indica = (e: PointerEvent | FocusEvent) => {
    const riga = (e.target as Element).closest('[data-voce]');
    if (e.type === 'focus' && !riga?.matches(':focus-visible')) return;
    mappa.current?.evidenzia(riga ? Number(riga.getAttribute('data-voce')) : null);
  };

  /** Una cartella si elimina dopo averla aperta, un file o una cartella vuota dopo averli scelti. Gruppi, volumi e «altri file» non sono una cosa sola. */
  const elimina = (v: motore.VoceVista | null) => {
    if (!ramo || v?.id == null || (v.genere !== 'cartella' && v.genere !== 'file')) return null;
    const cosa = { id: v.id, nome: nomeVoce(v, sistema), peso: v.peso };
    const guardata = v.genere;
    return <Elimina id={v.id} analisi={ramo.analisi} vai={() => void apriFoglio({ fa: 'sposta', chiedi: ids => motore.anteprima(ramo.analisi, ids), scelte: [cosa], prova, guardata })} />;
  };
  /** La rilettura del disco si è fermata per far posto a un foglio: quando si chiude riparte. */
  const daRifare = useRef(false);
  const apriFoglio = async (avvio: Avvio) => {
    const com = await lascia();
    // La rilettura è finita proprio adesso: i numeri sono altri, e la mappa sta per mostrarli.
    if (com === 'finita') return;
    daRifare.current ||= com === 'fermata';
    setFoglio(avvio);
  };
  /** Chiuso il foglio: la voce tolta se ne va dalla mappa subito, e intanto il disco si rilegge per avere i pesi veri. */
  const foglioChiuso = (avvio: Avvio, toccato: boolean, fine: Fine) => {
    setFoglio(f => (f === avvio ? null : f));
    const id = avvio.fa === 'sposta' ? avvio.scelte[0]!.id : null;
    const voce = ramo && (ramo.nodo.id === id ? ramo.nodo : scelta?.id === id ? scelta : null);
    if (fine && voce && id !== null) {
      const strada = ramo.strada.map(p => p.id).filter(p => p !== id);
      segnaTolta({ analisi: ramo.analisi, strada, voce, svuotata: fine === 'svuotata' });
      setScelta(null);
      if (voce === scelta) setTolto({ prima: ramo, id, attesa: 190 });
      else chiedi(ramo.analisi, strada.at(-1)!, { via: id });
    }
    if (toccato) mosso();
    if (toccato || daRifare.current) void rinfresca();
    daRifare.current = false;
  };

  const finita = corsa ? null : analisi;
  /** Cosa dice la pulizia di una voce, se parla della stessa analisi. */
  const dellaPulizia = (v: motore.VoceVista | null) => (v?.id != null && pulizia.letto?.analisi === ramo?.analisi ? pulizia.trova.get(v.id) : undefined);
  const pronta = finita && ramo;
  const aperta = pronta && pronta.nodo.genere !== 'disco' ? pronta.nodo : null;
  const testo = useMemo(() => frase({ situazione: s, corsa, esito, qui: pronta ? pronta.nodo : null, luce, nelCestino }), [s, corsa, esito, pronta, luce, nelCestino]);
  const accese = pronta ? pronta.nodo[luce === 'g' ? 'verdi' : 'gialli'] : 0;
  const striscia = corsa ? null : avviso(s?.avviso ?? null);
  const manca = !!finita && mancaPermesso(finita.letteMale, sistema);
  const protette = finita?.letteMale.protette ?? 0;
  const gruppi = corsa?.avanza?.gruppi;
  const lette = useMemo(() => gruppi?.filter(g => g[1] > 0).map(gruppoInLettura) ?? [], [gruppi]);

  const ferma = !corsa && !!analisi;
  const nome = (v: motore.VoceVista) => nomeVoce(v, sistema);
  const mostra = ({ nodo, strada }: Aperto) => ({ radice: albero(nodo, nome, null, percorso(strada)), intero: nodo.genere === 'disco' && analisi ? Math.max(analisi.capienza, analisi.liberi + nodo.peso) : nodo.peso });
  // Sta per conto suo: se fosse rifatta insieme alla veduta, all'arrivo della nuova analisi la voce se ne andrebbe un'altra volta.
  const uscita = useMemo((): Uscita | null => {
    if (!tolto) return null;
    const { radice, intero } = mostra(tolto.prima);
    return { prima: radice, intero, via: radice.figli.find(f => f.id === tolto.id)?.chiave ?? '' };
  }, [tolto]);
  const veduta = useMemo((): Veduta | null => {
    if (!s) return null;
    // L'analisi salvata si sta aprendo: la mappa aspetta i suoi numeri.
    if (ferma) return ramo && { ...mostra(ramo), uscita };
    return { radice: albero(discoInLettura(lette), nome), intero: s.capienza, usati: s.usati };
  }, [ferma ? null : s, !s, ferma, analisi, ramo, uscita, lette, sistema]);
  const scrivi = (b: number, sotto: string) => <><b><PesoVivo key={`${ramo && percorso(ramo.strada)} ${tolto?.id}`} da={tolto?.prima.nodo.peso ?? b} a={b} attesa={tolto?.attesa ?? 0} /></b><span>{sotto}</span></>;
  const cambia = (f: Forma) => {
    setVoluta(f);
    ricorda(f);
  };

  return (
    <div className="contents" onClickCapture={(e: Clic) => ripetuto(e) && e.stopPropagation()}>
      <h1 tabIndex={-1} className="sr-only">{aperta ? nomeVoce(aperta, sistema) : 'Disco'}</h1>
      <p role="status" className="sr-only">{`${testo.forte} ${testo.piano}`}</p>
      <header className="relative z-2 flex min-h-[66px] flex-none items-center justify-end gap-2.5 px-6 pt-3.5 pb-2 pr-[18px] max-[559px]:flex-wrap">
        {pronta && <Percorso strada={pronta.strada} sistema={sistema} vai={id => vai(id)} />}
        {s && (
          <div role="group" aria-label="Tipo di mappa" className="scelte">
            <button type="button" aria-label="Anelli" title={senza3D ? 'La scheda grafica di questo computer non regge gli anelli' : 'Anelli'} disabled={senza3D} aria-pressed={forma === 'anelli'} onClick={() => cambia('anelli')}><Icona nome="anelli" /></button>
            <button type="button" aria-label="Rettangoli" title="Rettangoli" aria-pressed={forma === 'rettangoli'} onClick={() => cambia('rettangoli')}><Icona nome="rettangoli" /></button>
          </div>
        )}
        {finita && !sopra && <TastoCambiamenti dati={cambi} superato={rilegge || tolte.some(t => t.analisi === finita.quando)} apri={() => setFoglio('cambiamenti')} />}
        {finita && (rilegge ? <p className="flex h-[34px] items-center gap-2 px-3 whitespace-nowrap text-tenue"><Icona nome="aggiorna" />Rileggo il disco…</p>
          : !(esito && esito !== 'annullata') && <button type="button" className="bottone" onClick={analizza}><Icona nome="aggiorna" />Analizza di nuovo</button>)}
      </header>
      {striscia && <Striscia testo={striscia} />}
      {manca && !zitto && (
        <Striscia testo={`macOS non ha lasciato leggere ${protette === 1 ? 'una cartella protetta' : `${intero(protette)} cartelle protette`}. Il loro peso è dentro “Non spiegato”.`}>
          <button type="button" className="bottone" onClick={() => setFoglio('permesso')}>Come dare il permesso</button>
          <button type="button" aria-label="Nascondi avviso" onClick={() => setZitto(true)} className="grid size-[34px] flex-none place-items-center rounded-full hover:bg-passa"><Icona nome="chiudi" /></button>
        </Striscia>
      )}
      <div className={`grid min-h-0 flex-1 max-[719px]:block max-[719px]:overflow-y-auto ${finita || lette.length ? 'grid-cols-[minmax(0,1fr)_332px] max-[1023px]:grid-cols-[minmax(0,1fr)_288px]' : ''}`}>
        {/* La mappa sale dietro l'intestazione, che lì è vuota. Non dietro un avviso. */}
        <div className={`${striscia || (manca && !zitto) ? '' : '-mt-[34px]'} flex min-h-0 flex-col overflow-x-clip overflow-y-auto max-[719px]:mt-0 max-[719px]:overflow-visible`}>
          {s ? (
            <Suspense fallback={<div className="tela" />}>
              <Mappa ref={mappa} forma={forma} veduta={veduta} luce={luce} scelta={scelta?.id ?? null} punta={accendi} scegli={dallaMappa} caduta={() => setSenza3D(true)}>
                {sopra && pronta ? <button type="button" onClick={su} className="centro">{scrivi(pronta.nodo.peso, 'Torna su')}</button>
                  : (corsa || !analisi || pronta) && <p className="centro">{corsa ? scrivi(corsa.avanza?.occupata ?? 0, 'letti') : scrivi(pronta ? pronta.nodo.peso : s.usati, 'usati')}</p>}
              </Mappa>
            </Suspense>
          ) : <div className="tela" />}
          <div className="pointer-events-none relative z-1 flex min-h-[124px] flex-none flex-col justify-end gap-4 px-6 pt-1.5 pb-6">
            <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
            <Frase testo={testo}>
              {corsa ? (
                <>
                  <button type="button" className="bottone" onClick={pausa}>{corsa.pausa ? 'Riprendi' : 'Pausa'}</button>
                  <button type="button" className="bottone" onClick={annulla}>Annulla</button>
                </>
              ) : !s ? esito && <button type="button" className="bottone" onClick={rileggi}>Riprova</button>
                : !analisi || (esito && esito !== 'annullata') ? <button type="button" className="bottone-primo" onClick={analizza}>{esito && esito !== 'annullata' ? 'Riprova' : 'Analizza il disco'}</button>
                : pronta && (
                  <>
                    {aspetta(pronta.nodo, luce, nelCestino) ? <button type="button" className="bottone-primo" onClick={inRegistro}>Guardali nel Registro</button>
                      : accese > 0 && <button type="button" className={luce === 'g' ? 'bottone-primo' : 'bottone'} onClick={inPulizia}>Guardali in Pulizia</button>}
                    <button type="button" className="bottone" onClick={() => setFoglio('dettagli')}>Dettagli</button>
                    {elimina(aperta)}
                  </>
                )}
            </Frase>
            {pronta && !!pulizia.letto?.voci.length && (
              <div className="pointer-events-auto flex items-center gap-2.5 text-tenue">
                <span aria-hidden="true">Accendi</span>
                <div role="group" aria-label="Cosa accendere nella mappa" className="scelte">
                  {(['g', 'y'] as const).map(l => <button key={l} type="button" className="px-[13px] whitespace-nowrap" aria-pressed={luce === l} onClick={() => setLuce(l)}>{LIVELLI[l === 'g' ? 'verde' : 'giallo'].nome}</button>)}
                </div>
              </div>
            )}
            </div>
            {corsa && s && <Avanza a={corsa.avanza} usati={s.usati} />}
            {guasto && <p role="alert" className="pointer-events-auto text-attento">{guasto}</p>}
          </div>
        </div>
        {pronta && (
          <div onPointerOver={indica} onPointerLeave={() => mappa.current?.evidenzia(null)} onFocus={indica} className="mb-[18px] flex min-h-0 flex-col border-l border-riga max-[719px]:border-t max-[719px]:border-l-0">
            <div className="min-h-0 flex-1 overflow-y-auto pt-1 pr-3.5 pb-2.5 pl-3" key={percorso(pronta.strada)}>
              <Elenco ref={elenco} nodo={pronta.nodo} sistema={sistema} scelto={scelta?.id ?? null} scegli={scegli} liberi={aperta ? null : finita.liberi} luce={luce} />
            </div>
            {scelta && (
              <section aria-label="Voce scelta" className="mr-4 ml-3.5 max-h-[62%] flex-none overflow-y-auto border-t border-riga px-2 pt-4">
                <h3 className="mb-2.5 text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{nomeVoce(scelta, sistema)}</bdi></h3>
                <Scheda voce={scelta} di={pronta.analisi} analisi={finita} sistema={sistema} pulizia={dellaPulizia(scelta)} stretta />
                <div className="mt-4 mb-1 flex flex-wrap empty:hidden">{elimina(scelta)}</div>
              </section>
            )}
          </div>
        )}
        {lette.length > 0 && (
          <div className="mb-[18px] border-l border-riga pt-1 pr-3.5 pl-3 max-[719px]:border-l-0">
            <h2 className="px-3 pb-1 text-[13px] text-tenue">Letto finora</h2>
            <Elenco nodo={{ genere: 'disco', chiave: 'disco', nome: '', figli: lette.toSorted((a, b) => b.peso - a.peso) }} sistema={sistema} scelto={null} scegli={() => {}} liberi={null} />
          </div>
        )}
      </div>
      {foglio === 'dettagli' && pronta && <Dettagli voce={aperta} di={pronta.analisi} pulizia={dellaPulizia(aperta)} analisi={finita} sistema={sistema} permesso={manca ? () => setFoglio('permesso') : null} chiudi={() => setFoglio(f => (f === 'dettagli' ? null : f))} />}
      {foglio === 'cambiamenti' && cambi && <Cambiamenti dati={cambi} apri={id => vai(id, { fuoco: 'prima' })} chiudi={() => setFoglio(f => (f === 'cambiamenti' ? null : f))} />}
      {foglio && typeof foglio === 'object' && <Foglio avvio={foglio} permesso={sistema === 'macos' ? () => setFoglio('permesso') : null} chiudi={(toccato, fine) => foglioChiuso(foglio, toccato, fine)} />}
      {foglio === 'permesso' && <Permesso chiudi={() => setFoglio(null)} />}
    </div>
  );
}

/** Le stesse voci dopo una nuova analisi, che cambia tutti i numeri: se la cartella è ancora quella, si riconoscono dal nome. */
function corrispondenti(prima: Aperto | null, ora: Aperto) {
  if (!prima || percorso(prima.strada) !== percorso(ora.strada)) return () => undefined;
  return (id: number | null) => {
    const v = prima.nodo.figli.find(f => f.id === id);
    return v && ora.nodo.figli.find(f => f.id !== null && f.genere === v.genere && f.nome === v.nome && f.chiave === v.chiave);
  };
}

/** La scelta tra anelli e rettangoli resta sul computer, nella memoria della finestra. */
const RICORDO = 'forma-della-mappa';
function formaRicordata(): Forma {
  try {
    return localStorage.getItem(RICORDO) === 'rettangoli' ? 'rettangoli' : 'anelli';
  } catch {
    return 'anelli';
  }
}
function ricorda(f: Forma) {
  try {
    localStorage.setItem(RICORDO, f);
  } catch {
    // Senza memoria la scelta vale finché la finestra è aperta.
  }
}

/** Durante l'analisi di un gruppo si sa solo il peso: non si può ancora aprire. */
const gruppoInLettura = ([chiave, peso]: [string, number]): motore.VoceVista => ({
  id: null, genere: 'gruppo', chiave, nome: '', peso, logica: 0, condivisa: 0, file: 0, cartelle: 0, soloCloud: 0, modificata: null, lettura: null, livello: null, verdi: 0, gialli: 0, elementi: 0, haFigli: false, figli: [],
});

/** I gruppi letti finora, nell'ordine del motore: se cambiassero posto mentre crescono, la mappa salterebbe. */
const discoInLettura = (figli: motore.VoceVista[]): motore.VoceVista => ({ ...gruppoInLettura(['disco', figli.reduce((s, f) => s + f.peso, 0)]), genere: 'disco', figli });
