#!/usr/bin/env bash
# Avvia l'app appena compilata e aspetta che pagina e mappa dicano «pronta»: vuol dire che finestra, grafica e motore si parlano.
# Su Linux senza schermo: xvfb-run -a .github/avvio.sh
set -euo pipefail
app=target/release/orbita-app
[[ "${RUNNER_OS:-Linux}" == Windows ]] && app+=.exe
registro=$(mktemp)

"$app" >"$registro" 2>&1 &
processo=$!
trap 'kill $processo 2>/dev/null || true; cat "$registro"' EXIT

for _ in $(seq 60); do
  if grep -q '^mappa pronta in ' "$registro"; then
    # La pagina si mostra subito e la mappa arriva dopo: mai il contrario.
    sed '/^pronta in /q' "$registro" | grep -q 'Mappa:' && { echo "La pagina ha aspettato la mappa"; exit 1; }
    exit 0
  fi
  kill -0 $processo 2>/dev/null || { echo "L'app si è chiusa da sola"; exit 1; }
  sleep 1
done
echo "L'app non ha risposto entro un minuto"
exit 1
