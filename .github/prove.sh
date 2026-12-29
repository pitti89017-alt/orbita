#!/usr/bin/env bash
# Le prove degli script del rilascio, con un finto GitHub e una firma usa e getta. Serve minisign, e «npm ci» in ui.
set -uo pipefail
cd "$(dirname "$0")/.."
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
export GITHUB_REPOSITORY=io/orbita PATH="$d:$PATH" RISPOSTE=$d
# Risponde con i file preparati qui sotto. Se uno manca, fallisce come fa gh.
cat > "$d/gh" <<'G'
#!/usr/bin/env bash
filtro=.
while (($#)); do case "$1" in --jq) filtro=$2; shift ;; repos/*) via=${1%%\?*} ;; esac; shift; done
f=$RISPOSTE/$(basename "$via").json
[[ -f "$f" ]] || { echo "gh: Not Found (HTTP 404)" >&2; exit 1; }
jq -r "$filtro" "$f"
G
chmod +x "$d/gh"
male=0
# $1 che cosa si prova, $2 quello che si aspetta, poi il comando. Di quello che dice conta la prima riga; se fallisce, «no».
prova() {
  local cosa=$1 atteso=$2 detto; shift 2
  detto=$("$@" 2>/dev/null) && detto=${detto%%$'\n'*} || detto=no
  [[ "$detto" == "$atteso" ]] || { echo "NON VA: $cosa. Atteso «$atteso», avuto «$detto»"; male=1; }
}

prova 'se GitHub non risponde non si indovina' no .github/pubblicate.sh 0.3.1
echo '[]' > "$d/releases.json"
prova 'la prima' nuova .github/pubblicate.sh 0.3.1
echo '[{"tag_name":"v0.9.0","draft":false},{"tag_name":"v0.10.0","draft":false},{"tag_name":"v0.11.0","draft":true},{"tag_name":"zeta","draft":false}]' > "$d/releases.json"
prova 'più alta delle altre, contando i numeri' nuova .github/pubblicate.sh 0.11.0
prova 'già pubblicata' pubblicata .github/pubblicate.sh 0.9.0
prova 'più vecchia' vecchia .github/pubblicate.sh 0.9.9
prova "l'ultima si dice" v0.10.0 bash -c '.github/pubblicate.sh 0.11.0 | sed -n 2p'

prova "l'ambiente non c'è" no .github/ambiente.sh
regole='{"branch_policies":[{"name":"main","type":"branch"}]}'
echo '{"deployment_branch_policy":null}' > "$d/rilascio.json"; echo "$regole" > "$d/deployment-branch-policies.json"
prova "l'ambiente è aperto a tutti" no .github/ambiente.sh
echo '{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}' > "$d/rilascio.json"
prova "l'ambiente è solo di main" '' .github/ambiente.sh
for r in '{"branch_policies":[]}' '{"branch_policies":[{"name":"main","type":"tag"}]}' '{"branch_policies":[{"name":"main","type":"branch"},{"name":"*","type":"branch"}]}'; do
  echo "$r" > "$d/deployment-branch-policies.json"
  prova "l'ambiente non è solo di main: $r" no .github/ambiente.sh
done

tauri() { node ui/node_modules/@tauri-apps/cli/tauri.js signer "$@" >/dev/null 2>&1; }
firma() { tauri sign -f "$d/$1" -p '' ${3:+--app-version "$3"} "$d/f/$2"; }
tauri generate --ci -w "$d/nostra"; tauri generate --ci -w "$d/altra"; mkdir "$d/f"
mac=Orbita_0.4.0_mac.app.tar.gz win=Orbita_0.4.0-setup.exe
echo uno > "$d/f/$mac"; echo due > "$d/f/$win"
controlla() { .github/controlla.sh 0.4.0 "$(cat "$d/nostra.pub")" "$d/f"; }
prova 'manca la firma' no controlla
firma nostra "$mac" 0.4.0; firma nostra "$win" 0.4.0
prova 'firmati bene' "$mac: a posto" controlla
firma altra "$win" 0.4.0; prova 'firmato da un altro' no controlla
firma nostra "$win" 0.3.9; prova 'firmato per un’altra versione' no controlla
firma nostra "$win"; prova 'firmato senza versione' no controlla
firma nostra "$win" 0.4.0; prova 'di nuovo bene' "$mac: a posto" controlla
echo tre >> "$d/f/$win"; prova 'cambiato dopo la firma' no controlla

((male)) || echo "Script del rilascio: a posto"
exit $male
