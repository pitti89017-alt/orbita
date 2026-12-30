// Copiato da ui/src con «npm run mappa»: non modificare qui.
export type Livello = 'verde' | 'giallo' | 'rosso' | 'bloccato';

export type VoceVista = {
  /** Manca se la voce non si può aprire né indicare. */
  id: number | null;
  genere: 'disco' | 'gruppo' | 'cartella' | 'file' | 'altri-file' | 'altri-elementi' | 'volume' | 'non-spiegato';
  chiave: string | null;
  nome: string;
  /** Byte occupati sul disco. */
  peso: number;
  /** Somma delle dimensioni dei file. */
  logica: number;
  condivisa: number;
  file: number;
  cartelle: number;
  soloCloud: number;
  modificata: number | null;
  lettura: 'completa' | 'in-parte' | 'chiusa' | 'protetta' | 'solo-cloud' | null;
  /** Manca se dentro ci sono voci di livello diverso. */
  livello: Livello | null;
  /** Byte che si ricreano da soli, tra quelli che pesa. */
  verdi: number;
  /** Byte da controllare uno per uno. */
  gialli: number;
  elementi: number;
  haFigli: boolean;
  figli: VoceVista[];
};
