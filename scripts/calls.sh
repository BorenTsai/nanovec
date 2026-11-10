#!/bin/bash
# List the calls made by each function whose symbol contains one of the given substrings; for an indirect
# call it also prints the instruction that last loaded the target register (vtable slot vs struct field).
# Usage: scripts/calls.sh <binary> <symbol-substring>...
set -euo pipefail
bin=$1; shift
dis=$(mktemp); objdump -d --no-show-raw-insn "$bin" > "$dis"
for f in "$@"; do
  echo "== $f"
  awk -v f="$f" '
    /^[0-9a-f]+ <.*>:$/ { p = index($0, f) > 0; delete src; next }
    !p { next }
    { ins = $0; sub(/^ *[0-9a-f]+:[ \t]+/, "", ins); gsub(/\t/, " ", ins) }
    ins ~ /^ld[rp] x/ { n = split(ins, t, /[ ,]+/); src[t[2]] = ins; if (ins ~ /^ldp/) src[t[3]] = ins }
    ins ~ /^bl / { sub(/ 0x[0-9a-f]+/, "", ins); sub(/17h[0-9a-f]+E>/, ">", ins); print ins; next }
    ins ~ /^blr? x|^br x/ { r = ins; sub(/^[a-z]+ /, "", r); print ins "   <- " ((r in src) ? src[r] : "register set elsewhere") }
  ' "$dis" | sort | uniq -c
done
rm "$dis"
