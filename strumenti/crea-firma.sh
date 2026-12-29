#!/bin/bash
# Crea la firma di Orbita e la mette su GitHub. Si fa una volta sola, sul Mac di chi pubblica le versioni.
#
# Dentro ci sono due cose:
# - la chiave degli aggiornamenti: ogni Orbita installata accetta solo versioni firmate con questa;
# - un certificato fatto in casa: così macOS riconosce la nuova versione e non richiede da capo i permessi.
#
# Non ne resta copia sul computer. Se si perde, se ne crea un'altra e si reinstalla Orbita a mano una volta.
# Se c'è già una versione pubblicata si ferma e chiede: una firma nuova taglierebbe fuori chi l'ha installata.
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
appunti=
# Anche se si interrompe a metà: la firma non deve restare né sul disco né negli appunti.
trap '[[ -z "$appunti" ]] || pbcopy </dev/null; rm -rf "$d"' EXIT
trap 'exit 130' INT TERM HUP

if [[ -z "${ORBITA_FIRMA_IN:-}" ]]; then
  esito=$(curl -sS -m 30 -o /dev/null -w '%{http_code}' "https://api.github.com/repos/$REPO/releases/latest") || esito=000
  case "$esito" in
    404) ;; # Nessuna versione pubblicata: nessuno ha ancora questa firma.
    200)
      dice "C'è già una versione di Orbita pubblicata, e ha la sua firma: di solito non serve rifarla.
Se ne crei un'altra, le Orbita già installate NON si aggiornano più: andranno reinstallate a mano.
Serve solo se quella vecchia è andata persa, o se qualcuno te l'ha presa."
      printf '\nPer rifarla lo stesso scrivi RIFAI, per lasciare tutto com'"'"'è premi Invio: '
      read -r risposta </dev/tty
      [[ "$risposta" == RIFAI ]] || { dice "Non ho cambiato niente."; exit 0; }
      dice "Dopo, su GitHub, togli il file chiave.pub dall'ultima versione in Releases: senza, la prossima non si pubblica." ;;
    *)
      dice "Non riesco a sapere da GitHub se c'è già una versione pubblicata (risposta: $esito), e senza saperlo non creo niente.
Controlla la rete e riprova fra un po'."
      exit 1 ;;
  esac
fi

# Quello che dicono i programmi si legge solo se qualcosa non va.
creo() { "$@" > "$d/detto" 2>&1 || { cat "$d/detto" >&2; dice "La firma non si è creata: qui sopra c'è il perché. Non ho mandato niente."; exit 1; }; }
dice "Creo la firma…"
creo npx --yes "$CLI" signer generate --ci -w "$d/aggiornamenti.key"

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
creo openssl req -x509 -newkey rsa:2048 -nodes -sha256 -days 7300 -config "$d/certificato.conf" \
  -keyout "$d/certificato.key" -out "$d/certificato.pem"

tar -C "$d" -cf - aggiornamenti.key aggiornamenti.key.pub certificato.key certificato.pem | base64 | tr -d '\n' > "$d/firma"

# Il programma gh, se c'è ed è entrato con un account che può cambiare le impostazioni del repository. Se no dice perché no.
puo_gh() {
  command -v gh >/dev/null && gh auth status >/dev/null 2>&1 || return 1
  [[ "$(gh api "repos/$REPO" --jq .permissions.admin 2>/dev/null)" == true ]] && return 0
  dice "Il programma gh qui è entrato come «$(gh api user --jq .login 2>/dev/null || echo '?')», che non può cambiare le impostazioni di $REPO. Allora si fa a mano."
  return 1
}

manda_con_gh() {
  local a="repos/$REPO/environments/$AMBIENTE"
  dice "La mando a GitHub…"
  # Solo il ramo main può usarla: un ramo di prova, o una proposta di altri, non la vede.
  gh api -X PUT "$a" --input - >/dev/null <<<'{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}' &&
    { gh api "$a/deployment-branch-policies" --jq '.branch_policies[].name' | grep -x main >/dev/null ||
      gh api -X POST "$a/deployment-branch-policies" -f name=main >/dev/null; } &&
    gh secret set "$SEGRETO" --repo "$REPO" --env "$AMBIENTE" < "$d/firma" && return 0
  dice "Con gh non ci sono riuscita: il perché è qui sopra. Allora si fa a mano."
  return 1
}

if [[ -n "${ORBITA_FIRMA_IN:-}" ]]; then
  cp "$d/firma" "$ORBITA_FIRMA_IN"
elif puo_gh && manda_con_gh; then
  :
else
  appunti=si
  pbcopy < "$d/firma"
  dice "La firma è negli appunti: non incollarla in chat né altrove, solo su GitHub.
Si apre la pagina degli ambienti. Se dà errore 404, nel browser entra prima con l'account ${REPO%%/*}. Lì:
  1. Se nell'elenco c'è già  $AMBIENTE  aprilo. Se no premi «New environment», scrivi  $AMBIENTE  e premi «Configure environment».
  2. In «Deployment branches and tags» scegli «Selected branches and tags», premi «Add deployment branch or tag rule», scrivi  main  e premi «Add rule». Deve esserci solo quella.
  3. In «Environment secrets» premi «Add environment secret».
     Nome:   $SEGRETO
     Valore: incolla (Cmd+V)
     Poi premi «Add secret», e guarda che  $SEGRETO  compaia nell'elenco."
  open "https://github.com/$REPO/settings/environments"
  printf '\nSolo quando l'"'"'hai salvata premi Invio, così svuoto gli appunti. '
  read -r _ </dev/tty
  pbcopy </dev/null
  appunti=
  dice "Appunti svuotati. Se il Mac o un programma ne tiene la cronologia, cancella da lì l'ultima voce."
fi

[[ -n "${ORBITA_FIRMA_IN:-}" ]] || dice "Fatto. Se su GitHub, in Actions, l'ultimo «Rilascio» è rosso perché mancava la firma, aprilo e premi «Re-run all jobs»."
