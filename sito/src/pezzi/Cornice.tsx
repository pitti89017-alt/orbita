import Link from 'next/link';
import { PAGINA_RILASCI } from '@/versione';

/** Il segno di Orbita, lo stesso dell'icona. */
const Segno = () => (
  <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" fill="none" strokeWidth="5.4">
    <path d="M12.6 4.2a7.8 7.8 0 1 1-8.4 8.4" stroke="var(--testo)" />
    <path d="M4.3 10.8a7.8 7.8 0 0 1 6.5-6.5" stroke="var(--luce)" />
  </svg>
);

export const Testata = () => (
  <header className="fixed inset-x-0 top-0 z-40 bg-[linear-gradient(var(--fondo)_66%,transparent)] pb-7 pointer-events-none *:pointer-events-auto">
    <nav aria-label="Principale" className="largo flex h-[72px] items-center gap-8 text-[15px]">
      <Link href="/" className="mr-auto flex min-h-11 items-center gap-2.5 text-[18px] font-medium tracking-[-0.02em]"><Segno />Orbita</Link>
      <Link href="/#prova" className="flex min-h-11 items-center text-tenue hover:text-testo max-md:hidden">Provala</Link>
      <Link href="/#limiti" className="flex min-h-11 items-center text-tenue hover:text-testo max-md:hidden">Cosa non tocca</Link>
      <Link href="/#prima-apertura" className="flex min-h-11 items-center text-tenue hover:text-testo max-md:hidden">Prima apertura</Link>
      <Link href="/#scarica" className="bottone min-h-11 px-5 text-[15px]">Scarica</Link>
    </nav>
  </header>
);

export const Fondo = () => (
  <footer className="border-t border-riga">
    <div className="largo flex flex-wrap items-center gap-x-8 gap-y-1 py-8 text-[15px] text-tenue">
      <p className="mr-auto">Orbita, per Mac e Windows</p>
      <Link href="/privacy" className="flex min-h-11 items-center hover:text-testo">Privacy</Link>
      <a href={PAGINA_RILASCI} className="flex min-h-11 items-center hover:text-testo">Versioni pubblicate su GitHub</a>
    </div>
  </footer>
);
