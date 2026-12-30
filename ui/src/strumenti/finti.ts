import type { RigaStrumento, Strumenti } from '../motore';

const riga = (id: number, r: Partial<RigaStrumento>): RigaStrumento => ({
  id, regola: 'docker-immagine', toglie: 'immagine', nota: null, livello: 'giallo', nome: 'nginx:latest', cosa: 'Immagine scaricata che nessun contenitore usa', chi: 'Docker',
  seTolgo: 'Quando ti serve va riscaricata, se è ancora dove l’hai presa.', consiglio: 'togli', perche: 'Non la usa nessun contenitore, e si può riscaricare.', quante: 1, peso: 1.9e8, stima: 'fino-a', quando: 1_790_000_000, ...r,
});

export const STRUMENTI: Strumenti = {
  lettura: 7,
  gruppi: [
    {
      chi: 'Docker', stato: 'letto', parole: '',
      righe: [
        riga(0, {}),
        riga(1, { regola: 'docker-cache', toglie: 'cache', livello: 'verde', nome: null, cosa: 'Cache delle compilazioni', seTolgo: 'La prossima volta che compili, Docker riparte da zero e ci mette di più.', perche: 'Docker la ricrea da solo.', quante: 41, peso: 3.4e9, stima: 'almeno', quando: null }),
        riga(2, { toglie: null, nota: 'piu-nomi', nome: 'app:1, app:2' }),
        riga(3, { regola: 'docker-volumi', toglie: null, livello: 'rosso', nome: null, cosa: 'Volumi', seTolgo: 'Perdi i dati che contengono, per esempio un database.', consiglio: 'tieni', perche: 'Possono essere l’unica copia. Se non ti servono, toglili da Docker.', quante: 4, peso: null, stima: null, quando: null }),
      ],
    },
    {
      chi: 'Xcode', stato: 'letto', parole: '',
      righe: [
        riga(4, { regola: 'simulatore', toglie: null, nota: 'acceso', nome: 'iPhone 17, iOS 26.5', cosa: 'Simulatore', chi: 'Xcode', seTolgo: 'Perdi le app e i dati di prova che contiene.', consiglio: 'guarda', perche: 'Toglilo se non ci provi più niente.', peso: 2.1e9, stima: null }),
        riga(5, { regola: 'sistema-simulato', toglie: 'sistema', nome: 'iOS 18.6', stima: 'almeno', cosa: 'Sistema per i simulatori', chi: 'Xcode', seTolgo: 'I suoi simulatori non si aprono finché non lo riscarichi da Xcode.', consiglio: 'guarda', perche: 'Toglilo se non provi più le app su questa versione.', peso: 7.8e9, quando: null }),
      ],
    },
    {
      chi: 'Finder', stato: 'letto', parole: '',
      righe: [riga(6, { regola: 'backup-telefoni', toglie: null, livello: 'rosso', nome: null, cosa: 'Backup di iPhone e iPad', chi: 'Finder', seTolgo: 'Se il telefono si rompe o si perde, da qui non lo puoi più ripristinare.', consiglio: 'tieni', perche: 'Possono essere l’unica copia di quello che c’è nel telefono.', quante: 2, peso: 4.1e10, stima: null, quando: null })],
    },
  ],
};
