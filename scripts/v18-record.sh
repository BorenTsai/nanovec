#!/bin/bash
# V-18: record PMC events (scripts/v18-pmc6.instrpkg) for one `access` run with xctrace, no sudo; save the
# stamped stdout, TOC, gzipped samples and per-cell counts. Usage: scripts/v18-record.sh <dir> <tag> <access args...>
set -euo pipefail
dir=$1; tag=$2; shift 2
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
{ date; pmset -g batt; pmset -g | grep lowpowermode; } > "$dir/${tag}_power.txt"
xcrun instrumentbuilder -i scripts/v18-pmc6.instrpkg -o "$tmp/pmc6.instrdst" -l ktrace \
  -L /Applications/Xcode.app/Contents/Applications/Instruments.app/Contents/Packages > /dev/null
xcrun xctrace record --package "$tmp/pmc6.instrdst" --instrument 'nanovec PMC6' --output "$tmp/run.trace" \
  --target-stdout - --launch -- target/release/access "$@" 2>&1 | python3 -I -u scripts/v18-stamp.py > "$dir/${tag}_stdout.txt"
xcrun xctrace export --input "$tmp/run.trace" --toc > "$dir/${tag}_toc.xml"
xcrun xctrace export --input "$tmp/run.trace" \
  --xpath '/trace-toc/run[@number="1"]/data/table[@schema="kdebug-counters-with-time-sample"]' | gzip > "$dir/${tag}_samples.xml.gz"
python3 -I scripts/v18-cells.py "$dir/${tag}_toc.xml" "$dir/${tag}_samples.xml.gz" "$dir/${tag}_stdout.txt" > "$dir/${tag}_cells.txt"
