libero(){ df -k /System/Volumes/Data | awk 'NR==2{printf "%d MB liberi\n",$4/1024}'; }
p(){ echo; echo "\$ $*"; "$@" 2>&1; echo "[esito $?]"; }
sw_vers -productVersion
p tmutil destinationinfo; p tmutil status
dd if=/dev/urandom of=$HOME/grosso bs=1m count=3000 2>/dev/null; sync; libero
p tmutil localsnapshot
p sudo tmutil localsnapshot
tmutil listlocalsnapshotdates / | grep -qE '^[0-9]{4}-' || { p sudo tmutil enable; sleep 3; p sudo tmutil localsnapshot; }
p tmutil listlocalsnapshots /
rm $HOME/grosso; sync; sleep 5; echo "tolto il file da 3 GB"; libero
p diskutil apfs listSnapshots -plist /System/Volumes/Data
D=$(tmutil listlocalsnapshotdates / | grep -oE '^[0-9]{4}-[0-9-]+$' | tail -1)
if [ -n "$D" ]; then
  echo "=== $D, tolta da utente normale"; p tmutil deletelocalsnapshots "$D"
  for i in 1 4 10; do sleep $i; libero; done
  p tmutil listlocalsnapshots /
  tmutil listlocalsnapshots / | grep -q "$D" && { echo "=== con l'amministratore"; p sudo tmutil deletelocalsnapshots "$D"; sleep 5; libero; }
fi
echo "=== simulatori"; xcrun simctl runtime list -j | python3 -c "
import json,sys
d=list(json.load(sys.stdin).values());print(sorted({k for x in d for k in x}));print([x.get('lastUsedAt') for x in d][:4])"
xcrun simctl list -j devices | python3 -c "
import json,sys
v=[x for l in json.load(sys.stdin)['devices'].values() for x in l];print(sorted({k for x in v for k in x}))
i=[x for x in v if 'iPhone' in x['name']][0]['udid'];open('/tmp/i','w').write(i)"
p xcrun simctl delete "$(cat /tmp/i)"; p xcrun simctl delete "$(cat /tmp/i)"
true
