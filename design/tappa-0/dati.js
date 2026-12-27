/* Dati di ESEMPIO per la prova grafica. Nessun valore è stato letto da un computer reale. */
const TOTALE = 500;
const LIVELLI = {
  g: { nome: 'Verde', dice: 'Si ricrea da solo' },
  y: { nome: 'Giallo', dice: 'Da controllare' },
  r: { nome: 'Rosso', dice: 'Dati tuoi' },
  b: { nome: 'Bloccato', dice: 'Non eliminabile' },
  m: { nome: 'Più livelli', dice: 'Contiene voci diverse' },
};
const f = (id, n, gb, lv, extra = {}) => ({ id, n, gb, lv, ...extra });
const DISCO = { id: 'disco', n: 'Disco', kids: [
  { id: 'sistema', n: 'Sistema', kids: [
    f('win', 'Windows', 38.6, 'b'),
    f('comp', 'Archivio componenti', 11.2, 'b', { via: 'C:\\Windows\\WinSxS', chi: 'Windows', se: 'Si riduce solo con lo strumento ufficiale DISM. A mano non si tocca.' }),
    f('iber', 'File di ibernazione', 12.5, 'b', { via: 'C:\\hiberfil.sys', chi: 'Windows', se: 'Si elimina solo disattivando l’ibernazione. Perdi anche l’avvio rapido.' }),
  ] },
  { id: 'doc', n: 'Documenti e foto', kids: [
    { id: 'foto', n: 'Foto', lv: 'r', kids: [
      f('f26', '2026', 9.4, 'r'), f('f25', '2025', 14.1, 'r'), f('f24', '2024', 11.7, 'r'), f('f23', '2023', 8.2, 'r'), f('f19', 'Dal 2019 al 2022', 9.4, 'r')] },
    f('video', 'Video di famiglia', 27.9, 'r'),
    f('docu', 'Documenti', 9.3, 'r'),
    f('iph', 'Backup iPhone', 14.2, 'r', { chi: 'Dispositivi Apple', mod: '3 mesi fa', se: 'Perdi questo backup. Se il telefono si rompe non puoi ripristinarlo da qui.' }),
  ] },
  { id: 'giochi', n: 'Giochi', kids: [
    f('g1', 'Valle d’Ombra', 48.3, 'r', { mod: 'ieri' }), f('g2', 'Rally Nord', 27.1, 'r', { mod: '5 giorni fa' }),
    f('g3', 'Isole Perdute', 16.4, 'y', { via: 'D:\\Giochi\\Isole Perdute', chi: 'Libreria giochi', mod: '14 mesi fa', se: 'Per rigiocarci devi scaricarlo di nuovo. I salvataggi restano.' }),
    f('salv', 'Salvataggi e mod', 2.4, 'r'),
    f('shad', 'Cache shader', 2.6, 'g', { via: '%LocalAppData%\\D3DSCache', chi: 'Scheda grafica', mod: 'oggi', se: 'I giochi la ricreano. Il primo avvio può essere un po’ più lento.' }),
  ] },
  { id: 'apps', n: 'App', kids: [
    f('a1', 'Suite grafica', 24.6, 'r'), f('a2', 'Montaggio video', 19.8, 'r'), f('a3', 'Posta e chat', 13.5, 'r'), f('a4', 'Altre 42 app', 15.8, 'r'), f('a5', 'Browser', 4.7, 'r')] },
  { id: 'dev', n: 'Sviluppo', kids: [
    f('vol', 'Volumi Docker', 10.1, 'r', { chi: 'Docker', se: 'Possono contenere database che non esistono altrove.' }),
    f('prog', 'Progetti', 9.2, 'r'),
    { id: 'nm', n: 'node_modules fermi', lv: 'y', via: 'C:\\Progetti', chi: 'npm', mod: 'oltre 6 mesi fa', se: 'Per riaprire il progetto devi reinstallare i pacchetti.', kids: [f('n1', 'negozio-vecchio', 3.9, 'y'), f('n2', 'sito-prova', 2.8, 'y'), f('n3', 'app-meteo', 2.2, 'y')] },
    f('build', 'Cartelle di build', 7.2, 'y', { via: 'C:\\Progetti\\*\\target, dist, .next', chi: 'Cargo, Vite, Next.js', mod: '4 mesi fa', se: 'La prossima compilazione riparte da zero.' }),
    f('pkg', 'Cache dei pacchetti', 6.3, 'g', { via: '%LocalAppData%\\npm-cache', chi: 'npm, pip, cargo', mod: 'ieri', se: 'I pacchetti si riscaricano quando servono.' }),
  ] },
  { id: 'down', n: 'Download', kids: [
    f('grandi', 'File grandi e vecchi', 6.8, 'y', { via: 'C:\\Utenti\\Tu\\Download', chi: 'Scaricati da te', mod: 'oltre 1 anno fa', se: 'Se non ne hai un’altra copia, vanno scaricati di nuovo.' }),
    f('inst', 'Installer già usati', 5.6, 'y', { via: 'C:\\Utenti\\Tu\\Download', chi: 'Scaricati da te', mod: '2 mesi fa', se: 'Le app installate restano. Perdi solo il file per reinstallarle.' }),
    f('pdf', 'PDF e documenti', 3.4, 'r'),
    f('zip', 'Archivi già estratti', 3.1, 'y', { via: 'C:\\Utenti\\Tu\\Download', chi: 'Scaricati da te', mod: '5 mesi fa', se: 'Resta la cartella estratta. È una stima, controlla prima.' }),
  ] },
  { id: 'boh', n: 'Non spiegato', kids: [
    f('perm', 'Cartelle senza permesso', 8.4, 'b', { chi: 'Altri utenti e sistema', se: 'Orbita non può leggerle senza permessi più ampi.' }),
    f('rip', 'Punti di ripristino', 4.9, 'b', { chi: 'Windows', se: 'Servono per tornare indietro dopo un problema.' }),
    f('diff', 'Differenza residua', 1.4, 'b', { chi: 'File system', se: 'È lo scarto tra la somma dei file e il totale del sistema.' }),
  ] },
  { id: 'cache', n: 'Cache e temporanei', kids: [
    f('capp', 'Cache delle app', 5.1, 'g', { via: '%LocalAppData%', chi: 'Varie app', mod: 'oggi', se: 'Le app la ricreano. Il primo avvio può essere più lento.' }),
    f('temp', 'File temporanei', 4.2, 'g', { via: '%Temp%', chi: 'Windows e app', mod: '3 giorni fa', se: 'Non perdi nulla. Quelli in uso vengono saltati.' }),
    f('cbro', 'Cache dei browser', 3.8, 'g', { via: '%LocalAppData%\\…\\Cache', chi: 'Browser', mod: 'oggi', se: 'I siti si ricaricano. Password, cookie e cronologia restano.' }),
    f('log', 'Log e rapporti di crash', 1.5, 'g', { via: '%ProgramData%\\…\\Logs', chi: 'Windows e app', mod: '1 settimana fa', se: 'Perdi i dettagli di errori vecchi.' }),
  ] },
] };
const PER_ID = {};
(function prepara(x, su) {
  x.su = su; PER_ID[x.id] = x;
  if (su && x.lv === undefined && su.lv) x.lv = su.lv;
  if (x.kids) { x.kids.forEach(k => prepara(k, x)); x.gb = +x.kids.reduce((s, k) => s + k.gb, 0).toFixed(1); }
})(DISCO, null);
DISCO.kids.forEach((c, i) => { (function giu(x) { x.cat = i; (x.kids || []).forEach(giu); })(c); });
const VOCI = [];
(function cerca(x) { if (x.se && (x.lv === 'g' || x.lv === 'y' || x.id === 'iph')) VOCI.push(x); else (x.kids || []).forEach(cerca); })(DISCO);
const somma = a => +a.reduce((s, x) => s + x.gb, 0).toFixed(1);
const VERDI = VOCI.filter(v => v.lv === 'g').sort((a, b) => b.gb - a.gb);
const GIALLI = VOCI.filter(v => v.lv === 'y').sort((a, b) => b.gb - a.gb);
const ROSSI = VOCI.filter(v => v.lv === 'r');
const quotaCat = (i, lv) => somma(VOCI.filter(v => v.cat === i && v.lv === lv));
