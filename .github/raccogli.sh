#!/usr/bin/env bash
# Mette in $2 i file da pubblicare della versione $1, con nomi che restano uguali su ogni sistema.
set -euo pipefail
b=target/release/bundle
mkdir -p "$2"
case "$RUNNER_OS" in
  macOS)
    codesign --verify --strict --deep "$b/macos/Orbita.app"
    # Il permesso «Accesso completo al disco» si lega a questa frase: se nomina il certificato, vale anche per le versioni dopo.
    requisito=$(codesign -d -r- "$b/macos/Orbita.app" 2>/dev/null); echo "$requisito"
    [[ "$requisito" == *'certificate leaf = H"'* ]] || { echo "::error::L'app non è firmata con il certificato"; exit 1; }
    cp "$b"/dmg/*.dmg "$2/Orbita_$1.dmg"
    cp "$b/macos/Orbita.app.tar.gz" "$2/Orbita_$1_mac.app.tar.gz"
    cp "$b/macos/Orbita.app.tar.gz.sig" "$2/Orbita_$1_mac.app.tar.gz.sig" ;;
  Windows)
    cp "$b"/nsis/*-setup.exe "$2/Orbita_$1-setup.exe"
    cp "$b"/nsis/*-setup.exe.sig "$2/Orbita_$1-setup.exe.sig" ;;
esac
ls -l "$2"
