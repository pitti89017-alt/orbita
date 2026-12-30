/**
 * Rifà le immagini di riserva del disco e quella per le anteprime dei link, fotografando il sito acceso:
 * `npm run build && npm start`, poi in un altro terminale `node strumenti/foto.mjs http://localhost:3000`.
 * Serve Playwright, che non è tra le dipendenze del sito: va installato a parte.
 */
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';

const { chromium } = createRequire(import.meta.url)('playwright');
const sito = process.argv[2] ?? 'http://localhost:3000';
const [solo] = process.argv.slice(3);
const dove = n => fileURLToPath(new URL(`../${n}`, import.meta.url));
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });

async function apri(vista) {
  const p = await browser.newPage(vista);
  await p.addInitScript(() => {
    // Qui il 3D lo può fare anche il processore: serve l'immagine, non la velocità.
    const prende = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (tipo, opzioni) { return prende.call(this, tipo, opzioni && { ...opzioni, failIfMajorPerformanceCaveat: false }); };
  });
  await p.goto(sito);
  await p.waitForSelector('[data-pronto=si]', { timeout: 30_000 });
  await p.addStyleTag({ content: '.riquadro,header,.scritta,.palco p{opacity:0!important} html{scroll-behavior:auto!important}' });
  return p;
}
const vai = async (p, i) => {
  await p.evaluate(i => scrollTo(0, document.querySelectorAll('[data-passo]')[i].offsetTop), i);
  await p.waitForTimeout(5000);
};

if (solo !== 'link')
  await Promise.all([['', { viewport: { width: 1440, height: 900 } }], ['-stretto', { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 }]].map(async ([nome, vista]) => {
    const p = await apri(vista);
    for (let i = 0; i < 5; i++) {
      await vai(p, i);
      await sharp(await p.screenshot({ timeout: 60_000 })).webp({ quality: 78 }).toFile(dove(`public/disco/${i}${nome}.webp`));
    }
  }));
if (solo !== 'disco') {
  const p = await apri({ viewport: { width: 1200, height: 630 } });
  await p.addStyleTag({ content: '.riquadro:first-child{opacity:1!important}.riquadro:first-child p,.riquadro:first-child .bottone,.riquadro:first-child .bottone-primo{display:none}.riquadro:first-child>div{padding-bottom:56px!important}' });
  await vai(p, 0);
  await sharp(await p.screenshot({ timeout: 60_000 })).jpeg({ quality: 86 }).toFile(dove('src/app/opengraph-image.jpg'));
}
await browser.close();
