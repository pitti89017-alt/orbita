import type { Metadata } from 'next';
import type { ReactNode } from 'react';
import { TITOLARE } from '@/dati';
import { Fondo, Testata } from '@/pezzi/Cornice';

export const metadata: Metadata = { title: 'Privacy', description: 'Quali dati trattano il sito e l’app Orbita, e quali no.', alternates: { canonical: '/privacy' } };

const Parte = ({ titolo, children }: { titolo: string; children: ReactNode }) => (
  <section className="grid gap-x-16 gap-y-4 border-t border-riga py-10 md:grid-cols-[1fr_2fr]">
    <h2 className="text-[24px] leading-tight tracking-[-0.03em]">{titolo}</h2>
    <div className="grid max-w-[40em] gap-4">{children}</div>
  </section>
);
const Fuori = ({ a, children }: { a: string; children: ReactNode }) => <a href={a} className="legame">{children}</a>;

export default function Privacy() {
  return (
    <>
      <Testata />
      <main id="contenuto" className="largo pt-[clamp(140px,16vw,220px)] pb-20">
        <h1 className="titolo mb-14 max-w-[15em]">Privacy <span className="piano">Il sito non ti segue, e l’app non manda i tuoi dati.</span></h1>
        <Parte titolo="Chi risponde dei dati">
          {TITOLARE ? <p><Fuori a="https://pietro-sarti-portfolio.vercel.app">{TITOLARE.nome}</Fuori>, {TITOLARE.contatto.includes('@') ? <Fuori a={`mailto:${TITOLARE.contatto}`}>{TITOLARE.contatto}</Fuori> : TITOLARE.contatto}</p> : <p className="text-attento">[Da completare prima di pubblicare: nome e contatto di chi risponde del sito]</p>}
        </Parte>
        <Parte titolo="Quando visiti il sito">
          <p>Il sito non usa cookie, non fa statistiche sulle visite e non carica niente da altri siti. Non ci sono moduli né account.</p>
          <p>Il sito è ospitato da Vercel Inc. Come ogni server, per mandarti le pagine riceve l’indirizzo IP, il tipo di browser e l’ora della richiesta, e li usa anche per la sicurezza del servizio. La base è il legittimo interesse a far funzionare e proteggere il sito. Vercel ha sede negli Stati Uniti: tempi di conservazione e garanzie per il trasferimento sono nella sua <Fuori a="https://vercel.com/legal/privacy-policy">informativa</Fuori>.</p>
        </Parte>
        <Parte titolo="Quando scarichi Orbita">
          <p>Il file sta su GitHub, che fa parte di Microsoft e ha sede negli Stati Uniti. Quando premi il pulsante il tuo browser si collega a GitHub, che riceve il tuo indirizzo IP. Prima del clic non parte nessun collegamento. Vale l’<Fuori a="https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement">informativa di GitHub</Fuori>.</p>
        </Parte>
        <Parte titolo="Quando usi l’app">
          <p>Orbita legge nomi, dimensioni e date dei file. Queste informazioni restano sul computer, in una cartella che può leggere solo il tuo utente, e a noi non arriva niente.</p>
          <p>L’app usa la rete solo per cercare e scaricare gli aggiornamenti da GitHub, che anche in questo caso riceve l’indirizzo IP. Puoi spegnerli aprendo il numero di versione in fondo alla barra laterale.</p>
        </Parte>
        <Parte titolo="I tuoi diritti">
          <p>Puoi chiedere di vedere, correggere o cancellare i dati che ti riguardano, di limitarne l’uso, e puoi opporti. Scrivi al contatto qui sopra. Puoi anche rivolgerti al <Fuori a="https://www.garanteprivacy.it">Garante per la protezione dei dati personali</Fuori>.</p>
        </Parte>
        <p className="border-t border-riga pt-6 text-[15px] text-tenue">Aggiornata il 30 dicembre 2026</p>
      </main>
      <Fondo />
    </>
  );
}
