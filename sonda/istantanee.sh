libero(){ df -k /System/Volumes/Data | awk 'NR==2{printf "%d MB liberi\n",$4/1024}'; }
p(){ echo; echo "\$ $*"; local a=$(date +%s); "$@"; local e=$?; echo "[esito $e, $(( $(date +%s)-a )) s]"; }
p tmutil listlocalsnapshots /
p tmutil listlocalsnapshotdates /
echo "=== crea una istantanea che trattiene 3 GB, da utente normale"
dd if=/dev/urandom of=$HOME/grosso bs=1m count=3000 2>/dev/null; sync; libero
p tmutil localsnapshot
p tmutil listlocalsnapshots /
rm $HOME/grosso; sync; sleep 5; echo "tolto il file"; libero
p diskutil apfs listSnapshots /System/Volumes/Data
p diskutil apfs listSnapshots -plist /System/Volumes/Data
D=$(tmutil listlocalsnapshotdates / | tail -1); echo "data: $D"
echo "=== la toglie da utente normale"
p tmutil deletelocalsnapshots "$D"
for i in 1 5 10 20; do sleep $i; libero; done
p tmutil listlocalsnapshots /
if tmutil listlocalsnapshots / | grep -q "$D"; then echo "=== serve l'amministratore?"; p sudo tmutil deletelocalsnapshots "$D"; sleep 5; libero; p tmutil listlocalsnapshots /; fi
echo "=== una data che non esiste, una scritta male, un'opzione"
p tmutil deletelocalsnapshots 2001-01-01-000000
p tmutil deletelocalsnapshots ciao
echo "=== alleggerire, da utente"
p tmutil localsnapshot
p tmutil thinlocalsnapshots / 1000000000 4
p tmutil listlocalsnapshots /
echo "=== togliere con diskutil, da utente"
p tmutil localsnapshot
U=$(diskutil apfs listSnapshots /System/Volumes/Data | grep -B1 "com.apple.TimeMachine" | grep -oE "[0-9A-F-]{36}" | head -1); echo "uuid $U"
[ -n "$U" ] && p diskutil apfs deleteSnapshot /System/Volumes/Data -uuid "$U"
p tmutil listlocalsnapshots /
p tmutil deletelocalsnapshots /
p tmutil listlocalsnapshots /
true
