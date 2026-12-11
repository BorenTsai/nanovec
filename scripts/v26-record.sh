#!/bin/bash
# V-26: scripts/v18-record.sh for any binary, with the 10-event package scripts/v26-pmc10.instrpkg.
# Usage: scripts/v26-record.sh <dir> <tag> <binary> <args...>
set -euo pipefail
dir=$1; tag=$2; shift 2
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
{ date; pmset -g batt; pmset -g | grep lowpowermode; uptime; } > "$dir/${tag}_power.txt"
xcrun instrumentbuilder -i scripts/v26-pmc10.instrpkg -o "$tmp/pmc10.instrdst" -l ktrace \
  -L /Applications/Xcode.app/Contents/Applications/Instruments.app/Contents/Packages > /dev/null
xcrun xctrace record --package "$tmp/pmc10.instrdst" --instrument 'nanovec PMC10' --output "$tmp/run.trace" \
  --target-stdout - --launch -- "$@" 2>&1 | python3 -I -u scripts/v18-stamp.py > "$dir/${tag}_stdout.txt"
{ date; pmset -g batt; uptime; } >> "$dir/${tag}_power.txt"
xcrun xctrace export --input "$tmp/run.trace" --toc > "$dir/${tag}_toc.xml"
xcrun xctrace export --input "$tmp/run.trace" \
  --xpath '/trace-toc/run[@number="1"]/data/table[@schema="kdebug-counters-with-time-sample"]' | gzip > "$dir/${tag}_samples.xml.gz"
python3 -I scripts/v18-cells.py "$dir/${tag}_toc.xml" "$dir/${tag}_samples.xml.gz" "$dir/${tag}_stdout.txt" > "$dir/${tag}_cells.txt"
