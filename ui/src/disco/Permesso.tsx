import { useEffect, useRef } from 'react';

/** Come dare a Orbita l'Accesso completo al disco. Solo su macOS: su Windows non c'è un permesso simile da dare. */
export function Permesso({ chiudi }: { chiudi: () => void }) {
  const foglio = useRef<HTMLDialogElement>(null);
  useEffect(() => foglio.current?.showModal(), []);
  return (
    <dialog ref={foglio} onClose={chiudi} aria-labelledby="permesso" className="foglio">
      <h2 id="permesso" className="text-2xl leading-[1.18] font-[450] tracking-[-0.035em]">Dare a Orbita l’accesso completo al disco</h2>
      <ol className="grid list-decimal gap-[5px] pl-5">
        <li>Apri Impostazioni di Sistema.</li>
        <li>Vai in Privacy e sicurezza, poi Accesso completo al disco.</li>
        <li>Attiva Orbita. Se non è nell’elenco, aggiungila con il pulsante +.</li>
        <li>Chiudi Orbita e riaprila.</li>
        <li>Analizza di nuovo il disco.</li>
      </ol>
      <p>Senza permesso Orbita funziona lo stesso, ma non sa cosa c’è in quelle cartelle. Qualcuna resta protetta anche con il permesso.</p>
      <form method="dialog" className="mt-2 flex justify-end"><button className="bottone-primo" autoFocus>Ho capito</button></form>
    </dialog>
  );
}
