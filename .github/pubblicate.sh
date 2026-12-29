#!/usr/bin/env bash
# Che cosa fare della versione $1, guardando quelle già pubblicate: «nuova», «pubblicata», oppure «vecchia» se ce n'è una più alta.
# Nella seconda riga l'ultima pubblicata, se c'è.
set -euo pipefail
# Se GitHub non risponde ci si ferma: non sapere quali versioni ci sono non vuol dire che non ce ne sono.
altre=$(gh api --paginate "repos/$GITHUB_REPOSITORY/releases?per_page=100" --jq '.[] | select(.draft | not) | .tag_name | select(test("^v[0-9]+\\.[0-9]+\\.[0-9]+$"))')
ultima=$(sort -V <<<"$altre" | tail -1)
if grep -qxF "v$1" <<<"$altre"; then echo pubblicata
elif [[ "$(printf '%s\n' "$ultima" "v$1" | sort -V | tail -1)" == "v$1" ]]; then echo nuova
else echo vecchia
fi
echo "$ultima"
