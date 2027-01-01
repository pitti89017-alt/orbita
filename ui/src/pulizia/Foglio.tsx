import { type MouseEvent, type ReactNode, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import * as motore from '../motore';
import { Avanzamento, type Fa } from './Avanzamento';
import { diFretta } from './clic';
import { Conferma, ConfermaElimina, conNome, Preparo, SenzaCestino } from './Conferma';
import { type Cosa, Titolo } from './Mucchio';
import { Eliminati, Rimessi, Spostati } from './Riepilogo';
import type { Guardata } from './testi';

/** Da dove si comincia: da quello che si è scelto in un elenco, o da un'operazione del registro. */
export type Avvio =
  | { fa: 'sposta'; /** L'anteprima di quello che si è scelto. */ chiedi: (ids: number[]) => Promise<motore.Anteprima | null>; scelte: Cosa[]; /** Si guarda soltanto. */ prova: boolean; /** Una voce sola, dal tasto «Elimina» del disco. */ guardata?: Guardata; /** Una cosa in più da dire nella conferma. */ nota?: string }
  | { fa: 'rimetti' | 'elimina'; operazione: number; voci: Cosa[] };

type Passo =
  | { passo: 'preparo' }
  | { passo: 'conferma'; anteprima: motore.Anteprima }
  | { passo: 'lavoro'; fa: Fa; voci: Cosa[]; fatte: number; fermo: boolean }
  | { passo: 'spostati'; fatte: motore.Fatte }
  | { passo: 'chiedo'; operazione: number; voci: Cosa[]; /** Dove tornare dicendo di no. */ prima: Passo | null }
  | { passo: 'rimessi'; tornate: motore.Tornate }
  | { passo: 'eliminati'; tornate: motore.Tornate; ora: motore.Situazione | null }
  | { passo: 'errore'; titolo: string; errore: string; riprova: () => void };

type Props = {
  avvio: Avvio;
  /** Come dare il permesso, dove il sistema ne ha uno da dare. */
  permesso: (() => void) | null;
  /** `toccato`: qualcosa si è mosso, e l'ultima analisi non è più giusta. `fine`: dove è finita la voce del tasto «Elimina», se non è più al suo posto. */
  chiudi: (toccato: boolean, fine: Fine) => void;
};
export type Fine = 'cestino' | 'svuotata' | null;
/** Dov'è una voce dopo averci provato. Se non si sa, resta com'era: lo dirà la prossima lettura del disco. */
const dove = (prima: Fine, resta: motore.Resta | null | undefined, riuscita: Fine): Fine => (resta === undefined ? prima : resta === null ? riuscita : resta === 'svuotato' ? 'svuotata' : prima);

/** Un foglio solo, dalla domanda al riepilogo. Mentre si lavora non si chiude: si può solo interrompere, e la voce in corso si finisce. */
export function Foglio({ avvio, permesso, chiudi }: Props) {
  const foglio = useRef<HTMLDialogElement>(null);
  const no = useRef<HTMLButtonElement>(null);
  const toccato = useRef(false);
  const fine = useRef<Fine>(null);
  /** Da quando si vedono i pulsanti di adesso. */
  const visti = useRef(0);
  const [p, setPasso] = useState<Passo>(() => (avvio.fa === 'elimina' ? { passo: 'chiedo', ...avvio, prima: null } : { passo: 'preparo' }));
  const nomi = useMemo(() => new Map(avvio.fa === 'sposta' ? avvio.scelte.map(v => [v.id, v.nome]) : []), [avvio]);
  const guardata = avvio.fa === 'sposta' ? avvio.guardata : undefined;
  const via = () => foglio.current?.close();

  const guarda = useCallback(() => {
    if (avvio.fa !== 'sposta') return;
    setPasso({ passo: 'preparo' });
    avvio.chiedi(avvio.scelte.map(v => v.id)).then(
      // Senza risposta l'ha annullata qualcun altro: non c'è niente da mostrare.
      anteprima => (anteprima ? setPasso({ passo: 'conferma', anteprima }) : via()),
      e => setPasso({ passo: 'errore', titolo: 'L’anteprima non è riuscita', errore: String(e), riprova: guarda }),
    );
  }, [avvio]);

  async function lavora<T>(fa: Fa, voci: Cosa[], chiama: (avanza: (fatte: number) => void) => Promise<T>, poi: (r: T) => Passo | Promise<Passo>, storto: { titolo: string; riprova: () => void }) {
    setPasso({ passo: 'lavoro', fa, voci, fatte: 0, fermo: false });
    let vale = true;
    try {
      const r = await chiama(fatte => vale && setPasso(p => (p.passo === 'lavoro' ? { ...p, fatte } : p)));
      setPasso(await poi(r));
    } catch (e) {
      setPasso({ passo: 'errore', errore: String(e), ...storto });
    } finally {
      vale = false;
    }
  }
  const tocca = (voci: { salto?: motore.Salto | null; resta?: motore.Resta | null }[]) => {
    toccato.current ||= voci.some(v => (!v.salto && !v.resta) || v.salto?.perche === 'non-so' || v.resta === 'svuotato');
  };
  const sposta = ({ piano, voci }: motore.Anteprima) =>
    lavora(guardata ? 'cestina' : 'sposta', conNome(voci, nomi), a => motore.esegui(piano, a), fatte => {
      tocca(fatte.voci);
      if (guardata && fatte.voci[0] && !fatte.voci[0].salto) fine.current = 'cestino';
      return { passo: 'spostati', fatte };
    }, { titolo: guardata ? 'L’eliminazione non è riuscita' : 'Lo spostamento non è riuscito', riprova: guarda });
  const rimetti = (operazione: number, voci: Cosa[]) =>
    void lavora('rimetti', voci, a => motore.rimetti(operazione, a), tornate => {
      tocca(tornate.voci);
      fine.current = dove(fine.current, tornate.voci[0]?.resta, null);
      return { passo: 'rimessi', tornate };
    }, { titolo: 'Orbita non è riuscita a rimettere a posto', riprova: () => rimetti(operazione, voci) });
  const elimina = (chiesto: Extract<Passo, { passo: 'chiedo' }>) =>
    lavora('elimina', chiesto.voci, a => motore.elimina(chiesto.operazione, a), async tornate => {
      tocca(tornate.voci);
      fine.current = dove(fine.current, tornate.voci[0]?.resta, 'svuotata');
      return { passo: 'eliminati', tornate, ora: await motore.situazione().catch(() => null) };
    }, { titolo: 'L’eliminazione non è riuscita', riprova: () => setPasso(chiesto) });

  useEffect(() => {
    foglio.current?.showModal();
    if (avvio.fa === 'rimetti') rimetti(avvio.operazione, avvio.voci);
    else guarda();
  }, []);
  useLayoutEffect(() => { visti.current = performance.now(); }, [p.passo]);
  /** Solo per i pulsanti che confermano: chi vuole annullare o interrompere lo può fare subito. */
  const conCalma = (fai: () => void) => (e: MouseEvent) => { if (!diFretta(e.detail, performance.now() - visti.current)) fai(); };
  // Il fuoco va sul titolo, che dice cosa è cambiato. Prima di eliminare per sempre va sul no.
  useEffect(() => (p.passo === 'chiedo' ? no.current : foglio.current?.querySelector('h2'))?.focus(), [p.passo]);

  const ferma = () => {
    setPasso(p => (p.passo === 'lavoro' ? { ...p, fermo: true } : p));
    void motore.annulla();
  };
  const indietro = () => (p.passo === 'chiedo' && p.prima ? setPasso(p.prima) : via());
  const chiuso = () => {
    // Il browser può chiuderlo lo stesso: finché si lavora si riapre.
    if (p.passo === 'lavoro') {
      foglio.current?.showModal();
      return ferma();
    }
    if (p.passo === 'preparo') void motore.annulla();
    chiudi(toccato.current, fine.current);
  };

  const [dentro, tasti] = ((): [ReactNode, ReactNode] => {
    const chiude = (nome: string) => <button type="button" className="bottone" onClick={via}>{nome}</button>;
    switch (p.passo) {
      case 'preparo':
        return [<Preparo quante={avvio.fa === 'sposta' ? avvio.scelte.length : 1} />, chiude('Annulla')];
      case 'conferma': {
        const { anteprima } = p;
        const prova = avvio.fa === 'sposta' && avvio.prova;
        if (!prova && !anteprima.pronto) return [<SenzaCestino mac={!!permesso} />, <>{chiude('Chiudi')}{permesso && <button type="button" className="bottone-primo" onClick={permesso}>Come dare il permesso</button>}</>];
        const niente = anteprima.voci.every(v => v.salto);
        return [
          <Conferma anteprima={anteprima} nomi={nomi} prova={prova} guardata={guardata} nota={avvio.fa === 'sposta' ? avvio.nota : undefined} />,
          prova ? <><p className="flex-1 basis-[200px] text-tenue">Modalità prova: Orbita non tocca nulla.{guardata && ' Si spegne in Pulizia.'}</p>{chiude('Chiudi')}</>
            : niente ? chiude('Chiudi')
            : <>{chiude('Annulla')}<button type="button" className="bottone-primo" onClick={conCalma(() => void sposta(anteprima))}>{guardata ? 'Elimina' : 'Sposta nel Cestino'}</button></>,
        ];
      }
      case 'lavoro':
        return [<Avanzamento {...p} />, <button type="button" className="bottone" aria-disabled={p.fermo} onClick={() => p.fermo || ferma()}>Interrompi</button>];
      case 'spostati': {
        const { operazione, voci } = p.fatte;
        const mossi = conNome(voci.filter(v => !v.salto), nomi);
        return [
          <Spostati fatte={p.fatte} nomi={nomi} guardata={guardata} />,
          operazione !== null && mossi.length ? (
            <>
              <button type="button" className="bottone mr-auto" onClick={() => rimetti(operazione, mossi)}>Rimetti a posto</button>
              <button type="button" className="bottone" onClick={() => setPasso({ passo: 'chiedo', operazione, voci: mossi, prima: p })}>Elimina per sempre…</button>
              <button type="button" className="bottone-primo" onClick={via}>Fatto</button>
            </>
          ) : chiude('Chiudi'),
        ];
      }
      case 'chiedo':
        return [
          <ConfermaElimina voci={p.voci} />,
          <>
            <button type="button" ref={no} className="bottone" aria-describedby="foglio foglio-testo" onClick={indietro}>Annulla</button>
            <button type="button" className="bottone-rosso" onClick={conCalma(() => void elimina(p))}>Elimina per sempre</button>
          </>,
        ];
      case 'rimessi':
        return [<Rimessi tornate={p.tornate} />, chiude('Fatto')];
      case 'eliminati':
        return [<Eliminati tornate={p.tornate} ora={p.ora} />, chiude('Fatto')];
      case 'errore':
        return [<><Titolo>{p.titolo}</Titolo><p>{p.errore}</p></>, <><button type="button" className="bottone" onClick={p.riprova}>Riprova</button>{chiude('Chiudi')}</>];
    }
  })();

  return (
    <dialog
      ref={foglio}
      aria-labelledby="foglio"
      className="foglio"
      onClose={chiuso}
      onCancel={e => {
        if (p.passo !== 'lavoro' && p.passo !== 'chiedo') return;
        e.preventDefault();
        p.passo === 'chiedo' ? indietro() : ferma();
      }}
    >
      {dentro}
      <div className="mt-2 flex flex-none flex-wrap items-center justify-end gap-2">{tasti}</div>
    </dialog>
  );
}
