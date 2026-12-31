import { Fragment, type ReactNode } from 'react';
import { type Riga as Dato, Righe } from '../disco/Righe';
import { quanti } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import type * as motore from '../motore';
import { Interruttore } from '../pulizia/Pagina';
import type { Prova } from '../pulizia/prova';
import type { Riga } from './elenco';
import { aperta, COSE_APP } from './testi';

type Props = {
  app: Riga;
  mac: boolean;
  /** Manca finché si guarda cosa c'è. */
  scheda: motore.Scheda | null;
  errore: string | null;
  scelti: ReadonlySet<number>;
  scegli: (n: number, si: boolean) => void;
  prova: boolean;
  /** Il programma di rimozione è stato avviato. */
  avviato: boolean;
  rimasta: motore.Rimasta | null;
  /** Su Windows: la cartella rimasta va nel Cestino. Sul Mac il tasto sta in [`BarraApp`]. */
  togli: () => void;
  mostra: () => void;
  rimuovi: () => void;
  controlla: () => void;
  permesso: () => void;
  rileggi: () => void;
  /** Sta sotto la sua riga, che dice già il nome. */
  dentro?: boolean;
};

export const Figura = ({ icona, grande }: { icona: string | null; grande?: boolean }) =>
  icona ? <img src={`data:image/png;base64,${icona}`} alt="" className={`flex-none ${grande ? 'size-12' : 'size-8'}`} />
    : <span aria-hidden="true" className={`grid flex-none place-items-center rounded-[9px] bg-passa text-tenue ${grande ? 'size-12' : 'size-8'}`}><Icona nome="app" className={grande ? 'size-6' : 'size-[18px]'} /></span>;

/** Un'app: cos'è, cosa si toglierebbe e perché. */
export function SchedaApp(p: Props) {
  const { app, mac, scheda, errore, dentro } = p;
  const dati: Dato[] = [
    ['Editore', app.editore || 'Non si sa'],
    ['Versione', app.versione || 'Non si sa'],
    ...(mac ? [['Ultima apertura', aperta(app.usata) ?? 'Non si sa'] as Dato] : []),
    ...(scheda?.via ? [['Dove si trova', aCapo(scheda.via)] as Dato] : []),
  ];
  return (
    <div className="grid gap-3">
      {!dentro && (
        <div className="flex items-center gap-3">
          <Figura icona={app.icona} grande />
          <div className="min-w-0">
            <h3 className="text-base leading-tight font-medium tracking-[-0.015em] [overflow-wrap:anywhere] select-text"><bdi>{app.nome}</bdi></h3>
            {app.peso !== null && <p className="text-tenue tabular-nums">{app.parziale && 'almeno '}{peso(app.peso)}</p>}
          </div>
        </div>
      )}
      <Righe stretta={!dentro} righe={dati} />
      {mac && scheda && <Tasti><button type="button" className="bottone" onClick={p.mostra}>Mostra nel Finder</button></Tasti>}
      {errore && <p role="alert" className="flex gap-2"><Icona nome="avviso" className="mt-px size-[18px] text-attento" /><span>{errore}</span></p>}
      {errore && !scheda && <Tasti><button type="button" className="bottone" onClick={p.rileggi}>Rileggi l’elenco</button></Tasti>}
      {!scheda ? !errore && <p role="status" className="text-tenue">Guardo cosa ha lasciato…</p> : mac ? <Mac {...p} scheda={scheda} /> : <Windows {...p} scheda={scheda} />}
    </div>
  );
}

const Tasti = ({ children }: { children: ReactNode }) => <div className="flex flex-wrap items-center gap-2">{children}</div>;
const Nota = ({ children }: { children: ReactNode }) => <p className="text-tenue">{children}</p>;
/** Un percorso che va a capo alle barre, non a metà parola. */
const aCapo = (via: string) => via.split(/([/\\])/).map((pezzo, i) => <Fragment key={i}>{pezzo}{i % 2 === 1 && <wbr />}</Fragment>);
/** Un percorso sotto il nome di una voce: quello di casa si accorcia. */
const Via = ({ children }: { children: string }) => (
  <span className="block text-[13px] text-tenue [overflow-wrap:anywhere] select-text">
    <bdi>{aCapo(children.replace(/^\/Users\/[^/]+(?=\/)/, '~'))}</bdi>
  </span>
);
const Fatto = ({ children }: { children: ReactNode }) => <p role="status" className="flex gap-2"><Icona nome="ok" className="mt-px size-[18px] text-luce" /><span>{children}</span></p>;

/** Il programma di rimozione è partito: fa le sue domande, e poi si torna. */
const Aspetto = ({ controlla }: { controlla: () => void }) => (
  <>
    <Nota>Il programma di rimozione fa le sue domande. Quando ha finito, torna qui.</Nota>
    <Tasti><button type="button" className="bottone-primo" onClick={controlla}>Ho finito</button></Tasti>
  </>
);

type Dentro = Props & { scheda: motore.Scheda };

/** Le voci della scheda che ci sono ancora: dopo il programma di rimozione sono di meno. */
const presenti = (scheda: motore.Scheda, rimasta: motore.Rimasta | null) => (rimasta?.rimossa ? scheda.voci.filter(v => rimasta.restano.includes(v.n)) : scheda.voci);
/** Quelle che si toglierebbero. L'app, finché c'è, va sempre. */
export const daTogliere = (scheda: motore.Scheda, scelti: ReadonlySet<number>, rimasta: motore.Rimasta | null) => presenti(scheda, rimasta).filter(v => v.cosa === 'app' || scelti.has(v.n));

type PropsBarra = { scheda: motore.Scheda | null; scelti: ReadonlySet<number>; rimasta: motore.Rimasta | null; prova: Prova; togli: () => void };
/** In fondo all'elenco, come nelle altre pagine: quanto si è scelto e il tasto per toglierlo. Niente, se non c'è niente da togliere. */
export function BarraApp({ scheda, scelti, rimasta, prova, togli }: PropsBarra) {
  if (!scheda || !presenti(scheda, rimasta).length) return null;
  const scelte = daTogliere(scheda, scelti, rimasta);
  const suo = !rimasta?.rimossa && scheda.disinstallatore;
  const nome = prova.accesa ? 'Guarda l’anteprima' : rimasta?.rimossa ? 'Togli quello che resta…' : suo ? 'Disinstalla senza…' : 'Disinstalla…';
  return (
    <>
      <p role="status" className="flex-1 basis-[110px]"><b className="max-[859px]:block">{peso(scelte.reduce((s, v) => s + v.peso, 0))}</b> in {quanti(scelte.length, 'elemento', 'elementi')}</p>
      <Interruttore prova={prova} />
      <button type="button" className={suo ? 'bottone' : 'bottone-primo'} disabled={!scelte.length} onClick={togli}>{nome}</button>
    </>
  );
}

/** Dopo che se n'è andata l'elenco è di prima: la si vede ancora finché non lo si rilegge. */
const Rileggi = ({ rileggi }: { rileggi: () => void }) => <Tasti><button type="button" className="bottone" onClick={rileggi}>Rileggi l’elenco</button></Tasti>;

function Mac({ scheda, scelti, scegli, prova, avviato, rimasta, rimuovi, controlla, permesso, rileggi }: Dentro) {
  if (!scheda.voci.length) return <Nota>Orbita non la può togliere da qui: non sta in una delle cartelle delle app. Puoi farlo tu dal Finder.</Nota>;
  const voci = presenti(scheda, rimasta);
  if (!voci.length) return <><Fatto>Rimossa. Non è rimasto niente di suo.</Fatto><Rileggi rileggi={rileggi} /></>;
  const suo = !rimasta?.rimossa && scheda.disinstallatore;
  return (
    <>
      {suo && (
        <>
          <Nota>Questa app ha un suo programma di rimozione: conviene usare quello, e poi togliere quello che resta.</Nota>
          <Via>{suo}</Via>
          {avviato ? <Aspetto controlla={controlla} /> : <Tasti><button type="button" className="bottone-primo" disabled={prova} onClick={rimuovi}>Avvia la rimozione</button></Tasti>}
          {rimasta && <p role="status">L’app è ancora al suo posto.</p>}
          {prova && <Nota>Modalità prova: Orbita non tocca niente.</Nota>}
        </>
      )}
      <h4 className="mt-1 font-medium">{rimasta?.rimossa ? 'Rimossa. È rimasto questo' : 'Cosa si toglie'}</h4>
      <ul className="grid gap-3">
        {voci.map(v => {
          const [nome, perche] = COSE_APP[v.cosa];
          return (
            <li key={v.n}>
              <label className="flex gap-2.5">
                <input type="checkbox" className="mt-[3px] size-[17px] flex-none accent-(--spunta)" aria-label={nome} checked={v.cosa === 'app' || scelti.has(v.n)} disabled={v.cosa === 'app'} onChange={e => scegli(v.n, e.target.checked)} />
                <span className="min-w-0 flex-1">
                  <span className="flex gap-3"><span className="flex-1">{nome}</span><span className="text-tenue tabular-nums">{peso(v.peso)}</span></span>
                  <span className="block text-[13px] text-tenue">{perche}</span>
                </span>
              </label>
              <div className="pl-[27px]"><Via>{v.via}</Via></div>
            </li>
          );
        })}
      </ul>
      {voci.some(v => v.parziale) && (
        <>
          <Nota>Qualcosa non si è potuto leggere: pesa almeno così.</Nota>
          <Tasti><button type="button" className="bottone" onClick={permesso}>Come dare il permesso</button></Tasti>
        </>
      )}
      {scheda.altre.length > 0 && (
        <div className="text-tenue">
          <p>C’è un’altra copia di questa app, quindi i suoi file restano: le servono.</p>
          {scheda.altre.map(v => <Via key={v}>{v}</Via>)}
        </div>
      )}
    </>
  );
}

function Windows({ scheda, prova, avviato, rimasta, togli, mostra, rimuovi, controlla, rileggi }: Dentro) {
  const esplora = <button type="button" className="bottone" onClick={mostra}>Apri in Esplora file</button>;
  if (!scheda.comando) return <><Nota>Da qui non si può togliere: Orbita non sa avviare il suo programma di rimozione. Puoi provare dalle Impostazioni di Windows, alla voce App.</Nota><Tasti>{esplora}</Tasti></>;
  if (rimasta?.rimossa) {
    if (!rimasta.cartella) return <><Fatto>Rimossa. Non è rimasto niente nella sua cartella.</Fatto><Rileggi rileggi={rileggi} /></>;
    return (
      <>
        <Fatto>{rimasta.si_puo ? 'Rimossa. È rimasta la sua cartella.' : 'Rimossa. È rimasta la sua cartella, in un posto che Orbita non tocca.'}</Fatto>
        <Via>{rimasta.cartella}</Via>
        {prova && rimasta.si_puo && <Nota>Modalità prova: Orbita non tocca niente.</Nota>}
        <Tasti>
          {rimasta.si_puo && <button type="button" className="bottone-primo" onClick={togli}>{prova ? 'Guarda l’anteprima' : 'Sposta nel Cestino…'}</button>}
          {esplora}
        </Tasti>
        {!rimasta.si_puo && <Rileggi rileggi={rileggi} />}
      </>
    );
  }
  return (
    <>
      <Nota>Si toglie con il suo programma di rimozione. Orbita avvia questo comando, e i permessi li chiede Windows.</Nota>
      <code className="block rounded-[10px] bg-passa px-3 py-2 font-sans text-[13px] [overflow-wrap:anywhere] select-text"><bdi>{scheda.comando}</bdi></code>
      {rimasta && <p role="status">L’app risulta ancora installata.</p>}
      {avviato && <Aspetto controlla={controlla} />}
      {prova && <Nota>Modalità prova: Orbita non tocca niente.</Nota>}
      <Tasti>
        <button type="button" className={avviato ? 'bottone' : 'bottone-primo'} disabled={prova} onClick={rimuovi}>Avvia la rimozione</button>
        {esplora}
      </Tasti>
    </>
  );
}
