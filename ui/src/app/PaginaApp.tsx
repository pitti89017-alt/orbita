import { type ComponentProps, type ReactNode, useState } from 'react';
import { AllAvvio } from './AllAvvio';
import { useAllAvvio } from './avvio';
import { Installate } from './Installate';

type Props = Omit<ComponentProps<typeof Installate>, 'parti'> & { /** Il Registro ha una riga in più. */ cambiato: () => void };

const PARTI = [['installate', 'Installate'], ['avvio', 'All’avvio']] as const;
type Parte = (typeof PARTI)[number][0];

/** La pagina «App»: quelle installate, e quello che parte da solo. */
export function PaginaApp({ cambiato, ...props }: Props) {
  const [parte, setParte] = useState<Parte>('installate');
  const [scelta, setScelta] = useState(false);
  const parti = (
    <div className="scelte" role="group" aria-label="Cosa vedere">
      {PARTI.map(([id, nome]) => (
        // Le due parti si montano da capo: chi ha scelto con la tastiera ritrova il fuoco qui.
        <button key={id} type="button" className="px-3" aria-pressed={id === parte} autoFocus={scelta && id === parte} onClick={() => { setParte(id); setScelta(true); }}>{nome}</button>
      ))}
    </div>
  );
  return parte === 'installate' ? <Installate {...props} parti={parti} /> : <DiAvvio prova={props.prova} parti={parti} cambiato={cambiato} />;
}

function DiAvvio(props: { prova: Props['prova']; parti: ReactNode; cambiato: () => void }) {
  return <AllAvvio avvio={useAllAvvio()} {...props} />;
}
