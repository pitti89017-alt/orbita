import { quando } from '../disco/testi';
import type { Aggiornamenti } from '../motore';

const VERSIONI = 'github.com/pitti89017-alt/orbita/releases';

/** `riprova`: a interruttore acceso ci riprova da sola, e lo dice. Spento, non promette niente. */
const storto = (riprova: string) => ({
  rete: `Non sono riuscita a controllare: manca Internet, o GitHub non risponde come dovrebbe.${riprova && ` ${riprova} più tardi.`}`,
  firma: 'È arrivata una versione che non è firmata come le altre: non l’ho installata. Può essere un errore di chi pubblica, o un tentativo di imbroglio.',
  cartella: 'Qui Orbita non può aggiornarsi: non ha il permesso di cambiare la cartella dove si trova. Se non è in Applicazioni, spostala lì e riaprila. Se c’è già, l’ha installata un altro utente del computer, e deve aggiornarla lui.',
  installazione: `L’ultima versione nuova non si è installata.${riprova && ` ${riprova}.`} Se risuccede, scaricala da ${VERSIONI}.`,
  smesso: `L’ultima versione nuova non si è installata per due volte, e ho smesso di riprovare. Scaricala da ${VERSIONI}.`,
});

/** A che punto sono gli aggiornamenti, in una frase. */
export function racconto({ passo, controllato, daSola }: Aggiornamenti): string {
  switch (passo.fa) {
    case 'assente':
      return 'È una copia di prova: non si aggiorna da sola.';
    case 'fermo':
      return controllato === null ? 'Non ho ancora controllato se ce n’è una più nuova.' : `È la più nuova. Ultimo controllo ${quando(controllato)}.`;
    case 'cerca':
      return 'Controllo se ce n’è una più nuova.';
    case 'trovata':
      return `C’è la ${passo.nuova}.${daSola ? '' : ' Non l’ho scaricata, perché non vuoi che mi aggiorni da sola.'}`;
    case 'scarica':
      return `C’è la ${passo.nuova}. La sto scaricando.`;
    case 'pronta':
      return `La ${passo.nuova} è pronta. Si installa da sola quando chiudi Orbita.`;
    case 'non-riuscito':
      return storto(daSola ? 'Riprovo da sola' : '')[passo.perche];
  }
}

/** La scritta in fondo alla barra. Si nota solo quando c'è qualcosa da fare: se manca la rete no, passa da sé. */
export function voceNav({ versione, passo }: Aggiornamenti): { testo: string; luce: boolean } {
  if (passo.fa === 'pronta') return { testo: 'Versione nuova pronta', luce: true };
  if (passo.fa === 'non-riuscito' && passo.perche !== 'rete') return { testo: passo.perche === 'cartella' ? 'Non può aggiornarsi' : 'Non si è aggiornata', luce: true };
  return { testo: `Versione ${versione}`, luce: false };
}
