import Link from 'next/link';
import type { ReactNode } from 'react';
import { Fondo, Testata } from '@/pezzi/Cornice';
import { Prova } from '@/pezzi/Prova';
import { Racconto } from '@/pezzi/Racconto';
import { Scarica } from '@/pezzi/Scarica';
import { SITO } from '@/dati';
import { almeno, PAGINA_RILASCI, ultimaVersione } from '@/versione';

export const revalidate = 300;

const Riquadro = ({ children }: { children: ReactNode }) => (
  <div className="riquadro" data-passo><div className="largo"><div className="max-w-[620px]">{children}</div></div></div>
);

/** I testi vengono dalle regole dell'app (cartella «regole»). */
const VOCI = [
  ['Cache di Chrome', 'Google Chrome', 'Le pagine già viste si ricaricano dalla rete. Password, cookie e cronologia restano.', 'g'],
  ['File temporanei', 'macOS o Windows, e le app', 'Le app li ricreano se servono.', 'g'],
  ['Pacchetti di un progetto', 'npm', 'Per riaprire il progetto devi reinstallare i pacchetti.', 'y'],
] as const;

const LIMITI = [
  ['File e cartelle tuoi', 'Sì', 'Li scegli tu, uno alla volta. Orbita non li propone tra le cose da pulire.'],
  ['Documenti, Scrivania, Download', 'Solo il contenuto', 'Le cartelle restano, quello che c’è dentro si può scegliere.'],
  ['Cartelle sincronizzate con un cloud', 'No', 'Quello che togli sparirebbe anche dagli altri computer. Se una cartella non dà segni di essere sincronizzata Orbita non può saperlo, e te lo ricorda prima di spostarla.'],
  ['Librerie di foto, chiavi di accesso, backup', 'No', 'Una cartella che ne contiene non si toglie intera: la apri e scegli il resto.'],
  ['Sistema, applicazioni e i loro dati', 'No', 'A parte le cache e gli altri scarti che Orbita riconosce. Non usa mai i poteri di amministratore.'],
] as const;

export default async function Inizio() {
  const versione = await ultimaVersione();
  const strumenti = almeno(versione, '0.5.0');
  const dati = {
    '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'Orbita', url: SITO, applicationCategory: 'UtilitiesApplication',
    operatingSystem: 'macOS 13 o successivo con Apple Silicon, Windows 10, Windows 11', inLanguage: 'it', downloadUrl: `${SITO}/#scarica`,
    ...(versione && { softwareVersion: versione }),
  };
  return (
    <>
      <Testata />
      <main id="contenuto">
        <Racconto>
          <Riquadro>
            <h1 className="titolone w-[min(7.7em,100vw-40px)]">Il tuo disco, pezzo per pezzo. <span className="piano">E cosa puoi togliere.</span></h1>
            <p className="mt-6 max-w-[34em] text-[18px] min-[800px]:max-w-[min(29em,38vw)]">Orbita legge il disco e te lo mette davanti in 3D. Per quello che si può togliere dice chi l’ha creato, quanto pesa e cosa succede se lo togli.</p>
            <div className="mt-8"><Scarica /></div>
            <p className="mt-4 text-[15px] text-tenue">Alla prima apertura il computer la blocca. <a href="#prima-apertura" className="legame text-testo">Ecco come aprirla</a></p>
          </Riquadro>
          <Riquadro>
            <h2 className="titolo">Ogni blocco è una cartella. <span className="piano">Più è largo, più pesa.</span></h2>
            <p className="mt-5 max-w-[30em]">Orbita legge nomi e dimensioni dei file, non il contenuto. Dove la pietra manca, il disco è libero.</p>
          </Riquadro>
          <Riquadro>
            <h2 className="titolo">In verde, quello che si ricrea da solo. <span className="piano">Il resto decidi tu.</span></h2>
            <p className="mt-5 max-w-[30em]">Cache e file temporanei: le app li rifanno quando servono, quindi puoi toglierli senza perdere niente di tuo.</p>
          </Riquadro>
          <Riquadro>
            <h2 className="titolo">Quello che scegli va nel Cestino. <span className="piano">Un pezzo per volta.</span></h2>
            <p className="mt-5 max-w-[30em]">Prima di spostare una cosa Orbita la ricontrolla: se vede che è in uso o che è cambiata, la lascia dov’è. Lo spazio si libera quando la elimini per sempre, con una conferma a parte.</p>
          </Riquadro>
          <Riquadro>
            <h2 className="titolo">Ci ripensi? <span className="piano">Torna al suo posto.</span></h2>
            <p className="mt-5 max-w-[30em]">Il Registro ricorda cosa hai spostato e dov’era. Finché non lo elimini per sempre, lo rimetti a posto da lì.</p>
          </Riquadro>
        </Racconto>

        <section id="prova" className="largo py-[clamp(88px,12vw,176px)]">
          <h2 className="titolo max-w-[16em]">Apri un blocco. <span className="piano">È la stessa mappa dell’app.</span></h2>
          <p className="mt-5 mb-10 max-w-[36em]">Il disco qui sotto è inventato. Il tuo lo vedi solo tu: questa pagina non legge niente dal computer.</p>
          <Prova />
        </section>

        <section className="largo pb-[clamp(88px,12vw,176px)]">
          <h2 className="titolo max-w-[17em]">Prima di togliere, sai cosa succede. <span className="piano">Sempre, scritto accanto.</span></h2>
          <div className="mt-12">
            <table role="table" aria-label="Esempi di quello che Orbita spiega" className="spiega w-full text-left align-top">
              <thead role="rowgroup" className="text-[15px] text-tenue"><tr role="row">{['Cosa', 'Chi l’ha creato', 'Se lo togli', 'Quanto è sicuro'].map((t) => <th key={t} role="columnheader" scope="col" className="pb-3 font-normal">{t}</th>)}</tr></thead>
              <tbody role="rowgroup">
                {VOCI.map(([cosa, chi, seTolgo, luce]) => (
                  <tr key={cosa} role="row" className="border-t border-riga align-top">
                    <th role="rowheader" scope="row" className="py-6 pr-8 text-[clamp(20px,1.7vw,26px)] leading-tight font-[450] tracking-[-0.03em]">{cosa}</th>
                    <td role="cell" data-voce="Chi l’ha creato" className="py-6 pr-8 text-tenue">{chi}</td>
                    <td role="cell" data-voce="Se lo togli" className="max-w-[25em] py-6 pr-8">{seTolgo}</td>
                    <td role="cell" data-voce="Quanto è sicuro" className={`py-6 whitespace-nowrap ${luce === 'g' ? 'text-luce' : 'text-attento'}`}>{luce === 'g' ? 'Si ricrea da solo' : 'Da controllare'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="mt-8 max-w-[38em] text-tenue">Con la modalità prova accesa Orbita ti mostra cosa farebbe e si ferma lì.</p>
        </section>

        {strumenti && (
          <section className="border-y border-riga bg-fondo">
            <div className="largo grid gap-x-16 gap-y-6 py-[clamp(72px,9vw,128px)] lg:grid-cols-2">
              <h2 className="titolo">Per chi sviluppa: Docker e Xcode. <span className="piano">Qui il Cestino non c’è.</span></h2>
              <div className="grid max-w-[36em] gap-4 self-end">
                <p>Immagini e cache di Docker, simulatori di Xcode: Orbita li mostra e chiede al loro programma di toglierli, uno per volta. Prima di confermare leggi cosa perdi, perché non si può annullare.</p>
                <p className="text-tenue">Quello che è in uso resta. Volumi e contenitori di Docker e backup di iPhone e iPad si vedono e basta.</p>
              </div>
            </div>
          </section>
        )}

        <section id="limiti" className="largo py-[clamp(88px,12vw,176px)]">
          <h2 className="titolo max-w-[16em]">Cosa puoi togliere <span className="piano">e cosa Orbita non tocca.</span></h2>
          <dl className="mt-12">
            {LIMITI.map(([cosa, si, perche]) => (
              <div key={cosa} className="grid gap-x-10 gap-y-1 border-t border-riga py-6 md:grid-cols-[1.1fr_0.7fr_1.7fr]">
                <dt className="font-medium">{cosa}</dt>
                <dd>{si}</dd>
                <dd className="max-w-[38em] text-tenue">{perche}</dd>
              </div>
            ))}
          </dl>
          <p className="titolo mt-[clamp(72px,9vw,128px)] max-w-[19em]">Quello che c’è sul computer resta sul computer. <span className="piano">La rete serve solo a cercare gli aggiornamenti, e si può spegnere.</span></p>
        </section>

        <section id="scarica" className="border-t border-riga bg-fondo">
          <div className="largo py-[clamp(88px,10vw,152px)]">
            <h2 className="titolo">Scarica Orbita{versione && <span className="piano">Versione {versione}</span>}</h2>
            <p className="mt-5 max-w-[36em]">Pesa meno di 10 MB e non serve un account. Dopo si aggiorna da sola.</p>

            <div id="prima-apertura" className="mt-14 grid gap-y-16 lg:grid-cols-2">
              <Sistema nome="Mac" serve="Apple Silicon (M1 o successivo), macOS 13 o successivo. Non va sui Mac con processore Intel." href="/scarica/mac" titolo="La prima volta il Mac la blocca"
                perche="Orbita non è ancora certificata da Apple. Il Mac dice che non può verificare se contiene malware: lo dice di ogni app non certificata, non perché ha trovato qualcosa."
                passi={['Apri il file scaricato e trascina Orbita in Applicazioni.', 'Apri Orbita. Quando compare l’avviso premi «Fine», non «Sposta nel Cestino».', 'Vai in Impostazioni di Sistema, Privacy e sicurezza, e scorri fino a Sicurezza.', 'Premi «Apri comunque» e conferma con la password del Mac. Il pulsante resta lì per circa un’ora: se non c’è, riprova ad aprire Orbita.']}
                fonte={['Le istruzioni di Apple', 'https://support.apple.com/it-it/guide/mac-help/mh40616/mac']} />
              <Sistema nome="Windows" serve="Windows 10 o 11. L’abbiamo provata solo su macchine virtuali, non ancora su un PC vero." href="/scarica/windows" titolo="La prima volta Windows può bloccarla"
                perche="Orbita non ha ancora la firma digitale che Windows riconosce. Può comparire la finestra «PC protetto da Windows»."
                passi={['Apri il file scaricato.', 'Se compare l’avviso, premi «Ulteriori informazioni».', 'Premi «Esegui comunque» e segui l’installazione.']}
                nota="Se in Windows 11 è attivo il Controllo intelligente delle app, può bloccarla senza darti questa scelta. In quel caso ti consigliamo di aspettare una versione firmata, non di spegnere la protezione."
                fonte={['Cosa dice Microsoft (in inglese)', 'https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation']} />
            </div>
            <p className="mt-16 max-w-[44em] border-t border-riga pt-6 text-tenue">Superare questi avvisi ha senso solo se ti fidi di chi ha fatto l’app. Scarica Orbita solo da qui o dalla <a className="legame text-testo" href={PAGINA_RILASCI}>pagina delle versioni su GitHub</a>. Come trattiamo i dati è scritto nella <Link className="legame text-testo" href="/privacy">pagina sulla privacy</Link>.</p>
          </div>
        </section>
      </main>
      <Fondo />
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(dati).replace(/</g, '\\u003c') }} />
    </>
  );
}

type Dati = { nome: string; serve: string; href: string; titolo: string; perche: string; passi: string[]; nota?: string; fonte: [string, string] };
const Sistema = ({ nome, serve, href, titolo, perche, passi, nota, fonte }: Dati) => (
  <div className="flex flex-col items-start lg:first:border-r lg:first:border-riga lg:first:pr-14 lg:last:pl-14">
    <h3 className="text-[clamp(28px,2.6vw,40px)] leading-none tracking-[-0.04em]">{nome}</h3>
    <p className="mt-4 max-w-[30em] text-tenue lg:min-h-[4.7em]">{serve}</p>
    <a href={href} rel="nofollow" className="bottone-primo mt-6">Scarica per {nome}</a>
    <h4 className="mt-12 text-[20px] font-medium tracking-[-0.02em]">{titolo}</h4>
    <p className="mt-2 max-w-[34em]">{perche}</p>
    <ol className="mt-5 grid max-w-[34em] list-decimal gap-3 pl-6 marker:text-tenue">{passi.map(p => <li key={p} className="pl-2">{p}</li>)}</ol>
    {nota && <p className="mt-5 max-w-[34em] text-tenue">{nota}</p>}
    <a href={fonte[1]} className="legame mt-5 inline-flex min-h-11 items-center text-[15px]">{fonte[0]}</a>
  </div>
);
