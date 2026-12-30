libero(){ df -k /System/Volumes/Data | awk 'NR==2{printf "%d MB liberi\n",$4/1024}'; }
p(){ echo; echo "\$ $*"; local a=$(date +%s); "$@"; local e=$?; echo "[esito $e, $(( $(date +%s)-a )) s]"; }
p xcode-select -p
echo "=== senza Xcode, solo strumenti da riga di comando"
p env DEVELOPER_DIR=/Library/Developer/CommandLineTools /usr/bin/xcrun --find simctl
ls -l /Library/Developer/PrivateFrameworks/CoreSimulator.framework/Versions/A/Resources/bin 2>/dev/null
p xcrun --find simctl
xcrun simctl list -j devices > /tmp/dev.json; python3 -c "
import json;d=json.load(open('/tmp/dev.json'))['devices']
n=[x for v in d.values() for x in v];print(len(n),'simulatori');print(json.dumps(n[0],indent=1));print({k:len(v) for k,v in d.items()})
print('non disponibili',sum(not x['isAvailable'] for x in n))"
du -sh ~/Library/Developer/CoreSimulator/* 2>/dev/null; du -sh /Library/Developer/CoreSimulator/* 2>/dev/null
echo "=== runtime"; xcrun simctl runtime list -j > /tmp/rt.json; head -c 2500 /tmp/rt.json; echo
T=$(xcrun simctl list -j devicetypes | python3 -c "import json,sys;print([x for x in json.load(sys.stdin)['devicetypes'] if 'iPhone' in x['name']][-1]['identifier'])")
R=$(xcrun simctl list -j runtimes | python3 -c "import json,sys;print([x for x in json.load(sys.stdin)['runtimes'] if x['isAvailable'] and 'iOS' in x['name']][-1]['identifier'])")
echo "$T $R"; N=$(xcrun simctl create ProvaOrbita "$T" "$R"); echo "creato $N"
p xcrun simctl delete "$N"
p xcrun simctl delete "$N"
p xcrun simctl delete unavailable
echo "=== togliere un sistema simulato, da utente"
I=$(python3 -c "
import json;d=json.load(open('/tmp/rt.json'));v=[x for x in d.values() if x.get('deletable')];v.sort(key=lambda x:x.get('sizeBytes',0));print(v[0]['identifier'] if v else '')")
libero; p xcrun simctl runtime delete --dry-run "$I"; p xcrun simctl runtime delete "$I"; sleep 20; libero
xcrun simctl runtime list -j | python3 -c "import json,sys;print([(x['identifier'],x['state'],x.get('sizeBytes')) for x in json.load(sys.stdin).values()])"
xcrun simctl list -j devices | python3 -c "
import json,sys;d=json.load(sys.stdin)['devices'];print('non disponibili ora',[(k,len(v)) for k,v in d.items() if any(not x['isAvailable'] for x in v)])"
true
