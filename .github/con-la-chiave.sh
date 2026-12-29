#!/usr/bin/env bash
# Un pezzo di configurazione di Tauri con la chiave pubblica degli aggiornamenti: $1.
set -euo pipefail
[[ "$1" =~ ^[A-Za-z0-9+/=]+$ ]] || { echo "La chiave pubblica non ha la forma giusta" >&2; exit 1; }
printf '{ "plugins": { "updater": { "pubkey": "%s" } } }\n' "$1"
