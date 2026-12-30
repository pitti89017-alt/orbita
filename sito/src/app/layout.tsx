import type { Metadata, Viewport } from 'next';
import type { ReactNode } from 'react';
import { SITO } from '@/dati';
import './stile.css';

const descrizione = 'Orbita legge il disco del computer, lo mostra in 3D e dice cosa puoi togliere, chi l’ha creato e cosa succede se lo togli. Per Mac con Apple Silicon e Windows.';

export const metadata: Metadata = {
  metadataBase: new URL(SITO),
  title: { default: 'Orbita: guarda cosa occupa il disco e fai pulizia', template: '%s · Orbita' },
  description: descrizione,
  alternates: { canonical: '/' },
  openGraph: { type: 'website', locale: 'it_IT', siteName: 'Orbita', title: 'Il tuo disco, pezzo per pezzo.', description: descrizione, url: '/' },
  twitter: { card: 'summary_large_image' },
};
export const viewport: Viewport = { themeColor: '#121315', colorScheme: 'dark' };

export default function Pagina({ children }: { children: ReactNode }) {
  return (
    <html lang="it" data-tema="scuro" data-scroll-behavior="smooth">
      <body>
        <a href="#contenuto" className="bottone fixed top-3 left-3 z-50 -translate-y-24 bg-[#1c1d20] focus:translate-y-0">Vai al contenuto</a>
        {children}
      </body>
    </html>
  );
}
