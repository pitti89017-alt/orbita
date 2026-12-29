import type { ReactNode, Ref } from 'react';
import type { StatoAnalisi } from '../disco/analisi';
import { Striscia } from '../disco/Striscia';
import { mancaPermesso, quanti } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import type { Prova } from './prova';
import { avvisoElenco } from './testi';

/** Una pagina senza elenco. `capo`: il titolo è quello della pagina. */
export const Vuota = ({ capo, titolo, testo, children }: { capo?: boolean; titolo: string; testo: string; children?: ReactNode }) => {
  const Titolo = capo ? 'h1' : 'h2';
  return (
    <div className="m-auto grid max-w-[420px] justify-items-center gap-2.5 px-5 py-8 text-center">
      <Titolo tabIndex={capo ? -1 : undefined} className="text-[28px] leading-[1.15] font-[450] tracking-[-0.035em] outline-none">{titolo}</Titolo>
      {testo && <p className="text-tenue [overflow-wrap:anywhere]">{testo}</p>}
      {children && <div className="mt-2.5">{children}</div>}
    </div>
  );
};

/** Cosa mostrare al posto dell'elenco finché non c'è un'analisi da cui prenderlo. Niente, se c'è. */
export function manca({ stato, titolo, serve, errore, riprova, alDisco }: { stato: StatoAnalisi; titolo: string; /** Cosa si vedrà qui dopo l'analisi. */ serve: string; errore: string | null; riprova: () => void; alDisco: () => void }) {
  const { situazione: s, corsa, esito, analizza, rileggi } = stato;
  if (corsa) return <Vuota capo titolo="Analisi in corso." testo="Questa lista si riempie quando l’analisi è finita."><button type="button" className="bottone" onClick={alDisco}>Guarda l’analisi</button></Vuota>;
  if (!s) return <Vuota capo titolo={titolo} testo={esito ? 'Orbita non riesce a misurare il disco.' : ''}>{esito && <button type="button" className="bottone" onClick={rileggi}>Riprova</button>}</Vuota>;
  if (!s.analisi) return <Vuota capo titolo="Prima serve un’analisi." testo={`Orbita legge nomi e dimensioni dei file, poi mostra qui ${serve}.`}><button type="button" className="bottone-primo" onClick={analizza}>Analizza il disco</button></Vuota>;
  if (errore) return <Vuota capo titolo="L’elenco non è riuscito." testo={errore}><button type="button" className="bottone" onClick={riprova}>Riprova</button></Vuota>;
  return null;
}

export const Testata = ({ titolo, sotto, children }: { titolo: string; sotto?: string; children?: ReactNode }) => (
  <header className="flex min-h-[66px] flex-none items-center gap-2.5 px-6 pt-3.5 pb-2 pr-[18px] max-[559px]:flex-wrap">
    <h1 tabIndex={-1} className="min-w-0 flex-1 text-[28px] leading-[1.15] font-[450] tracking-[-0.035em] outline-none max-[999px]:text-[23px] max-[559px]:basis-full">
      {titolo}. {sotto && <span className="text-tenue">{sotto}</span>}
    </h1>
    {children}
  </header>
);

export const Cerca = ({ ref, testo, scrivi }: { ref: Ref<HTMLInputElement>; testo: string; scrivi: (t: string) => void }) => (
  <label className="cerca">
    <Icona nome="cerca" />
    <input ref={ref} type="search" placeholder="Cerca" aria-label="Cerca nell’elenco" spellCheck={false} value={testo} onChange={e => scrivi(e.target.value)} onKeyDown={e => e.key === 'Escape' && scrivi('')} />
  </label>
);

/** Quando l'elenco può non essere giusto, e cosa fare. `superata`: dopo l'analisi Orbita ha spostato qualcosa. */
export function Avvisi({ stato: { situazione: s, analizza }, incompleta = false, superata, permesso }: { stato: StatoAnalisi; incompleta?: boolean; superata: boolean; permesso: () => void }) {
  if (!s?.analisi) return null;
  const vecchia = superata ? 'Dopo questa analisi Orbita ha spostato qualcosa: l’elenco può non essere più giusto.' : avvisoElenco(s.analisi, incompleta);
  return (
    <>
      {vecchia && <Striscia testo={vecchia}><button type="button" className="bottone" onClick={analizza}><Icona nome="aggiorna" />Analizza di nuovo</button></Striscia>}
      {mancaPermesso(s.analisi.letteMale, s.sistema) && <Striscia testo="macOS non ha lasciato leggere alcune cartelle protette: qui può mancare qualcosa."><button type="button" className="bottone" onClick={permesso}>Come dare il permesso</button></Striscia>}
    </>
  );
}

/** Acceso, Orbita mostra cosa farebbe e non tocca niente. */
export const Interruttore = ({ prova }: { prova: Prova }) => (
  <button type="button" role="switch" aria-checked={prova.accesa} title="Mostra cosa farebbe Orbita, senza toccare niente" onClick={prova.cambia} className="interruttore"><i />Modalità prova</button>
);

/** In fondo all'elenco: cosa si è scelto, e cosa farne. */
export const Azioni = ({ scelte, deseleziona, prova, vai }: { scelte: { quante: number; peso: number }; deseleziona: () => void; prova: Prova; vai: () => void }) => (
  <div className="azioni">
    <p role="status" className="flex-1 basis-[110px]">{scelte.quante ? <><b className="max-[859px]:block">{peso(scelte.peso)}</b> in {quanti(scelte.quante, 'elemento', 'elementi')}</> : <span className="text-tenue">Nessun elemento selezionato</span>}</p>
    <Interruttore prova={prova} />
    {scelte.quante > 0 && <button type="button" className="bottone" onClick={deseleziona}>Deseleziona</button>}
    <button type="button" className="bottone-primo" disabled={!scelte.quante} onClick={vai}>{prova.accesa ? 'Guarda l’anteprima' : 'Sposta nel Cestino…'}</button>
  </div>
);
