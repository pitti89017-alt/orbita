import { quando } from '../disco/testi';
import type { Aggiornamenti } from '../motore';

const STORTO = {
  rete: 'Non sono riuscita a controllare: GitHub non risponde. Riprovo da sola più tardi.',
  firma: 'È arrivata una versione che non è firmata come le altre: non l’ho installata. Può essere un errore di chi pubblica, o un tentativo di imbroglio.',
  cartella: 'Da dove si trova, Orbita non può aggiornarsi. Spostala nella cartella Applicazioni e riaprila.',
  installazione: 'L’ultima versione nuova non si è installata. Riprovo da sola. Se risuccede, scaricala da github.com/pitti89017-alt/orbita/releases.',
};

/** A che punto sono gli aggiornamenti, in una frase. */
export function racconto({ passo, controllato }: Aggiornamenti): string {
  switch (passo.fa) {
    case 'assente':
      return 'È una copia di prova: non si aggiorna da sola.';
    case 'fermo':
      return controllato === null ? 'Non ho ancora controllato se ce n’è una più nuova.' : `È la più nuova. Ultimo controllo ${quando(controllato)}.`;
    case 'cerca':
      return 'Controllo se ce n’è una più nuova.';
    case 'scarica':
      return `C’è la ${passo.nuova}. La sto scaricando.`;
    case 'pronta':
      return `La ${passo.nuova} è pronta. Si installa da sola quando chiudi Orbita.`;
    case 'non-riuscito':
      return STORTO[passo.perche];
  }
}

/** La scritta in fondo alla barra. Si nota solo quando c'è qualcosa da fare. */
export const voceNav = ({ versione, passo }: Aggiornamenti) =>
  passo.fa === 'pronta' ? { testo: 'Versione nuova pronta', luce: true } : { testo: `Versione ${versione}`, luce: false };
