import { useCallback, useState } from 'react';

/** La scelta resta sul computer, nella memoria della finestra. */
const RICORDO = 'modalita-prova';

export type Prova = { accesa: boolean; cambia: () => void };

/** La modalità prova vale per tutta l'app: accesa, non si sposta e non si elimina niente. */
export function useProva(): Prova {
  const [accesa, setAccesa] = useState(() => {
    try {
      return localStorage.getItem(RICORDO) === 'si';
    } catch {
      return false;
    }
  });
  const cambia = useCallback(() => setAccesa(a => {
    try {
      localStorage.setItem(RICORDO, a ? 'no' : 'si');
    } catch {
      // Senza memoria la scelta vale finché la finestra è aperta.
    }
    return !a;
  }), []);
  return { accesa, cambia };
}
