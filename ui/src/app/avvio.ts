import { useCallback, useEffect, useState } from 'react';
import { nomeVisibile, quanti } from '../disco/testi';
import * as motore from '../motore';

/** Quello che parte da solo, letto quando si apre questa parte della pagina. */
export function useAllAvvio() {
  const [letto, setLetto] = useState<motore.ElencoAvvio | null>(null);
  const [errore, setErrore] = useState<string | null>(null);
  const rileggi = useCallback(async () => {
    try {
      setLetto(await motore.avvioElenco());
      setErrore(null);
    } catch (e) {
      setErrore(String(e));
    }
  }, []);
  // Le voci si cambiano anche dalle Impostazioni: quando si torna a guardare Orbita, si rilegge.
  useEffect(() => {
    void rileggi();
    addEventListener('focus', rileggi);
    return () => removeEventListener('focus', rileggi);
  }, [rileggi]);
  return { letto, errore, rileggi };
}
export type StatoAllAvvio = ReturnType<typeof useAllAvvio>;

/** Il nome di una voce, con quello che il sistema usa se è diverso. */
export const chiE = ({ nome, etichetta }: motore.VoceAvvio) => nomeVisibile(nome === etichetta ? nome : `${nome} (${etichetta})`);

export function sottotitolo(voci: motore.VoceAvvio[], sistema: string) {
  if (!voci.length) return '';
  // Su Windows lo stato non si sa: non si conta.
  const spente = sistema === 'windows' ? 0 : voci.filter(v => v.accesa === false).length;
  return `${quanti(voci.length, 'voce', 'voci')}${spente ? `, ${quanti(spente, 'spenta', 'spente')}` : ''}.`;
}

/** Spegne o riaccende, e torna la frase da mostrare. In modalità prova non chiede niente al motore. */
export async function cambiaVoce(v: motore.VoceAvvio, elenco: number, accesa: boolean, prova: boolean, cambia = motore.avvioCambia) {
  // Si parla della voce, non dell'app: la stessa app può averne altre.
  const voce = `la voce «${chiE(v)}»`;
  const La = `La${voce.slice(2)}`;
  if (prova) return `Modalità prova: non ho cambiato niente. ${accesa ? 'Riaccenderei' : 'Spegnerei'} ${voce}, dal prossimo accesso.`;
  await cambia(elenco, v.id, accesa);
  return accesa ? `${La} è riaccesa, dal prossimo accesso. Se è spenta in Elementi login, resta spenta.` : `${La} è spenta, dal prossimo accesso. Quello che è aperto adesso resta aperto.`;
}
