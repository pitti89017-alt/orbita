import { useEffect, useRef, useState } from 'react';
import { nomeVoce } from '../disco/testi';
import { alberoDiProva } from '../mappa/albero-di-prova';
import { Disco3D } from '../mappa/disco3d';
import { provaFluidita } from '../mappa/fluidita';
import { albero, type Nodo } from '../mappa/nodo';
import { durata, peso } from '../misure';
import * as motore from '../motore';
import { righe, testo, type Riga, type Risultati, VUOTI } from './risultati';

type Fase = 'pronto' | 'fluidita' | 'scansione' | 'memoria' | 'chiusura' | 'finito';
const aspetta = (ms: number) => new Promise(r => setTimeout(r, ms));

/** Quale disco mostra la mappa delle prove, e come si apre una sua cartella. */
type Banco = { radice: Nodo; vero: boolean; apri: (disco: Disco3D, n: Nodo) => Promise<void> };
/** Il disco dell'ultima analisi, aperto come nella pagina Disco. Se non c'è ancora, uno inventato. */
async function banco(): Promise<Banco> {
  const s = await motore.situazione().catch(() => null);
  const analisi = s?.analisi;
  const ramo = (id: number) => motore.ramo(analisi!.quando, id, 5).then(r => albero(r.nodo, v => nomeVoce(v, s!.sistema)));
  const radice = analisi && (await ramo(analisi.radice).catch(() => null));
  if (!radice) return { radice: alberoDiProva(), vero: false, apri: async (disco, n) => disco.vai(n) };
  return { radice, vero: true, apri: async (disco, n) => disco.vai(await ramo(n.id!), n === radice ? Math.max(analisi.capienza, n.peso) : n.peso) };
}

/** Misura quanto è veloce e quanto pesa Orbita su questo computer. `prima`: quello che si sapeva quando la finestra si è chiusa. */
export default function Prove({ prima }: { prima: motore.Pronta | null }) {
  const tenuto = prima?.tenuto;
  const [fase, setFase] = useState<Fase>(tenuto ? 'finito' : 'pronto');
  const [r, setR] = useState<Risultati>(() => ({ ...(tenuto ? JSON.parse(tenuto) : VUOTI), avvioMs: prima?.avvioMs ?? null, passi: prima?.passi ?? [], riposo: prima?.riposo ?? [] }));
  const [avanza, setAvanza] = useState<(motore.Avanzamento & { ms: number }) | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const [pulizia, setPulizia] = useState<motore.Pulizia | null>();
  const cornice = useRef<HTMLDivElement>(null);
  const mappa = useRef<Disco3D | null>(null);
  const pronto = useRef<Promise<Banco> | null>(null);
  const [disegnato, setDisegnato] = useState<Banco | null>(null);

  useEffect(() => {
    let chiusa = false;
    const inizio = performance.now();
    motore.computer().then(computer => chiusa || setR(r => ({ ...r, computer })), e => chiusa || setErrore(String(e)));
    motore.pulizia().then(p => chiusa || setPulizia(p), () => {});
    try {
      const disco = new Disco3D({ nomi: true, perso: () => setErrore('La scheda grafica ha smesso di rispondere: la mappa 3D non si può misurare.') });
      mappa.current = disco;
      disco.attacca(cornice.current!);
      pronto.current = banco().then(async b => {
        await b.apri(disco, b.radice);
        return b;
      });
      pronto.current.then(b => {
        if (chiusa) return;
        setDisegnato(b);
        // La prima immagine è sullo schermo quando arriva il secondo fotogramma.
        requestAnimationFrame(() => requestAnimationFrame(() => chiusa || setR(r => ({ ...r, mappaMs: r.mappaMs ?? performance.now() - inizio }))));
      }, e => chiusa || setErrore(String(e)));
    } catch {
      setErrore('La mappa 3D non parte su questo computer: la sua fluidità resta non misurata.');
    }
    return () => {
      chiusa = true;
      mappa.current?.chiudi();
      mappa.current = null;
    };
  }, []);

  async function avvia() {
    setErrore(null);
    setFase('fluidita');
    const disco = mappa.current;
    let ora: Risultati = VUOTI;
    // Avvio e computer si misurano una volta sola: restano quelli già sullo schermo.
    const segna = (pezzo: Partial<Risultati>) => {
      ora = { ...ora, ...pezzo };
      setR(({ avvioMs, mappaMs, passi, computer }) => ({ ...ora, avvioMs, mappaMs, passi, computer }));
    };
    segna({});
    try {
      // Chi preme subito aspetta la mappa: altrimenti la fluidità resterebbe non misurata senza dirlo.
      const b = await pronto.current;
      if (disco && b) segna({ grafica: disco.scheda, discoVero: b.vero, fluidita: await provaFluidita(disco, b.radice, n => b.apri(disco, n)) });
      setFase('scansione');
      for (let giro = 0; giro < 2; giro++) {
        const inizio = performance.now();
        const s = await motore.scansiona(a => setAvanza({ ...a, ms: performance.now() - inizio }));
        segna({ scansioni: [...ora.scansioni, s] });
        if (s.annullata) return setFase('finito');
      }
      setFase('memoria');
      await aspetta(3000);
      segna({ aperta: await motore.consumi() });
      setFase('chiusura');
      await aspetta(1500);
      await motore.tieni(JSON.stringify(ora));
      await motore.riposa();
    } catch (e) {
      setErrore(String(e));
      setFase('finito');
    } finally {
      setAvanza(null);
    }
  }

  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(340px,440px)_minmax(0,1fr)] max-[900px]:h-auto max-[900px]:grid-cols-1">
      <section className="flex flex-col gap-5 overflow-y-auto border-r border-riga px-8 py-7 max-[900px]:border-r-0 max-[900px]:px-5">
        <header>
          <h1 className="text-[28px] leading-tight font-[450] tracking-[-0.035em]">Prove su questo computer</h1>
          <p className="mt-2 text-tenue">Orbita legge solo nomi e dimensioni dei file nella tua cartella personale. Non modifica, non cancella e non invia niente.</p>
        </header>
        <Comandi {...{ fase, avanza, avvia }} mac={r.computer?.sistema.startsWith('macOS') ?? false} />
        {errore && <p role="alert" className="text-attento">{errore}</p>}
        <dl className="border-t border-riga">{righe(r).map(x => <Misura key={x.nome} {...x} />)}</dl>
        {!!r.scansioni[0]?.riservate && (
          <p className="text-tenue">
            macOS protegge alcune cartelle e Orbita non le ha contate. Per farle contare: Impostazioni di Sistema, Privacy e sicurezza, Accesso completo al disco, attiva Orbita, riaprila e ripeti le prove. Qualcuna può restare protetta anche così.
          </p>
        )}
        {fase === 'finito' && <Copia testo={testo(r, pulizia)} />}
      </section>
      <figure className="flex min-h-[360px] min-w-0 flex-col bg-pannello">
        <div ref={cornice} role="img" aria-label={disegnato?.vero ? 'Mappa 3D del tuo disco' : 'Mappa 3D di prova con dati inventati'} className="relative min-h-0 flex-1 [&>canvas]:absolute [&>canvas]:inset-0 [&>canvas]:size-full" />
        <figcaption className="px-8 pb-6 text-center text-tenue">{!disegnato ? '' : disegnato.vero ? 'Questa è la mappa del tuo disco. Qui serve solo a misurare quanto è fluida.' : 'Questa mappa mostra un disco inventato. Serve solo a misurare quanto è fluida.'}</figcaption>
      </figure>
    </div>
  );
}

function Comandi({ fase, avanza, avvia, mac }: { fase: Fase; avanza: (motore.Avanzamento & { ms: number }) | null; avvia: () => void; mac: boolean }) {
  const [ferma, setFerma] = useState(false);
  if (fase === 'pronto' || fase === 'finito')
    return (
      <div className="flex flex-col items-start gap-3">
        <button type="button" className="bottone" onClick={avvia}>{fase === 'pronto' ? 'Avvia le prove' : 'Ripeti le prove'}</button>
        <p className="text-tenue">Alla fine la finestra si chiude per 45 secondi e si riapre da sola: così si misura quanto pesa Orbita a riposo.</p>
        {mac && <p className="text-tenue">macOS può chiederti il permesso per alcune cartelle. Puoi anche rifiutare: Orbita conta quelle che non ha potuto leggere.</p>}
      </div>
    );
  if (fase !== 'scansione')
    return (
      <p role="status">
        {{ fluidita: 'Misuro la fluidità della mappa.', memoria: 'Misuro la memoria.', chiusura: 'Ora la finestra si chiude. Torna tra 45 secondi.' }[fase]}
      </p>
    );
  const pausa = () => {
    setFerma(!ferma);
    void motore.pausa(!ferma);
  };
  return (
    <div className="flex flex-col gap-3">
      <p role="status">{ferma ? 'In pausa.' : 'Leggo la tua cartella personale.'}</p>
      {avanza && <p className="text-tenue tabular-nums">{avanza.file.toLocaleString('it-IT')} file, {peso(avanza.occupata)}, {durata(avanza.ms)}</p>}
      <div className="flex gap-2">
        <button type="button" className="bottone" onClick={pausa}>{ferma ? 'Riprendi' : 'Pausa'}</button>
        <button type="button" className="bottone" onClick={() => { setFerma(false); void motore.annulla(); }}>Annulla</button>
      </div>
    </div>
  );
}

function Misura({ nome, valore, nota, esito }: Riga) {
  return (
    <div className="grid grid-cols-[1fr_auto] gap-x-4 border-b border-riga py-2.5">
      <dt className="font-medium">{nome}</dt>
      <dd className={`text-right tabular-nums ${valore ? '' : 'text-tenue'}`}>{valore ?? 'Non misurato'}</dd>
      <dd className="text-[13px] text-tenue">{nota.replace(/(\d) (?=\p{L})/gu, '$1\u00a0')}</dd>
      {esito && <dd className={`text-right text-[13px] ${esito === 'bene' ? 'text-luce-testo' : 'text-attento'}`}>{esito === 'bene' ? 'Nel limite' : 'Oltre il limite'}</dd>}
    </div>
  );
}

function Copia({ testo }: { testo: string }) {
  const [fatto, setFatto] = useState<boolean | null>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  const copia = async () => {
    try {
      await navigator.clipboard.writeText(testo);
      setFatto(true);
    } catch {
      // Dentro l'app gli appunti moderni possono non esserci: si seleziona il testo e si copia alla vecchia maniera.
      area.current?.select();
      setFatto(document.execCommand('copy'));
    }
  };
  return (
    <div className="flex flex-col items-start gap-3">
      <textarea ref={area} readOnly value={testo} aria-label="Risultati da copiare" rows={8} className="w-full resize-y rounded-[10px] bg-pannello p-3 text-[13px] text-tenue select-text" />
      <button type="button" className="bottone" onClick={copia}>Copia i risultati</button>
      <p role="status" className="text-tenue">{fatto === null ? 'Il testo non contiene nomi di file o cartelle.' : fatto ? 'Copiati.' : 'Copia non riuscita: seleziona il testo e copialo a mano.'}</p>
    </div>
  );
}
