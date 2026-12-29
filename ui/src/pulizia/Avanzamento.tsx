import { intero } from '../disco/testi';
import { Titolo } from './Mucchio';

/** `cestina`: come `sposta`, per chi ha premuto «Elimina» nel disco. */
export type Fa = 'sposta' | 'cestina' | 'rimetti' | 'elimina';
const FACCIO: Record<Fa, string> = { sposta: 'Sposto nel Cestino', cestina: 'Elimino', rimetti: 'Rimetto a posto', elimina: 'Elimino per sempre' };
const QUARTI = ['', 'Fatto un quarto.', 'A metà.', 'Fatti tre quarti.', ''];

/** A che punto è. Chi ascolta lo sente a ogni quarto, non a ogni elemento. `fermo`: l'utente ha interrotto, e si finisce quello in corso. */
export function Avanzamento({ fa, voci, fatte, fermo }: { fa: Fa; voci: { nome: string }[]; fatte: number; fermo: boolean }) {
  const n = voci.length;
  return (
    <>
      <Titolo>{FACCIO[fa]}</Titolo>
      {/* Con uno solo non si sa a che punto è: la barra si muove e basta. */}
      <progress aria-label={FACCIO[fa]} className="sottile" {...(n > 1 && { max: n, value: fatte })} />
      <p className="flex min-h-5 gap-4 text-tenue">
        <bdi className="min-w-0 flex-1 truncate">{fermo ? 'Mi fermo appena ho finito con questo.' : voci[fatte]?.nome}</bdi>
        {n > 1 && <span className="tabular-nums">{intero(fatte)} di {intero(n)}</span>}
      </p>
      <p role="status" className="sr-only">{fermo ? 'Mi fermo appena ho finito con questo.' : n < 8 ? '' : QUARTI[Math.floor((fatte / n) * 4)]}</p>
    </>
  );
}
