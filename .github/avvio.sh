#!/usr/bin/env bash
# Avvia l'app appena compilata e aspetta che la pagina sia sullo schermo e abbia i numeri del disco: vuol dire che finestra e motore si parlano.
# Su Linux senza schermo: xvfb-run -a .github/avvio.sh
set -euo pipefail
app=target/release/orbita-app
[[ "${RUNNER_OS:-Linux}" == Windows ]] && app+=.exe
registro=$(mktemp)

"$app" >"$registro" 2>&1 &
processo=$!
trap 'kill $processo 2>/dev/null || true; cat "$registro"' EXIT

for _ in $(seq 60); do
  grep -q '^pronta in ' "$registro" && grep -q '^disco pronto in ' "$registro" && exit 0
  kill -0 $processo 2>/dev/null || { echo "L'app si è chiusa da sola"; exit 1; }
  sleep 1
done
echo "L'app non ha risposto entro un minuto"
exit 1
