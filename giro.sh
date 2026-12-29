#!/usr/bin/env bash
# Crea le cose di prova, apre l'app vera con il pilota e fotografa lo schermo ai passi importanti.
set -uo pipefail
app=target/release/orbita-app; [[ ${RUNNER_OS:-Linux} == Windows ]] && app+=.exe
casa=$HOME; [[ ${RUNNER_OS:-Linux} == Windows ]] && casa=$(cygpath "$USERPROFILE")
v=$casa/Progetti/vecchio; film=$casa/Movies; [[ ${RUNNER_OS:-Linux} == Windows ]] && film=$casa/Videos; mkdir -p "$film" "$v/node_modules/a/più giù/é"
echo '{}' > "$v/package.json"; echo '{}' > "$v/package-lock.json"
for i in $(seq 300); do head -c 9000 /dev/urandom > "$v/node_modules/a/file $i"; done; head -c 5000000 /dev/urandom > "$v/node_modules/a/più giù/é/fondo"
head -c 130000000 /dev/urandom > "$film/mare.mov"
find "$casa/Progetti" -depth -exec touch -t 202401010000 {} +; touch -t 202401010000 "$film/mare.mov"
vecchia() { [[ -z $(find "$v" -maxdepth 0 -newermt 2024-06-01) ]] && echo "CONTROLLO: $1, la data del progetto è quella di prima" || echo "CONTROLLO: $1, LA DATA DEL PROGETTO È CAMBIATA"; }
impronta() { (cd "$casa" && find Progetti -type f -exec cksum {} + | sort | cksum; find Progetti | sort | cksum); }
prima=$(impronta); echo "prima: $prima"
nat() { [[ ${RUNNER_OS:-Linux} == Windows ]] && cygpath -w "$1" || echo "$1"; }
export ORBITA_GUARDA="$(nat "$v/node_modules")|$(nat "$film/mare.mov")"
foto() {
  case "${RUNNER_OS:-Linux}" in
    macOS) screencapture -x foto.png && sips -Z 1100 -s format jpeg -s formatOptions 45 foto.png --out foto.jpg >/dev/null ;;
    Windows) powershell -NoProfile -Command "Add-Type -A System.Windows.Forms,System.Drawing; \$s=[Windows.Forms.Screen]::PrimaryScreen.Bounds; \$b=New-Object Drawing.Bitmap \$s.Width,\$s.Height; [Drawing.Graphics]::FromImage(\$b).CopyFromScreen(0,0,0,0,\$b.Size); \$b.Save('foto.jpg',[Drawing.Imaging.ImageFormat]::Jpeg)" ;;
    *) return ;;
  esac
  echo "INIZIO-FOTO $1"; base64 < foto.jpg | tr -d '\r\n' | fold -w 2000 | sed 's/^/F:/'; echo; echo "FINE-FOTO"
}
"$app" > giro.log 2>&1 & A=$!
viste=0; esito=1
for _ in $(seq 3000); do
  righe=$(wc -l < giro.log)
  if (( righe > viste )); then
    nuove=$(sed -n "$((viste + 1)),${righe}p" giro.log); viste=$righe; echo "$nuove"
    while read -r _ _ nome _; do foto "$nome"; done < <(grep '^GIRO FOTO' <<< "$nuove")
    grep -q '^GIRO rimesso:' <<< "$nuove" && { [[ $(impronta) == "$prima" ]] && echo "CONTROLLO: rimesso identico" || { echo "CONTROLLO: DIVERSO $(impronta)"; esito=2; break; }; }
    grep -q '^GIRO spostato:' <<< "$nuove" && vecchia "dopo il Cestino"
    grep -q '^GIRO rimesso:' <<< "$nuove" && vecchia "dopo il ritorno"
    grep -q '^GIRO ERRORE' <<< "$nuove" && break
    grep -q '^GIRO FINITO' <<< "$nuove" && { esito=0; break; }
  fi
  kill -0 $A 2>/dev/null || { echo "L'app si è chiusa da sola"; break; }
  sleep .5
done
[[ -e "$film/mare.mov" ]] && { echo "CONTROLLO: il film c'è ancora"; esito=3; }
[[ $(impronta) == "$prima" ]] && echo "CONTROLLO: il progetto è identico alla fine" || { echo "CONTROLLO: il progetto è cambiato"; esito=4; }
kill $A 2>/dev/null; echo "esito $esito"; exit $esito
