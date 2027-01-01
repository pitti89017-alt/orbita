import { Icona } from '../icone';
import type { Anteprima, VoceAnteprima } from '../motore';
import { type Cosa, Mucchio, Rimasti, Titolo } from './Mucchio';
import { chiedoElimina, type Guardata, perche, riassunto } from './testi';

export type Nomi = ReadonlyMap<number, string>;
export const conNome = (voci: VoceAnteprima[], nomi: Nomi): Cosa[] => voci.map(v => ({ id: v.id, nome: nomi.get(v.id) ?? '', peso: v.peso, perche: v.salto ? perche(v.salto) : v.soloSincronizzata ? 'Ne resta solo la copia sincronizzata.' : undefined }));

export const Preparo = ({ quante }: { quante: number }) => (
  <>
    <Titolo>Preparo l’anteprima</Titolo>
    <progress aria-label="Anteprima in preparazione" className="sottile" />
    <p className="text-tenue">Riguardo sul disco {quante === 1 ? 'l’elemento scelto' : 'gli elementi scelti'}, com’è adesso.</p>
  </>
);

/** Cosa si sta per spostare e cosa resta, guardato adesso sul disco. Con `prova` si guarda soltanto. */
export function Conferma({ anteprima: a, nomi, prova, guardata, nota }: { anteprima: Anteprima; nomi: Nomi; prova: boolean; guardata?: Guardata; nota?: string }) {
  const r = riassunto(a.voci, { prova, tuoi: a.tuoi, guardata });
  return (
    <>
      <Titolo>{r.titolo}</Titolo>
      {r.spazio && <p>{r.spazio}</p>}
      {nota && r.vanno.length > 0 && <p>{nota}</p>}
      {r.sole && <p className="flex gap-2"><Icona nome="avviso" className="mt-px size-[18px] text-attento" /><span>{r.sole}</span></p>}
      {r.tuoi && <p className="flex gap-2"><Icona nome="persona" className="mt-px size-[18px] text-attento" /><span>{r.tuoi}</span></p>}
      {prova && !a.pronto && <p className="flex gap-2"><Icona nome="avviso" className="mt-px size-[18px] text-attento" /><span>Orbita però non può guardare nel Cestino: così com’è adesso non sposterebbe niente.</span></p>}
      <Mucchio voci={conNome(r.vanno, nomi)} nome={prova ? 'Andrebbero nel Cestino' : 'Vanno nel Cestino'} />
      <Rimasti titolo={r.resto} voci={conNome(r.restano, nomi)} />
    </>
  );
}

/** Senza guardare nel Cestino non si potrebbe rimettere a posto: allora non si sposta. */
export const SenzaCestino = ({ mac }: { mac: boolean }) => (
  <>
    <Titolo>Orbita non può guardare nel Cestino</Titolo>
    <p>Quello che sposta lo deve poter ritrovare e rimettere a posto. Finché non può, non sposta niente.</p>
    {mac && <p>Serve l’accesso completo al disco.</p>}
  </>
);

/** Per sempre: ha la sua conferma, separata dall'altra. */
export function ConfermaElimina({ voci }: { voci: Cosa[] }) {
  const { titolo, testo } = chiedoElimina(voci);
  return (
    <>
      <Titolo>{titolo}</Titolo>
      <p id="foglio-testo">{testo}</p>
      <Mucchio voci={voci} nome="Da eliminare per sempre" />
    </>
  );
}
