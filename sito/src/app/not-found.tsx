import Link from 'next/link';
import { Fondo, Testata } from '@/pezzi/Cornice';

export default function NonTrovata() {
  return (
    <>
      <Testata />
      <main id="contenuto" className="largo flex min-h-[80svh] flex-col items-start justify-end pb-20">
        <h1 className="titolo">Questa pagina non c’è. <span className="piano">Il resto è al suo posto.</span></h1>
        <Link href="/" className="bottone mt-8">Torna all’inizio</Link>
      </main>
      <Fondo />
    </>
  );
}
