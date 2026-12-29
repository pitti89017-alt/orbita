#!/usr/bin/env bash
# Prima di pubblicare: le Orbita installate accetterebbero questi file? $1 la versione, $2 la chiave pubblica, $3 la cartella.
# Fa gli stessi controlli dell'app, con un altro programma: la firma è di questa chiave, e dice questo numero di versione.
set -euo pipefail
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
base64 -d <<<"$2" > "$d/chiave"
for nome in "Orbita_$1_mac.app.tar.gz" "Orbita_$1-setup.exe"; do
  base64 -d "$3/$nome.sig" > "$d/firma"
  detto=$(minisign -Q -Vm "$3/$nome" -x "$d/firma" -p "$d/chiave") || { echo "::error::$nome non è firmato con la chiave che sta dentro l'app"; exit 1; }
  tr '\t' '\n' <<<"$detto" | grep -qxF "version:$1" || { echo "::error::$nome è firmato per un'altra versione: $detto"; exit 1; }
  echo "$nome: a posto"
done
