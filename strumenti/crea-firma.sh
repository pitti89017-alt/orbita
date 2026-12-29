#!/bin/bash
# Crea la firma di Orbita e la mette su GitHub. Si fa una volta sola, sul Mac di chi pubblica le versioni.
#
# Dentro ci sono due cose:
# - la chiave degli aggiornamenti: ogni Orbita installata accetta solo versioni firmate con questa;
# - un certificato fatto in casa: così macOS riconosce la nuova versione e non richiede da capo i permessi.
#
# Non ne resta copia sul computer. Se si perde, se ne crea un'altra e si reinstalla Orbita a mano una volta.
# Con ORBITA_FIRMA_IN=file la scrive in quel file invece di mandarla: serve solo alle prove, con firme usa e getta.
set -euo pipefail
umask 077

REPO=pitti89017-alt/orbita
AMBIENTE=rilascio
SEGRETO=ORBITA_FIRMA
CLI=@tauri-apps/cli@2.13.1

dice() { printf '\n%s\n' "$*"; }
command -v npx >/dev/null || { dice "Serve Node.js: si scarica da https://nodejs.org. Poi rilancia questo comando."; exit 1; }

d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT

dice "Creo la firma…"
npx --yes "$CLI" signer generate --ci -w "$d/aggiornamenti.key" >/dev/null

cat > "$d/certificato.conf" <<'C'
[req]
distinguished_name = nome
x509_extensions = uso
prompt = no
[nome]
CN = Orbita
[uso]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
C
openssl req -x509 -newkey rsa:2048 -nodes -sha256 -days 7300 -config "$d/certificato.conf" \
  -keyout "$d/certificato.key" -out "$d/certificato.pem" 2>/dev/null

tar -C "$d" -cf - aggiornamenti.key aggiornamenti.key.pub certificato.key certificato.pem | base64 | tr -d '\n' > "$d/firma"

if [[ -n "${ORBITA_FIRMA_IN:-}" ]]; then
  cp "$d/firma" "$ORBITA_FIRMA_IN"
elif command -v gh >/dev/null && gh auth status >/dev/null 2>&1; then
  dice "La mando a GitHub…"
  # Solo il ramo main può usarla: un ramo di prova, o una proposta di altri, non la vede.
  gh api -X PUT "repos/$REPO/environments/$AMBIENTE" --input - >/dev/null \
    <<<'{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}'
  gh api "repos/$REPO/environments/$AMBIENTE/deployment-branch-policies" --jq '.branch_policies[].name' | grep -x main >/dev/null ||
    gh api -X POST "repos/$REPO/environments/$AMBIENTE/deployment-branch-policies" -f name=main >/dev/null
  gh secret set "$SEGRETO" --repo "$REPO" --env "$AMBIENTE" < "$d/firma"
  dice "Fatto. La firma è su GitHub."
else
  pbcopy < "$d/firma"
  dice "La firma è negli appunti: non incollarla in chat né altrove, solo su GitHub.
Si apre la pagina giusta. Lì:
  1. Come nome scrivi  $AMBIENTE  e premi «Configure environment».
  2. In «Deployment branches and tags» scegli «Selected branches and tags», poi aggiungi  main
  3. In «Environment secrets» premi «Add environment secret».
     Nome:  $SEGRETO
     Valore: incolla (Cmd+V)"
  open "https://github.com/$REPO/settings/environments/new"
  printf '\nQuando hai salvato premi Invio, così svuoto gli appunti. '
  read -r _ </dev/tty
  pbcopy </dev/null
  dice "Fatto."
fi
