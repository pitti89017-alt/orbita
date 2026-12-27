/* Dati di ESEMPIO per la prova grafica: nessun valore viene da un computer reale.
   Dove Mac e Windows sono diversi, il testo è una coppia ['Mac', 'Windows']. */
const CAPACITA = 494.4;

const LIVELLI = {
  g: { nome: 'Si ricrea da solo', icona: 'ok' },
  y: { nome: 'Da controllare', icona: 'avviso' },
  r: { nome: 'File tuo', icona: 'persona' },
  b: { nome: 'Di sistema', icona: 'lucchetto' },
};

const cartella = (id, nome, figli, altro = {}) => ({ id, nome, figli, ...altro });
const voce = (id, nome, gb, altro = {}) => ({ id, nome, gb, ...altro });
/* Divide un peso in parti con nomi veri, per esempio i mesi di un anno di foto. */
const parti = (id, nome, gb, elenco, altro = {}) => {
  const tot = elenco.reduce((s, [, p]) => s + p, 0);
  return cartella(id, nome, elenco.map(([n, p], i) => voce(`${id}-${i}`, n, gb * p / tot)), altro);
};
const MESI = ['gennaio', 'febbraio', 'marzo', 'aprile', 'maggio', 'giugno', 'luglio', 'agosto', 'settembre', 'ottobre', 'novembre', 'dicembre'];
const anno = (n, gb, pesi) => parti('foto' + n, String(n), gb, pesi.map((p, i) => [`${MESI[i]} ${n}`, p]), { icona: 'foto' });

const RIPARTE = 'L’app la ricrea alla prossima apertura, che può essere un po’ più lenta.';
const SITI = 'Le pagine già viste si ricaricano dalla rete. Password, cookie e cronologia restano.';
const RISCARICA = 'I pacchetti si scaricano di nuovo quando servono.';

const DISCO = cartella('disco', ['Macintosh HD', 'Windows (C:)'], [
  cartella('doc', 'Documenti e foto', [
    cartella('foto', ['Libreria di Foto', 'Immagini'], [
      anno(2026, 18.2, [4, 2, 5, 9, 6, 14, 22, 31, 8, 5, 3, 7]),
      anno(2025, 24.6, [3, 6, 4, 7, 11, 9, 26, 34, 12, 4, 2, 9]),
      anno(2024, 19.9, [2, 3, 8, 5, 7, 16, 19, 23, 6, 9, 3, 6]),
      anno(2023, 12.3, [1, 2, 2, 6, 5, 8, 15, 17, 4, 3, 2, 5]),
      anno(2022, 8.8, [2, 1, 3, 4, 3, 7, 9, 13, 5, 2, 1, 3]),
      anno(2021, 6.4, [1, 1, 2, 2, 4, 5, 8, 9, 3, 2, 1, 2]),
    ], { icona: 'foto', via: ['~/Pictures', '%USERPROFILE%\\Pictures'] }),
    cartella('video', ['Filmati', 'Video'], [
      voce('v1', 'Compleanno nonna 4K.mov', 8.6, { icona: 'video', mod: '7 mesi fa', file: 'video' }),
      voce('v2', 'Lago di Braies drone.mp4', 6.9, { mini: 'c', mod: '4 mesi fa', file: 'video' }),
      voce('v3', 'Islanda cascata.mov', 5.2, { mini: 'a', mod: '1 anno fa', file: 'video' }),
      voce('v4', 'Alba dal rifugio.mp4', 4.1, { mini: 'b', mod: '2 anni fa', file: 'video' }),
      voce('v5', 'Bosco in autunno.mov', 3.4, { mini: 'd', mod: '2 anni fa', file: 'video' }),
      voce('v6', 'Registrazione schermo 2026-03-11.mov', 3.1, { icona: 'video', mod: '9 mesi fa', file: 'video', liv: 'y', se: 'Non ne risulta una copia altrove. Guardala prima di decidere.' }),
      parti('v7', 'GoPro Elba', 5.7, [['GX010412.MP4', 4], ['GX010413.MP4', 3], ['GX010418.MP4', 3], ['GX010420.MP4', 2], ['GX010421.MP4', 1]]),
    ], { icona: 'video', via: ['~/Movies', '%USERPROFILE%\\Videos'] }),
    voce('iphone', ['Backup di iPhone', 'Backup di iPhone'], 15.3, { icona: 'telefono', mod: '3 mesi fa', chi: ['Finder', 'Dispositivi Apple'], file: 'altro', via: ['~/Library/Application Support/MobileSync/Backup', '%APPDATA%\\Apple Computer\\MobileSync\\Backup'], se: 'Perdi questo backup. Se il telefono si rompe non puoi ripristinarlo da qui.' }),
    parti('docu', 'Documenti', 6.7, [['Università', 23], ['Scansioni casa', 16], ['Tesi', 12], ['Fatture', 9], ['Modelli 3D', 7]], { via: ['~/Documents', '%USERPROFILE%\\Documents'] }),
    parti('musica', 'Musica', 4.8, [['GarageBand', 22], ['Registrazioni', 15], ['Album', 11]], { icona: 'audio', via: ['~/Music', '%USERPROFILE%\\Music'] }),
  ]),
  cartella('giochi', 'Giochi', [
    parti('civ', 'Civilization VI', 19.2, [['Assets', 11], ['DLC', 6], ['Base', 2]], { liv: 'y', logo: 'steam', chi: 'Steam', mod: '14 mesi fa', se: 'Per rigiocarci va scaricato di nuovo. I salvataggi restano.' }),
    parti('nms', 'No Man’s Sky', 17.4, [['PCBANKS', 14], ['MOVIES', 2], ['altro', 1]], { liv: 'y', logo: 'steam', chi: 'Steam', mod: 'ieri', se: 'Per rigiocarci va scaricato di nuovo. I salvataggi restano.' }),
    parti('cit', 'Cities: Skylines', 13.8, [['Data', 9], ['Files', 4]], { liv: 'y', logo: 'steam', chi: 'Steam', mod: '8 mesi fa', se: 'Per rigiocarci va scaricato di nuovo. Mod e città salvate restano.' }),
    parti('had', 'Hades', 9.6, [['Content', 9], ['Binaries', 1]], { liv: 'y', logo: 'steam', chi: 'Steam', mod: '3 settimane fa', se: 'Per rigiocarci va scaricato di nuovo. I salvataggi restano.' }),
    parti('dis', 'Disco Elysium', 9.1, [['Data', 8], ['altro', 1]], { liv: 'y', logo: 'steam', chi: 'Steam', mod: '2 anni fa', se: 'Per rigiocarci va scaricato di nuovo. I salvataggi restano.' }),
    voce('salva', 'Salvataggi e mod', 2.1, { icona: 'giochi', mod: 'ieri', se: 'I salvataggi non si recuperano se non hai una copia nel cloud.' }),
  ], { via: ['~/Library/Application Support/Steam/steamapps/common', 'C:\\Program Files (x86)\\Steam\\steamapps\\common'] }),
  cartella('app', ['Applicazioni', 'App installate'], [
    parti('xcode', ['Xcode', 'Visual Studio'], 14.9, [['Platforms', 8], ['Toolchains', 4], ['altro', 2]], { logo: ['xcode', 'visualstudio'], mod: 'ieri' }),
    voce('premiere', 'Adobe Premiere Pro', 8.9, { logo: 'premiere', mod: '5 mesi fa' }),
    voce('photoshop', 'Adobe Photoshop', 6.2, { logo: 'photoshop', mod: '2 settimane fa' }),
    voce('lightroom', 'Adobe Lightroom', 3.6, { logo: 'lightroom', mod: '7 mesi fa' }),
    voce('docker', 'Docker', 2.3, { logo: 'docker', mod: 'oggi' }),
    voce('chrome', 'Google Chrome', 1.4, { logo: 'chrome', mod: 'oggi' }),
    voce('blender', 'Blender', 1.3, { logo: 'blender', mod: '1 anno fa' }),
    voce('teams', 'Microsoft Teams', 1.3, { logo: 'teams', mod: '3 mesi fa' }),
    voce('code', 'Visual Studio Code', 0.93, { logo: 'vscode', mod: 'oggi' }),
    voce('onedrive', 'OneDrive', 0.62, { logo: 'onedrive', mod: 'oggi' }),
    voce('notion', 'Notion', 0.61, { logo: 'notion', mod: 'ieri' }),
    voce('slack', 'Slack', 0.55, { logo: 'slack', mod: 'oggi' }),
    voce('postman', 'Postman', 0.52, { logo: 'postman', mod: '11 mesi fa' }),
    voce('discord', 'Discord', 0.48, { logo: 'discord', mod: '4 giorni fa' }),
    voce('firefox', 'Firefox', 0.46, { logo: 'firefox', mod: '1 mese fa' }),
    voce('zoom', 'Zoom', 0.44, { logo: 'zoom', mod: '6 mesi fa' }),
    voce('obsidian', 'Obsidian', 0.42, { logo: 'obsidian', mod: 'ieri' }),
    voce('spotify', 'Spotify', 0.42, { logo: 'spotify', mod: 'oggi' }),
    voce('figma', 'Figma', 0.39, { logo: 'figma', mod: '5 giorni fa' }),
    voce('whatsapp', 'WhatsApp', 0.38, { logo: 'whatsapp', mod: 'oggi' }),
    voce('telegram', 'Telegram', 0.29, { logo: 'telegram', mod: '2 giorni fa' }),
  ], { liv: 'y', app: true, via: ['/Applications', null], se: 'Per usarla di nuovo va reinstallata. I documenti che hai creato restano.' }),
  cartella('dev', 'Sviluppo', [
    cartella('dock', 'Docker', [
      voce('vol', 'Volumi', 10.1, { logo: 'docker', chi: 'Docker', mod: 'oggi', se: 'Possono contenere database che non esistono altrove.' }),
      voce('img', 'Immagini non usate', 8.3, { liv: 'y', logo: 'docker', chi: 'Docker', mod: '2 mesi fa', se: 'Vanno scaricate o ricostruite al prossimo avvio dei container.' }),
    ], { logo: 'docker', via: ['~/Library/Containers/com.docker.docker', '%LOCALAPPDATA%\\Docker'] }),
    cartella('prog', 'Progetti', [
      parti('sorg', 'Sorgenti', 4.6, [['sito-studio', 12], ['orbita', 10], ['app-ricette', 8], ['appunti-corso', 6], ['script', 4]]),
      voce('target', 'gestionale/target', 3.6, { liv: 'y', logo: 'rust', chi: 'Cargo', mod: '4 mesi fa', se: 'La prossima compilazione riparte da zero.' }),
      voce('nm1', 'negozio-vecchio/node_modules', 2.1, { liv: 'y', icona: 'pacco', chi: 'npm', mod: '10 mesi fa', se: 'Per riaprire il progetto devi reinstallare i pacchetti.' }),
      voce('nm2', 'sito-prova/node_modules', 1.4, { liv: 'y', icona: 'pacco', chi: 'npm', mod: '1 anno fa', se: 'Per riaprire il progetto devi reinstallare i pacchetti.' }),
      voce('nm3', 'app-meteo/node_modules', 1.1, { liv: 'y', icona: 'pacco', chi: 'npm', mod: '7 mesi fa', se: 'Per riaprire il progetto devi reinstallare i pacchetti.' }),
    ], { icona: 'codice', via: ['~/Progetti', '%USERPROFILE%\\Progetti'] }),
    voce('sim', ['Simulatori di Xcode', 'Emulatori Android'], 9.3, { liv: 'y', logo: ['xcode', 'android'], chi: ['Xcode', 'Android Studio'], mod: '5 mesi fa', via: ['~/Library/Developer/CoreSimulator/Devices', '%USERPROFILE%\\.android\\avd'], se: 'Perdi le app e i dati di prova dentro questi dispositivi.' }),
    voce('derived', ['Xcode DerivedData', 'Pacchetti NuGet'], 6.8, { liv: 'g', logo: ['xcode', 'dotnet'], chi: ['Xcode', '.NET'], mod: 'ieri', via: ['~/Library/Developer/Xcode/DerivedData', '%USERPROFILE%\\.nuget\\packages'], se: ['Xcode ricompila i progetti alla prossima apertura.', RISCARICA] }),
    voce('gradle', 'Cache di Gradle', 2.4, { liv: 'g', logo: 'gradle', chi: 'Gradle', mod: '2 mesi fa', via: ['~/.gradle/caches', '%USERPROFILE%\\.gradle\\caches'], se: RISCARICA }),
    voce('npm', 'Cache di npm', 1.9, { liv: 'g', icona: 'pacco', chi: 'npm', mod: 'oggi', via: ['~/.npm/_cacache', '%LOCALAPPDATA%\\npm-cache'], se: RISCARICA }),
    voce('cargo', 'Registro di Cargo', 0.9, { liv: 'g', logo: 'rust', chi: 'Cargo', mod: '4 giorni fa', via: ['~/.cargo/registry', '%USERPROFILE%\\.cargo\\registry'], se: RISCARICA }),
    voce('pip', 'Cache di pip', 0.7, { liv: 'g', icona: 'pacco', chi: 'pip', mod: '1 mese fa', via: ['~/Library/Caches/pip', '%LOCALAPPDATA%\\pip\\Cache'], se: RISCARICA }),
  ]),
  cartella('down', 'Download', [
    voce('d1', 'Foto matrimonio Marco e Anna.zip', 7.4, { icona: 'zip', mod: '5 mesi fa', file: 'archivi', se: 'Accanto c’è la cartella già estratta, ma controlla che sia completa.' }),
    voce('d2', ['DaVinci_Resolve_Mac.zip', 'DaVinci_Resolve_Windows.zip'], 5.1, { icona: 'zip', mod: '1 anno fa', file: 'archivi', se: 'È un programma di installazione. Si può riscaricare dal sito.' }),
    voce('d3', 'wetransfer_montaggio-finale.zip', 4.9, { icona: 'zip', mod: '8 mesi fa', file: 'archivi', se: 'I link di WeTransfer scadono: se ti serve ancora, tienilo.' }),
    parti('d4', 'Corso di fotografia', 3.6, [['Lezione 1.mp4', 5], ['Lezione 2.mp4', 4], ['Lezione 3.mp4', 4], ['Dispense', 1]], { mod: '2 anni fa', se: 'Se non ne hai un’altra copia, va scaricato di nuovo.' }),
    voce('d5', ['ubuntu-24.04.3-live-server-arm64.iso', 'ubuntu-24.04.3-live-server-amd64.iso'], 3.0, { icona: 'hd', mod: '6 mesi fa', file: 'archivi', se: 'Si può riscaricare dal sito di Ubuntu.' }),
    voce('d6', ['Docker.dmg', 'Docker Desktop Installer.exe'], 0.58, { icona: 'installer', mod: '2 mesi fa', se: 'Docker resta installato. Perdi solo il file per reinstallarlo.' }),
    voce('d7', ['blender-4.2.3-macos-arm64.dmg', 'blender-4.2.3-windows-x64.msi'], 0.33, { icona: 'installer', mod: '1 anno fa', se: 'Blender resta installato. Perdi solo il file per reinstallarlo.' }),
    voce('d8', 'PDF e documenti', 0.9, { liv: 'r', icona: 'pdf', mod: 'ieri' }),
  ], { liv: 'y', chi: 'Scaricato da te', via: ['~/Downloads', '%USERPROFILE%\\Downloads'] }),
  cartella('sis', 'Sistema', [
    parti('os', ['macOS', 'Windows'], 11.6, [['System', 8], ['usr', 2], ['bin', 1]], { icona: 'hd' }),
    voce('lib', ['Library', 'WinSxS'], 6.2, { chi: ['macOS', 'Windows'], se: ['Contiene parti di sistema e delle app. Non si tocca a mano.', 'Si riduce solo con lo strumento ufficiale DISM. Non si tocca a mano.'] }),
    voce('swap', ['Memoria virtuale', 'File di paging'], 4.0, { icona: 'processore', chi: ['macOS', 'Windows'], se: 'Il sistema la usa quando la memoria è piena e la gestisce da solo.' }),
    voce('tm', ['Istantanee di Time Machine', 'Punti di ripristino'], 2.6, { icona: 'tempo', chi: ['Time Machine', 'Windows'], se: 'Servono per tornare indietro dopo un problema. Il sistema le elimina da solo se manca spazio.' }),
  ], { liv: 'b' }),
  cartella('cache', 'Cache e temporanei', [
    voce('c-spotify', 'Cache di Spotify', 4.2, { logo: 'spotify', chi: 'Spotify', di: 'spotify', mod: 'oggi', via: ['~/Library/Caches/com.spotify.client', '%LOCALAPPDATA%\\Spotify\\Storage'], se: 'I brani già ascoltati si riscaricano. Playlist e account restano.' }),
    voce('c-premiere', 'Cache multimediale di Premiere', 3.4, { logo: 'premiere', chi: 'Adobe Premiere Pro', di: 'premiere', mod: '5 mesi fa', via: ['~/Library/Application Support/Adobe/Common/Media Cache Files', '%APPDATA%\\Adobe\\Common\\Media Cache Files'], se: 'Premiere la rigenera quando riapri un progetto. I progetti restano.' }),
    voce('c-chrome', 'Cache di Chrome', 3.1, { logo: 'chrome', chi: 'Google Chrome', di: 'chrome', mod: 'oggi', via: ['~/Library/Caches/Google/Chrome', '%LOCALAPPDATA%\\Google\\Chrome\\User Data\\Default\\Cache'], se: SITI }),
    voce('c-safari', ['Cache di Safari', 'Cache di Edge'], 1.7, { logo: ['safari', 'edge'], chi: ['Safari', 'Microsoft Edge'], mod: 'oggi', via: ['~/Library/Caches/com.apple.Safari', '%LOCALAPPDATA%\\Microsoft\\Edge\\User Data\\Default\\Cache'], se: SITI }),
    voce('temp', 'File temporanei', 1.6, { icona: 'file', chi: ['macOS e app', 'Windows e app'], mod: '3 giorni fa', via: ['$TMPDIR', '%TEMP%'], se: 'Non perdi nulla. Quelli in uso vengono saltati.' }),
    voce('shader', 'Cache degli shader', 1.3, { logo: 'steam', chi: 'Steam', mod: 'ieri', via: ['~/Library/Application Support/Steam/steamapps/shadercache', 'C:\\Program Files (x86)\\Steam\\steamapps\\shadercache'], se: 'I giochi la ricreano. Il primo avvio può essere più lento.' }),
    voce('c-teams', 'Cache di Teams', 1.2, { logo: 'teams', chi: 'Microsoft Teams', di: 'teams', mod: '3 mesi fa', via: ['~/Library/Containers/com.microsoft.teams2', '%LOCALAPPDATA%\\Packages\\MSTeams_8wekyb3d8bbwe\\LocalCache'], se: RIPARTE }),
    voce('c-slack', 'Cache di Slack', 0.9, { logo: 'slack', chi: 'Slack', di: 'slack', mod: 'oggi', via: ['~/Library/Application Support/Slack/Cache', '%APPDATA%\\Slack\\Cache'], se: RIPARTE }),
    voce('c-firefox', 'Cache di Firefox', 0.8, { logo: 'firefox', chi: 'Firefox', di: 'firefox', mod: '1 mese fa', via: ['~/Library/Caches/Firefox', '%LOCALAPPDATA%\\Mozilla\\Firefox\\Profiles'], se: SITI }),
    voce('c-discord', 'Cache di Discord', 0.7, { logo: 'discord', chi: 'Discord', di: 'discord', mod: '4 giorni fa', via: ['~/Library/Application Support/discord/Cache', '%APPDATA%\\discord\\Cache'], se: RIPARTE }),
    voce('c-code', 'Cache di VS Code', 0.6, { logo: 'vscode', chi: 'Visual Studio Code', di: 'code', mod: 'oggi', via: ['~/Library/Application Support/Code/CachedData', '%APPDATA%\\Code\\CachedData'], se: RIPARTE }),
    voce('log', ['Log vecchi', 'Rapporti di crash'], 0.5, { icona: 'log', chi: 'Varie app', mod: '1 settimana fa', via: ['~/Library/Logs', '%LOCALAPPDATA%\\CrashDumps'], se: 'Perdi i dettagli di errori passati.' }),
  ], { liv: 'g' }),
  cartella('boh', 'Non spiegato', [
    voce('perm', 'Cartelle senza permesso', 4.9, { icona: 'lucchetto', se: 'Orbita non può leggerle con i permessi attuali.' }),
    voce('scarto', 'Differenza con il sistema', 1.8, { icona: 'info', se: 'È lo scarto tra la somma dei file e quello che dichiara il sistema.' }),
  ], { liv: 'b' }),
], { icona: 'hd' });

/* Il Cestino compare nella mappa solo quando contiene qualcosa. */
const CESTINO = { id: 'cestino', nome: 'Cestino', icona: 'cestino', liv: 'b', gb: 0, se: 'Occupa ancora spazio finché non lo svuoti.' };

const NODI = {};
(function collega(n, su, prof) {
  Object.assign(n, { su, prof });
  NODI[n.id] = n;
  for (const c of ['liv', 'chi', 'mod', 'se', 'app']) if (n[c] === undefined && su) n[c] = su[c];
  (n.figli || []).forEach(f => collega(f, n, prof + 1));
})(DISCO, null, 0);
CESTINO.su = DISCO; CESTINO.prof = 1; NODI.cestino = CESTINO;
DISCO.figli.push(CESTINO);
/* Se non è detto altro, un file è dell'utente. */
Object.values(NODI).forEach(n => { n.liv = n.liv || 'r'; if (n.liv === 'r' && n.mod && !n.se) n.se = 'È un file tuo. Se non ne hai una copia altrove, lo perdi quando svuoti il Cestino.'; n.di = n.di || null; });
/* Una cartella con voci di livello diverso non ha un livello unico. */
(function misto(n) {
  if (!n.figli) return new Set([n.liv]);
  const s = new Set(n.figli.filter(f => f.id !== 'cestino').flatMap(f => [...misto(f)]));
  n.misto = s.size > 1;
  if (s.size === 1) n.liv = [...s][0];
  return s;
})(DISCO);
