import { data } from '../disco/testi';
import { Icona } from '../icone';
import { peso } from '../misure';
import type { RigaStrumento } from '../motore';
import { ALTA, type Posto } from '../pulizia/Fila';
import { Lunga } from '../pulizia/Lunga';
import { COSE } from '../pulizia/testi';
import { type Muto, nomeRiga } from './righe';
import { Scheda } from './Scheda';
import { DETTO, guardo, muto, notaCorta } from './testi';

type Props = {
  righe: RigaStrumento[];
  mute: Muto[];
  /** Si sta rileggendo. `prima`: non si sa ancora niente. */
  legge: boolean;
  prima?: boolean;
  sistema: string;
  aperta: number | null;
  apri: (id: number) => void;
  /** Senza posto a fianco la scheda si apre sotto la riga. */
  stretto: boolean;
  togli: (r: RigaStrumento) => void;
  riprova: () => void;
};

/** In fondo alla Pulizia: quello che non passa dal Cestino. Non ha caselle: si toglie una cosa per volta, dalla sua scheda. */
export function Sezione({ righe, mute, legge, prima, sistema, aperta, apri, stretto, togli, riprova }: Props) {
  if (!righe.length && !mute.length && !prima) return null;
  const posto = righe.findIndex(r => r.id === aperta);
  return (
    <section aria-label="Con gli strumenti del sistema" className="mt-[18px] first-of-type:mt-0">
      <div className="gruppo">
        <h2 className="pl-2.5"><Icona nome="attrezzi" className="size-[18px] text-tenue" />Con gli strumenti del sistema</h2>
        <p className="min-[560px]:truncate">Non passano dal Cestino.</p>
      </div>
      {prima && <p role="status" className="py-2 pr-6 pl-[58px] text-tenue">{guardo(sistema)}</p>}
      <Lunga
        voci={righe}
        alta={ALTA}
        aperta={stretto && posto >= 0 ? posto : null}
        riga={(r, dove) => <Riga key={r.id} riga={r} aperta={r.id === aperta} apri={apri} posto={dove}>{stretto && r.id === aperta && <div className="basis-full pt-2 pr-4 pb-5 pl-11"><Scheda riga={r} dentro ferma={legge} togli={togli} /></div>}</Riga>}
      />
      {mute.length > 0 && (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-2 py-2.5 pr-6 pl-[58px]">
          <div role="status" className="min-w-[200px] flex-1 text-tenue">{legge ? guardo(sistema) : mute.map(m => <p key={m.chi} className="[overflow-wrap:anywhere]">{muto(m)}</p>)}</div>
          {/* Non si spegne: chi lo sta usando con la tastiera perderebbe il posto. */}
          <button type="button" className="bottone" aria-disabled={legge} onClick={() => legge || riprova()}>Riprova</button>
        </div>
      )}
    </section>
  );
}

function Riga({ riga: r, aperta, apri, posto, children }: { riga: RigaStrumento; aperta: boolean; apri: (id: number) => void; posto: Posto; children: React.ReactNode }) {
    return (
    <li {...posto} className="riga">
      <button type="button" className="pl-11!" aria-expanded={aperta} onClick={() => apri(r.id)}>
        <span className="grid min-w-0 flex-1 leading-[1.36]">
          <bdi className="truncate">{nomeRiga(r)}</bdi>
          <span className="truncate text-[13px] text-tenue">{r.nota ? notaCorta(r) : <><span className={COSE[r.consiglio].scritta}>{DETTO[r.consiglio]}.</span> {r.perche}</>}</span>
        </span>
        <span className="col-chi truncate">{r.chi}</span>
        <span className="col-quando truncate">{r.quando ? data(r.quando) : ''}</span>
        <span className="col-peso">{r.peso === null ? 'Non si sa' : peso(r.peso)}</span>
      </button>
      {children}
    </li>
  );
}
