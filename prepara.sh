#!/usr/bin/env bash
# Prepara la 0.3.1 e la 0.3.2 come fa rilascio.yml, ma che si cercano su questo computer.
set -euo pipefail
pub=$(openssl base64 -d -A < k/nostra | tar -xOf - aggiornamenti.key.pub)
.github/con-la-chiave.sh "$pub" > chiave.conf.json
echo '{ "plugins": { "updater": { "endpoints": ["http://127.0.0.1:8123/latest.json"], "dangerousInsecureTransportProtocol": true } } }' > qui.conf.json
prima=0.3.0
for v in 0.3.1 0.3.2; do
  perl -pi -e "s/^version = \"$prima\"/version = \"$v\"/" app/Cargo.toml
  perl -0pi -e "s/(name = \"orbita-app\"\r?\nversion = )\"$prima\"/\$1\"$v\"/" Cargo.lock
  prima=$v
  c=(--config app/rilascio.conf.json --config chiave.conf.json --config qui.conf.json)
  ui/node_modules/.bin/tauri build --no-bundle "${c[@]}" -- --locked
  rm -rf target/release/bundle
  ui/node_modules/.bin/tauri bundle --bundles "$([[ $RUNNER_OS == macOS ]] && echo app,dmg || echo nsis)" "${c[@]}"
  .github/raccogli.sh $v pronti
done
