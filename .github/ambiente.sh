#!/usr/bin/env bash
# L'ambiente «rilascio», dove sta la firma, esiste e si apre solo da main?
# Va guardato prima di usarlo: se un flusso lo nomina quando non c'è, GitHub lo crea aperto a tutti i rami.
set -euo pipefail
a=repos/$GITHUB_REPOSITORY/environments/rilascio
if [[ "$(gh api "$a" --jq .deployment_branch_policy.custom_branch_policies)" == true ]] &&
  [[ "$(gh api "$a/deployment-branch-policies" --jq '.branch_policies[] | "\(.type // "branch") \(.name)"')" == 'branch main' ]]; then exit 0; fi
echo "::error::L'ambiente «rilascio» non c'è, o non è riservato a main. Prima va creata la firma con strumenti/crea-firma.sh; poi si rilancia questo flusso."
exit 1
