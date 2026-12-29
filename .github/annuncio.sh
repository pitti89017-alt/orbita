#!/usr/bin/env bash
# Il file che le Orbita installate leggono per sapere se c'è una versione nuova: $1 la versione, $2 da dove si scarica, $3 la cartella dei file.
# Le firme sono già state fatte: qui si copiano soltanto.
set -euo pipefail
uno() { jq -n --arg url "$2/$3" --rawfile firma "$1/$3.sig" '{ url: $url, signature: ($firma | rtrimstr("\n")) }'; }
jq -n --arg versione "$1" --argjson mac "$(uno "$3" "$2" "Orbita_$1_mac.app.tar.gz")" --argjson windows "$(uno "$3" "$2" "Orbita_$1-setup.exe")" \
  '{ version: $versione, platforms: { "darwin-aarch64": $mac, "windows-x86_64": $windows } }'
