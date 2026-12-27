/** Una cartella o un file come lo vede la mappa. */
export type Nodo = {
  id: string;
  nome: string;
  /** Peso in GB. */
  peso: number;
  /** Livello che la mappa può accendere: `g` si ricrea da solo, `y` da controllare. */
  accende: 'g' | 'y' | null;
  figli: Nodo[];
  su: Nodo | null;
  profondo: number;
};
