#!/bin/bash
# List the bl/blr calls made by each function whose symbol contains one of the given substrings.
# Usage: scripts/calls.sh <binary> <symbol-substring>...
set -euo pipefail
bin=$1; shift
dis=$(mktemp); objdump -d --no-show-raw-insn "$bin" > "$dis"
for f in "$@"; do
  echo "== $f"
  awk -v f="$f" '/^[0-9a-f]+ <.*>:$/ {p = index($0, f) > 0} p' "$dis" | grep -E '[[:space:]]blr?[[:space:]]' \
    | sed -E 's/^ *[0-9a-f]+:[[:space:]]+//; s/0x[0-9a-f]+ //; s/17h[0-9a-f]+E//' | sort | uniq -c
done
rm "$dis"
