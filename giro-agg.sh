#!/usr/bin/env bash
# Installa la 0.3.1, le fa trovare prima una versione falsa e poi quella vera, e guarda cosa succede.
set -uo pipefail
male=0
atteso() { if [[ "$2" == "$3" ]]; then echo "CONTROLLO ok: $1 ($2)"; else echo "CONTROLLO MALE: $1: atteso «$3», trovato «$2»"; male=1; fi; }
mac() { [[ $RUNNER_OS == macOS ]]; }
if mac; then diario=${TMPDIR%/}/orbita-sonda.log; dati="$HOME/Library/Application Support/com.orbita.desktop"; else diario=$(cygpath "$TEMP")/orbita-sonda.log; dati=$(cygpath "$LOCALAPPDATA")/com.orbita.desktop; dove=$(cygpath "$LOCALAPPDATA")/Orbita; fi
versione() { if mac; then plutil -extract CFBundleShortVersionString raw /Applications/Orbita.app/Contents/Info.plist; else powershell -NoProfile -c "(Get-Item '$(cygpath -w "$dove/orbita-app.exe")').VersionInfo.ProductVersion" | tr -d '\r'; fi; }
viva() { if mac; then pgrep -f /Applications/Orbita.app/Contents/MacOS >/dev/null; else tasklist //fi "imagename eq orbita-app.exe" | grep -q orbita-app; fi; }
spenta() { for _ in $(seq "$1"); do viva || return 0; sleep 1; done; echo "ancora aperta dopo $1 s"; return 1; }
# Come dal Finder: a far partire l'app è il sistema, che la giudica da sola.
apre() { rm -f "$diario"; echo "--- apro con ORBITA_SONDA=$1"; if mac; then open --env ORBITA_SONDA="$1" /Applications/Orbita.app; else ORBITA_SONDA=$1 "$dove/orbita-app.exe" & fi; sleep 5; }
detto() { cat "$diario" 2>/dev/null; }
# Lo scrive dove lo scrive macOS quando l'utente dà o toglie «Accesso completo al disco». Solo qui: è una macchina usa e getta.
permesso() {
  sudo sqlite3 "/Library/Application Support/com.apple.TCC/TCC.db" "INSERT OR REPLACE INTO access(service,client,client_type,auth_value,auth_reason,auth_version,csreq,indirect_object_identifier_type,indirect_object_identifier,flags,last_modified) VALUES('kTCCServiceSystemPolicyAllFiles','com.orbita.desktop',0,$1,4,1,X'$(xxd -p /tmp/req.bin | tr -d '\n')',0,'UNUSED',0,strftime('%s','now'));" && sudo killall tccd; sleep 2
}
cestino() { detto | sed -n 's/^PARTITA .* cestino //p' | head -1; }

if mac; then
  hdiutil attach -quiet -nobrowse -mountpoint /tmp/dmg pronti/Orbita_0.3.1.dmg && cp -R /tmp/dmg/Orbita.app /Applications/ && hdiutil detach -quiet /tmp/dmg
  csrutil status; codesign -dv --verbose=2 /Applications/Orbita.app 2>&1 | grep -E "Identifier|Authority|flags|Signature"
else
  pronti/Orbita_0.3.1-setup.exe //S; sleep 3; ls "$dove"
fi
atteso "installata" "$(versione)" 0.3.1
if mac; then
  req=$(codesign -d -r- /Applications/Orbita.app 2>/dev/null | sed 's/^.*designated => //'); echo "requisito: $req"
  csreq -r="$req" -b /tmp/req.bin
  sudo sqlite3 "/Library/Application Support/com.apple.TCC/TCC.db" "SELECT client, client_type, auth_value FROM access WHERE service='kTCCServiceSystemPolicyAllFiles'"
  ls -lde ~/.Trash; permesso 0
fi

mkdir -p sito && cp pronti/* sito/ && (cd sito && (python3 -m http.server 8123 --bind 127.0.0.1 >../sito.log 2>&1 &))
pacchetto=$(mac && echo Orbita_0.3.2_mac.app.tar.gz || echo Orbita_0.3.2-setup.exe)
altro=$(mac && echo Orbita_0.3.2-setup.exe || echo Orbita_0.3.2_mac.app.tar.gz); echo x > "sito/$altro.sig"
annuncia() { .github/annuncio.sh "$1" http://127.0.0.1:8123 sito > sito/latest.json; }

echo "=== 1. Una versione firmata da un altro"
mkdir -p ko && openssl base64 -d -A < k/estranea | tar -C ko -xf -
buona=$(cat "sito/$pacchetto.sig")
env -u TAURI_SIGNING_PRIVATE_KEY -u TAURI_SIGNING_PRIVATE_KEY_PASSWORD ui/node_modules/.bin/tauri signer sign -f ko/aggiornamenti.key -p "" --app-version 0.3.2 "sito/$pacchetto" >/dev/null 2>&1
[[ "$(cat "sito/$pacchetto.sig")" != "$buona" ]] || { echo "CONTROLLO MALE: la firma estranea non è stata fatta"; exit 1; }
annuncia 0.3.2; apre chiudi; spenta 60; detto
atteso "la firma estranea si vede" "$(detto | grep -c 'CERCATO NonRiuscito { perche: Firma }')" 1
atteso "resta quella di prima" "$(versione)" 0.3.1

if mac; then
  echo "=== 2. Senza Accesso completo al disco, e poi con il permesso"
  atteso "senza permesso il Cestino non si legge" "$(cestino)" false
  permesso 2
fi

echo "=== 3. La versione vera: si chiude, e si installa"
printf %s "$buona" > "sito/$pacchetto.sig"; annuncia 0.3.2
apre chiudi; spenta 60; sleep 8; detto; con=$(cestino)
atteso "era pronta" "$(detto | grep -c 'CERCATO Pronta')" 1
atteso "si è installata chiudendo" "$(versione)" 0.3.2
atteso "non si è riaperta da sola" "$(viva && echo aperta || echo chiusa)" chiusa
if mac; then
  atteso "con il permesso il Cestino si legge" "$con" true
  codesign --verify --strict --deep /Applications/Orbita.app; atteso "la firma è intera" $? 0
  codesign --verify -R="$req" /Applications/Orbita.app; atteso "per macOS è la stessa app" $? 0
  xattr -r /Applications/Orbita.app | sort | uniq -c; ls -ld /Applications/Orbita.app; ls "$TMPDIR" | grep -i tauri
fi

echo "=== 4. Dopo l'aggiornamento"
apre chiudi; spenta 60; detto
atteso "parte la nuova, senza lamentarsi" "$(detto | grep -c 'PARTITA 0.3.2 passo Fermo')" 1
atteso "non c'è altro da scaricare" "$(detto | grep -c 'CERCATO Fermo')" 1
mac && atteso "il permesso vale ancora" "$(cestino)" true

echo "=== 4b. Due copie aperte: chi chiude per prima non installa, e non chiude l'altra"
rimetti() { if mac; then rm -rf /Applications/Orbita.app; hdiutil attach -quiet -nobrowse -mountpoint /tmp/dmg pronti/Orbita_0.3.1.dmg && cp -R /tmp/dmg/Orbita.app /Applications/ && hdiutil detach -quiet /tmp/dmg; else pronti/Orbita_0.3.1-setup.exe //S; sleep 3; fi; }
quante() { if mac; then pgrep -f /Applications/Orbita.app/Contents/MacOS | wc -l | tr -d ' '; else tasklist //fi "imagename eq orbita-app.exe" | grep -c orbita-app; fi; }
un_altra() { if mac; then open -n --env ORBITA_SONDA="$1" /Applications/Orbita.app; else ORBITA_SONDA=$1 "$dove/orbita-app.exe" & fi; }
rimetti; atteso "quella vecchia" "$(versione)" 0.3.1
apre resta; un_altra riavvia; sleep 5; atteso "ce ne sono due" "$(quante)" 2
for _ in $(seq 40); do [[ "$(quante)" == 1 ]] && break; sleep 1; done; sleep 4; detto
atteso "la seconda sa che c'è l'altra" "$(detto | grep -c 'RIAPRENDO Err')" 1
atteso "la prima è ancora aperta" "$(quante)" 1
atteso "non si è installato niente" "$(versione)" 0.3.1
spenta 60; sleep 8; atteso "l'ultima che chiude installa" "$(versione)" 0.3.2

echo "=== 5. Riavvia e aggiorna"
if mac; then rm -rf /Applications/Orbita.app; hdiutil attach -quiet -nobrowse -mountpoint /tmp/dmg pronti/Orbita_0.3.1.dmg && cp -R /tmp/dmg/Orbita.app /Applications/ && hdiutil detach -quiet /tmp/dmg; else pronti/Orbita_0.3.1-setup.exe //S; sleep 3; fi
atteso "di nuovo quella vecchia" "$(versione)" 0.3.1
apre riavvia; for _ in $(seq 60); do detto | grep -q 'PARTITA 0.3.2' && break; sleep 1; done; detto
atteso "si è riaperta la nuova" "$(detto | grep -c 'PARTITA 0.3.2 passo Fermo')" 1
atteso "è aperta" "$(viva && echo aperta || echo chiusa)" aperta
mac && atteso "e ha ancora il permesso" "$(detto | sed -n 's/^PARTITA 0.3.2 .* cestino //p')" true
if mac; then pkill -f /Applications/Orbita.app; else taskkill //f //im orbita-app.exe >/dev/null; fi

if mac; then
  echo "=== 5b. La stessa app firmata da un altro non eredita il permesso"
  sleep 2; codesign --force --deep -s - /Applications/Orbita.app 2>/dev/null; apre chiudi; spenta 60; detto
  atteso "a un'app firmata da altri il permesso non vale" "$(cestino)" false

  echo "=== 6. Dove non si può scrivere non si chiede la password"
  rm -rf /Applications/Orbita.app; hdiutil attach -quiet -nobrowse -mountpoint /tmp/dmg pronti/Orbita_0.3.1.dmg; rm -f "$diario"
  open --env ORBITA_SONDA=chiudi /tmp/dmg/Orbita.app; sleep 25; detto
  atteso "lo dice prima di scaricare" "$(detto | grep -c 'CERCATO NonRiuscito { perche: Cartella }')" 1
  pgrep -lf "SecurityAgent|osascript" || true
fi
tail -30 sito.log; ls -la "$dati"
exit $male
