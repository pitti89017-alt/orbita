#!/usr/bin/env bash
# Apre la firma di Orbita (il segreto ORBITA_FIRMA) sulla macchina che prepara la versione, e dice ai passi dopo dove trovarla.
# La crea strumenti/crea-firma.sh. La macchina viene buttata via alla fine.
set -euo pipefail
umask 077
[[ -n "${ORBITA_FIRMA:-}" ]] || { echo "::error::Manca la firma: va creata una volta con strumenti/crea-firma.sh"; exit 1; }
d=$RUNNER_TEMP/firma
mkdir -p "$d"
# Entrandoci, e non con «tar -C»: su Windows il percorso ha le barre rovesce, e tar non lo capisce.
printf %s "$ORBITA_FIRMA" | openssl base64 -d -A | (cd "$d" && tar -xf -)
echo "TAURI_SIGNING_PRIVATE_KEY=$d/aggiornamenti.key" >> "$GITHUB_ENV"
echo "TAURI_SIGNING_PRIVATE_KEY_PASSWORD=" >> "$GITHUB_ENV"
[[ "$RUNNER_OS" == macOS ]] || exit 0

portachiavi=$RUNNER_TEMP/firma.keychain-db
chiave=$(openssl rand -hex 16)
security create-keychain -p "$chiave" "$portachiavi"
security unlock-keychain -p "$chiave" "$portachiavi"
security set-keychain-settings -t 3600 -u "$portachiavi"
/usr/bin/openssl pkcs12 -export -inkey "$d/certificato.key" -in "$d/certificato.pem" -out "$d/certificato.p12" -passout "pass:$chiave"
security import "$d/certificato.p12" -k "$portachiavi" -P "$chiave" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$chiave" "$portachiavi" >/dev/null
# Aggiunto agli altri, non al loro posto.
altri=()
while IFS= read -r riga; do altri+=("$(tr -d '"' <<<"$riga" | sed 's/^ *//')"); done < <(security list-keychains -d user)
security list-keychains -d user -s "${altri[@]}" "$portachiavi"
# Con l'impronta, non col nome: un nome può averlo un altro certificato.
echo "APPLE_SIGNING_IDENTITY=$(/usr/bin/openssl x509 -in "$d/certificato.pem" -noout -fingerprint -sha1 | cut -d= -f2 | tr -d :)" >> "$GITHUB_ENV"
