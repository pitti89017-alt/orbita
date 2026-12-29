import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { Icona } from '../icone';
import { peso } from '../misure';
import * as motore from '../motore';
import { useStretto } from '../stretto';
import type { Voce } from './elenco';
import { Lunga } from './Lunga';
import { perche, riassunto } from './testi';

type Props = {
  analisi: number;
  scelte: Voce[];
  chiudi: () => void;
};

/** Cosa succederebbe togliendo le voci scelte. In questa versione si guarda soltanto. */
export function Anteprima({ analisi, scelte, chiudi }: Props) {
  const foglio = useRef<HTMLDialogElement>(null);
  const [esito, setEsito] = useState<motore.VoceAnteprima[] | { errore: string } | null>(null);
  const [prese] = useState(scelte);

  const guarda = useCallback(() => {
    let vale = true;
    setEsito(null);
    motore.anteprima(analisi, prese.map(v => v.id)).then(
      // Senza risposta l'ha annullata qualcun altro: non c'è niente da mostrare.
      r => vale && (r ? setEsito(r) : foglio.current?.close()),
      e => vale && setEsito({ errore: String(e) }),
    );
    return () => void (vale = false);
  }, [analisi, prese]);
  useEffect(() => {
    foglio.current?.showModal();
    return guarda();
  }, [guarda]);
  // Il fuoco sta sul titolo: chi ascolta sente cosa è cambiato, e un elenco lungo si apre dall'inizio.
  useEffect(() => foglio.current?.querySelector('h2')?.focus(), [esito]);

  const chiuso = () => {
    if (!esito) void motore.annulla();
    chiudi();
  };
  return (
    <dialog ref={foglio} onClose={chiuso} aria-labelledby="anteprima" className="foglio">
      {!esito ? <Preparo quante={prese.length} /> : 'errore' in esito ? (
        <>
          <Titolo>L’anteprima non è riuscita</Titolo>
          <p>{esito.errore}</p>
        </>
      ) : <Esito voci={esito} nomi={new Map(prese.map(v => [v.id, v.nome]))} />}
      <form method="dialog" className="mt-2 flex flex-wrap items-center justify-end gap-2">
        {esito && !('errore' in esito) && <p className="flex-1 basis-[200px] text-tenue">Modalità prova: Orbita non tocca nulla.</p>}
        {esito && 'errore' in esito && <button type="button" className="bottone" onClick={guarda}>Riprova</button>}
        <button className="bottone">{esito ? 'Chiudi' : 'Annulla'}</button>
      </form>
    </dialog>
  );
}

const Titolo = ({ children }: { children: ReactNode }) => <h2 id="anteprima" tabIndex={-1} className="titolo outline-none">{children}</h2>;

const Preparo = ({ quante }: { quante: number }) => (
  <>
    <Titolo>Preparo l’anteprima</Titolo>
    <progress aria-label="Anteprima in preparazione" className="sottile" />
    <p className="text-tenue">Riguardo sul disco {quante === 1 ? 'l’elemento scelto' : 'gli elementi scelti'}, com’è adesso.</p>
  </>
);

export function Esito({ voci, nomi }: { voci: motore.VoceAnteprima[]; nomi: Map<number, string> }) {
  const r = riassunto(voci);
  return (
    <>
      <Titolo>{r.titolo}</Titolo>
      {r.spazio && <p>{r.spazio}</p>}
      <Mucchio voci={r.vanno} nomi={nomi} nome="Andrebbero nel Cestino" />
      {r.resto && <h3 className="mt-1 flex items-center gap-2 font-medium"><Icona nome="avviso" className="size-[18px] text-attento" />{r.resto}</h3>}
      <Mucchio voci={r.restano} nomi={nomi} nome="Resterebbero dove sono" />
    </>
  );
}

function Mucchio({ voci, nomi, nome }: { voci: motore.VoceAnteprima[]; nomi: Map<number, string>; nome: string }) {
  // In una finestra piccola il motivo va a capo, fino a tre righe.
  const piccola = useStretto(560);
  if (!voci.length) return null;
  const alta = !voci.some(v => v.salto) ? 36 : piccola ? 88 : 52;
  return (
    <div role="group" tabIndex={0} aria-label={nome} className="mucchio">
      <Lunga
        voci={voci}
        alta={alta}
        riga={(v, posto) => (
          <li key={v.id} {...posto} className="flex items-center gap-3 px-3.5" style={{ height: alta }}>
            <span className="grid min-w-0 flex-1 leading-[1.36]">
              <bdi className="truncate">{nomi.get(v.id)}</bdi>
              {v.salto && <span className="line-clamp-3 text-[13px] text-tenue">{perche(v.salto)}</span>}
            </span>
            <span className="text-tenue tabular-nums">{peso(v.peso)}</span>
          </li>
        )}
      />
    </div>
  );
}
