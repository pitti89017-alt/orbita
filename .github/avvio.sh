#!/usr/bin/env bash
# Avvia l'app appena compilata e aspetta che la pagina sia sullo schermo e abbia i numeri del disco: vuol dire che finestra e motore si parlano.
# Controlla anche che l'archivio stia nella cartella locale, quella che non viene copiata altrove.
# Su Linux senza schermo: xvfb-run -a .github/avvio.sh
set -euo pipefail
app=target/release/orbita-app
case "${RUNNER_OS:-Linux}" in
  Windows) app+=.exe; dati=$(cygpath "$LOCALAPPDATA") ;;
  macOS) dati="$HOME/Library/Application Support" ;;
  *) dati=${XDG_DATA_HOME:-$HOME/.local/share} ;;
esac
archivio="$dati/com.orbita.desktop/analisi.db"
registro=$(mktemp)

"$app" >"$registro" 2>&1 &
processo=$!
trap 'kill $processo 2>/dev/null || true; cat "$registro"' EXIT

for _ in $(seq 60); do
  if grep -q '^pronta in ' "$registro" && grep -q '^disco pronto in ' "$registro"; then
    [[ -f "$archivio" ]] && exit 0
    echo "L'archivio non è nella cartella dei dati di questo computer: $archivio"
    exit 1
  fi
  kill -0 $processo 2>/dev/null || { echo "L'app si è chiusa da sola"; exit 1; }
  sleep 1
done
echo "L'app non ha risposto entro un minuto"
exit 1
