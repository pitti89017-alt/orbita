import { type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Icona } from '../icone';
import * as motore from '../motore';
import type { StatoAnalisi } from './analisi';
import { Conto } from './Conto';
import { Elenco } from './Elenco';
import { Avanza, Frase } from './Frase';
import { Percorso } from './Percorso';
import { Permesso } from './Permesso';
import { Scheda } from './Scheda';
import { avviso, frase, intero, mancaPermesso, nomeVoce } from './testi';

export function Disco({ stato }: { stato: StatoAnalisi }) {
  const { situazione: s, corsa, esito, rileggi, analizza, pausa, annulla } = stato;
  const analisi = s?.analisi ?? null;
  const sistema = s?.sistema ?? '';
  const [ramo, setRamo] = useState<motore.Ramo | null>(null);
  const [scelta, setScelta] = useState<motore.VoceVista | null>(null);
  const [guasto, setGuasto] = useState<string | null>(null);
  const [spiega, setSpiega] = useState(false);
  const [zitto, setZitto] = useState(false);
  const elenco = useRef<HTMLUListElement>(null);
  /** Conta le richieste: se ne parte un'altra, la risposta vecchia non vale più. */
  const richiesta = useRef(0);
  /** Dove rimettere il fuoco della tastiera quando arriva il nuovo elenco: su una voce, o sulla prima. */
  const fuoco = useRef<number | 'prima' | null>(null);

  const vai = useCallback((id: number, poi: number | 'prima' | null = null) => {
    const mia = ++richiesta.current;
    fuoco.current = poi;
    motore.ramo(id, 1).then(
      r => {
        if (mia !== richiesta.current) return;
        setRamo(r);
        setScelta(null);
        setGuasto(null);
      },
      e => mia === richiesta.current && setGuasto(String(e)),
    );
  }, []);

  // Ogni analisi ha i suoi numeri: quando ne arriva un'altra si riparte dal disco.
  useEffect(() => {
    setRamo(null);
    setScelta(null);
    if (analisi) vai(analisi.radice);
  }, [analisi?.quando, analisi?.radice, vai]);

  useEffect(() => {
    const dove = fuoco.current;
    fuoco.current = null;
    if (dove === null) return;
    const riga = dove === 'prima' ? null : elenco.current?.querySelector<HTMLElement>(`[data-voce="${dove}"]`);
    (riga ?? elenco.current?.querySelector('button'))?.focus();
  }, [ramo]);

  const su = useCallback(() => {
    if (corsa || !ramo) return;
    const sopra = ramo.strada.at(-2);
    if (scelta) setScelta(null);
    else if (sopra) vai(sopra.id, ramo.nodo.id);
  }, [corsa, ramo, scelta, vai]);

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
    if (v.haFigli) vai(v.id!, 'prima');
    else setScelta(scelta?.id === v.id ? null : v);
  };

  const finita = corsa ? null : analisi;
  const pronta = finita && ramo;
  const aperta = pronta && pronta.nodo.genere !== 'disco' ? pronta.nodo : null;
  const testo = useMemo(() => frase({ situazione: s, corsa, esito, aperta }), [s, corsa, esito, aperta]);
  const striscia = corsa ? null : avviso(s?.avviso ?? null);
  const manca = !!finita && mancaPermesso(finita.letteMale, sistema);
  const protette = finita?.letteMale.protette ?? 0;
  const lette = corsa?.avanza?.gruppi.filter(g => g[1] > 0).sort((a, b) => b[1] - a[1]).map(gruppoInLettura) ?? [];

  return (
    <>
      <h1 className="sr-only">{aperta ? nomeVoce(aperta, sistema) : 'Disco'}</h1>
      <p role="status" className="sr-only">{`${testo.forte} ${testo.piano}`}</p>
      <header className="flex min-h-[66px] flex-none items-center justify-end gap-2.5 px-6 pt-3.5 pb-2 pr-[18px]">
        {pronta && <Percorso strada={pronta.strada} sistema={sistema} vai={id => vai(id)} />}
        {finita && !(esito && esito !== 'annullata') && <button type="button" className="bottone" onClick={analizza}><Icona nome="aggiorna" />Analizza di nuovo</button>}
      </header>
      {striscia && <Striscia testo={striscia} />}
      {manca && !zitto && (
        <Striscia testo={`macOS non ha lasciato leggere ${protette === 1 ? 'una cartella protetta' : `${intero(protette)} cartelle protette`}. Il loro peso è dentro “Non spiegato”.`}>
          <button type="button" className="bottone" onClick={() => setSpiega(true)}>Come dare il permesso</button>
          <button type="button" aria-label="Nascondi avviso" onClick={() => setZitto(true)} className="grid size-[34px] flex-none place-items-center rounded-full hover:bg-passa"><Icona nome="chiudi" /></button>
        </Striscia>
      )}
      <div className={`grid min-h-0 flex-1 max-[719px]:block ${finita || lette.length ? 'grid-cols-[minmax(0,1fr)_332px] max-[1279px]:grid-cols-[minmax(0,1fr)_288px]' : ''}`}>
        <div role="group" aria-label="Riepilogo" tabIndex={0} className="flex min-h-0 flex-col gap-7 overflow-y-auto rounded-[10px] px-6 pt-1.5 pb-6 -outline-offset-2">
          <Frase testo={testo}>
            {corsa ? (
              <>
                <button type="button" className="bottone" onClick={pausa}>{corsa.pausa ? 'Riprendi' : 'Pausa'}</button>
                <button type="button" className="bottone" onClick={annulla}>Annulla</button>
              </>
            ) : !s ? esito && <button type="button" className="bottone" onClick={rileggi}>Riprova</button>
              : (!analisi || (esito && esito !== 'annullata')) && <button type="button" className="bottone-primo" onClick={analizza}>{esito && esito !== 'annullata' ? 'Riprova' : 'Analizza il disco'}</button>}
          </Frase>
          {corsa && s && <Avanza a={corsa.avanza} usati={s.usati} />}
          {guasto && <p role="alert" className="text-attento">{guasto}</p>}
          {finita && (aperta
            ? <Scheda voce={aperta} analisi={finita} sistema={sistema} />
            : <Conto analisi={finita} sistema={sistema} permesso={manca && zitto ? () => setSpiega(true) : null} />)}
        </div>
        {pronta && (
          <div className="mb-[18px] flex min-h-0 flex-col border-l border-riga max-[719px]:border-t max-[719px]:border-l-0">
            <div className="min-h-0 flex-1 overflow-y-auto pt-1 pr-3.5 pb-2.5 pl-3" key={pronta.nodo.id}>
              <Elenco ref={elenco} nodo={pronta.nodo} sistema={sistema} scelto={scelta?.id ?? null} scegli={scegli} liberi={aperta ? null : finita.liberi} />
            </div>
            {scelta && (
              <section aria-label="Voce scelta" className="mr-4 ml-3.5 max-h-[62%] flex-none overflow-y-auto border-t border-riga px-2 pt-4">
                <h3 className="mb-2.5 text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{nomeVoce(scelta, sistema)}</bdi></h3>
                <Scheda voce={scelta} analisi={finita} sistema={sistema} stretta />
              </section>
            )}
          </div>
        )}
        {lette.length > 0 && (
          <div className="mb-[18px] border-l border-riga pt-1 pr-3.5 pl-3 max-[719px]:border-l-0">
            <h2 className="px-3 pb-1 text-[13px] text-tenue">Letto finora</h2>
            <Elenco nodo={{ genere: 'disco', chiave: 'disco', nome: '', figli: lette }} sistema={sistema} scelto={null} scegli={() => {}} liberi={null} />
          </div>
        )}
      </div>
      {spiega && <Permesso chiudi={() => setSpiega(false)} />}
    </>
  );
}

/** Durante l'analisi di un gruppo si sa solo il peso: non si può ancora aprire. */
const gruppoInLettura = ([chiave, peso]: [string, number]): motore.VoceVista => ({
  id: null, genere: 'gruppo', chiave, nome: '', peso, logica: 0, condivisa: 0, file: 0, cartelle: 0, soloCloud: 0, modificata: null, lettura: null, elementi: 0, haFigli: false, figli: [],
});

const Striscia = ({ testo, children }: { testo: string; children?: ReactNode }) => (
  <div className="mx-[18px] mb-2 flex flex-none flex-wrap items-center gap-3 rounded-xl bg-passa py-2.5 pr-2.5 pl-4 inset-ring inset-ring-riga">
    <Icona nome="avviso" className="size-[18px] text-attento" />
    <p className="min-w-[200px] flex-1">{testo}</p>
    {children}
  </div>
);
