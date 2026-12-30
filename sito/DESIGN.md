# Grafica del sito

L'identità è quella dell'app, già approvata: grafite, ardesia con i bordi di metallo, Geist. **Il verde vuol dire una cosa sola: si può togliere.** Fa eccezione il pulsante per scaricare, come il pulsante principale dell'app. I colori sono copiati da `ui/src/stile.css`, solo il tema scuro.

## L'idea

Il protagonista è il disco dell'app, e la pagina spiega Orbita facendogli succedere le cose vere. Scorrendo:

1. il disco intero, da vicino;
2. dall'alto, solo pietra: ogni blocco è una cartella;
3. si accende quello che si ricrea da solo;
4. i pezzi verdi si alzano, girano attorno al disco e si posano in fila: è il Cestino. Il totale nel foro non cambia, perché nel Cestino occupano ancora spazio;
5. tornano al loro posto.

Lo scorrimento comanda il disco nei due sensi: tornando su, i pezzi rientrano. È la stessa promessa del Registro.

Dopo il racconto c'è la mappa vera dell'app (`src/dallapp`, copiata con `npm run mappa`), da aprire su un disco inventato. Vicino a tutti e due i dischi c'è scritto che sono un esempio.

## Cosa si è guardato

Aperti il 30 dicembre 2026. Niente è stato copiato.

| Sito | Cosa si è preso |
|---|---|
| apple.com/airpods-pro | L'oggetto più grande dello schermo, tagliato dal bordo; il titolo in basso a sinistra |
| discarchive.art | Un oggetto 3D su fondo quasi nero, pochissimo testo attorno |
| igloo.inc | Scorrendo cambia la scena, non arriva un'altra pagina |
| resn.co.nz | Un oggetto solo, scuro, che si legge dai riflessi sui bordi |
| rive.app | Testo fermo da una parte mentre dall'altra cambia la dimostrazione |
| daisydiskapp.com | App dello stesso genere: pulsanti subito in vista. Evitati i colori vivaci e gli schermi inclinati |

lusion.co non ha finito di caricare e non è stato usato.

## Regole

- **Titoli**: una frase chiara e una spenta, come nell'app. Peso 450, lettere strette. Niente etichette sopra i titoli.
- **Righe, non schede**: gli elenchi sono separati da una riga sottile. L'unico riquadro è quello della mappa, perché è un pezzo dell'app.
- **Movimento**: 3D solo dove spiega. Fuori dal racconto niente appare scorrendo.
- **Da fermo non disegna**, come l'app. Se il computer è lento cala la nitidezza, non la fluidità.
- **Testi**: solo quello che fa l'ultima versione pubblicata. Quello che arriva con una versione nuova si mostra con `almeno(versione, '…')`.

## Quando il 3D non c'è

| Caso | Cosa si vede |
|---|---|
| Sta caricando | Titolo, menu e pulsanti funzionano subito; se tarda compare una foto del disco |
| La scheda grafica non va | Una foto per ogni passo, e la mappa a rettangoli dell'app |
| Riduci movimento | Il disco passa da uno stato all'altro senza viaggio |
| Telefono | Disco in alto e testo sotto, ombre più leggere |
| Senza JavaScript | Tutti i testi, la foto e i pulsanti |

## Perché Next.js

Le pagine escono già pronte e serve un pezzo di server per trovare l'ultima versione. Il movimento è scritto a mano: nessuna libreria oltre a three.js, che usa già l'app.
