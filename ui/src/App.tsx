import { useEffect, useRef, useState } from 'react';
import { alberoDiProva } from './mappa/albero-di-prova';
import { Disco3D } from './mappa/disco3d';
import { provaFluidita } from './mappa/fluidita';
import { durata, peso } from './misure';
import * as motore from './motore';
import { righe, testo, type Riga, type Risultati, VUOTI } from './risultati';

type Fase = 'pronto' | 'fluidita' | 'scansione' | 'memoria' | 'chiusura' | 'finito';
const aspetta = (ms: number) => new Promise(r => setTimeout(r, ms));
const albero = alberoDiProva();

export function App() {
  const [fase, setFase] = useState<Fase>('pronto');
  const [r, setR] = useState<Risultati>(VUOTI);
  const [avanza, setAvanza] = useState<(motore.Avanzamento & { ms: number }) | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const cornice = useRef<HTMLDivElement>(null);
  const mappa = useRef<Promise<Disco3D | null>>(Promise.resolve(null));

  useEffect(() => {
    let disco: Disco3D | null = null;
    let chiusa = false;
    // Il primo fotogramma è sullo schermo quando arriva il secondo.
    const sulloSchermo = () => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));

    const mostraPagina = async () => {
      await sulloSchermo();
      const { avvioMs, riposo, tenuto } = await motore.pronta();
      const prima: Risultati = tenuto ? JSON.parse(tenuto) : VUOTI;
      const computer = await motore.computer();
      setR(r => ({ ...prima, mappaMs: r.mappaMs, passi: r.passi, avvioMs, riposo, computer }));
      if (riposo) setFase('finito');
    };
    // La mappa si costruisce solo dopo che la pagina è visibile: prepararla blocca la finestra.
    const mostraMappa = async () => {
      if (chiusa || !cornice.current) return null;
      try {
        disco = new Disco3D({ perso: () => setErrore('La scheda grafica ha smesso di rispondere: la mappa 3D non si può misurare.') });
        disco.attacca(cornice.current);
        disco.vai(albero);
      } catch {
        setErrore('La mappa 3D non parte su questo computer: la sua fluidità resta non misurata.');
        return null;
      }
      await sulloSchermo();
      const { mappaMs, passi } = await motore.mappaPronta();
      setR(r => ({ ...r, mappaMs, passi }));
      return disco;
    };
    const pagina = mostraPagina().catch(e => setErrore(String(e)));
    mappa.current = pagina.then(mostraMappa);
    return () => {
      chiusa = true;
      disco?.chiudi();
    };
  }, []);

  async function avvia() {
    setErrore(null);
    setFase('fluidita');
    const disco = await mappa.current;
    let ora: Risultati = VUOTI;
    // Avvio e computer si misurano una volta sola: restano quelli già sullo schermo.
    const segna = (pezzo: Partial<Risultati>) => {
      ora = { ...ora, ...pezzo };
      setR(({ avvioMs, mappaMs, passi, computer }) => ({ ...ora, avvioMs, mappaMs, passi, computer }));
    };
    segna({});
    try {
      if (disco) segna({ grafica: disco.scheda, fluidita: await provaFluidita(disco, albero) });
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
    <main className="grid h-full grid-cols-[minmax(340px,440px)_minmax(0,1fr)] max-[900px]:h-auto max-[900px]:grid-cols-1">
      <section className="flex flex-col gap-5 overflow-y-auto border-r border-riga px-8 py-7 max-[900px]:border-r-0 max-[900px]:px-5">
        <header>
          <h1 className="text-[26px] leading-tight font-medium tracking-tight">Prove su questo computer</h1>
          <p className="mt-2 text-tenue">Orbita legge solo nomi e dimensioni dei file nella tua cartella personale. Non modifica, non cancella e non invia niente.</p>
        </header>
        <Comandi {...{ fase, avanza, avvia }} mac={r.computer?.sistema.startsWith('macOS') ?? false} />
        {errore && <p role="alert" className="text-attento">{errore}</p>}
        <dl className="border-t border-riga">{righe(r).map(x => <Misura key={x.nome} {...x} />)}</dl>
        {!!r.scansioni[0]?.riservate && (
          <p className="text-tenue">
            macOS protegge alcune cartelle e Orbita non le ha contate. Per farle contare: Impostazioni di Sistema, Privacy e sicurezza, Accesso completo al disco, attiva Orbita Prove, riaprila e ripeti le prove. Qualcuna può restare protetta anche così.
          </p>
        )}
        {fase === 'finito' && <Copia testo={testo(r)} />}
      </section>
      <figure className="flex min-h-[360px] min-w-0 flex-col bg-pannello">
        <div ref={cornice} role="img" aria-label="Mappa 3D di prova con dati inventati" className="relative min-h-0 flex-1 [&>canvas]:absolute [&>canvas]:inset-0 [&>canvas]:size-full" />
        <figcaption className="px-8 pb-6 text-center text-tenue">Questa mappa mostra un disco inventato. Serve solo a misurare quanto è fluida.</figcaption>
      </figure>
    </main>
  );
}

function Comandi({ fase, avanza, avvia, mac }: { fase: Fase; avanza: (motore.Avanzamento & { ms: number }) | null; avvia: () => void; mac: boolean }) {
  const [ferma, setFerma] = useState(false);
  if (fase === 'pronto' || fase === 'finito')
    return (
      <div className="flex flex-col items-start gap-3">
        <button type="button" className="bottone" onClick={avvia}>{fase === 'pronto' ? 'Avvia le prove' : 'Ripeti le prove'}</button>
        <p className="text-tenue">Alla fine la finestra si chiude per 15 secondi e si riapre da sola: così si misura quanto pesa Orbita a riposo.</p>
        {mac && <p className="text-tenue">macOS può chiederti il permesso per alcune cartelle. Puoi anche rifiutare: Orbita conta quelle che non ha potuto leggere.</p>}
      </div>
    );
  if (fase !== 'scansione')
    return (
      <p role="status">
        {{ fluidita: 'Misuro la fluidità della mappa.', memoria: 'Misuro la memoria.', chiusura: 'Ora la finestra si chiude. Torna tra 15 secondi.' }[fase]}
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
