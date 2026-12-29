/** Per quanto un pulsante appena comparso non sente il mouse, in millisecondi. */
export const CALMA = 500;

/**
 * Un doppio clic preme anche il pulsante che compare in quel momento sotto il puntatore: qui può essere «Elimina per sempre».
 * `clic` è `event.detail`: quanti clic di fila, zero dalla tastiera. `ms`: da quanto si vedono questi pulsanti.
 */
export const diFretta = (clic: number, ms: number) => clic > 1 || (clic === 1 && ms < CALMA);
