sw_vers; id -un; id -Gn | tr ' ' '\n' | grep -c admin
echo "######## tmutil"; man tmutil | col -bx > /tmp/t.txt; wc -l /tmp/t.txt
grep -n -iE "root|full disk" /tmp/t.txt
awk '/^ *(localsnapshot|listlocalsnapshots|listlocalsnapshotdates|deletelocalsnapshots|thinlocalsnapshots)/{c=14} c-->0' /tmp/t.txt
echo "######## diskutil"; man diskutil | col -bx > /tmp/d.txt; grep -n -iE -A14 "listSnapshots|deleteSnapshot" /tmp/d.txt | head -90
echo "######## simctl"; xcode-select -p; xcodebuild -version
xcrun simctl help delete; xcrun simctl help runtime; xcrun simctl runtime delete --help; xcrun simctl help list | head -40
true
