#!/bin/bash
# Batches of 8 via bench.sh until >=5 runs pass the clock marker or 40 are attempted; refuses to reuse a prefix.
# Prints UNDERKEPT (stdout and stderr) if fewer than 5 are kept, but exits 0 so one starved cell can't stop a long run.
# Usage: scripts/gated.sh <dir> <tag-prefix> <cmd...>   (run from the repo root)
set -euo pipefail
dir=$1; pre=$2; shift 2; attempted=0; b=0; kept=0
if compgen -G "$dir/$pre[0-9]*_run*.txt" > /dev/null; then
  echo "gated.sh: $dir/$pre* already exists; pick a new prefix or move the old files" >&2; exit 1
fi
while [ $attempted -lt 40 ] && [ "$kept" -lt 5 ]; do
  b=$((b+1))
  scripts/bench.sh "$dir" "$pre$b" 8 "$@"
  attempted=$((attempted+8))
  kept=$(python3 -I scripts/table.py "$dir/$pre"[0-9]*_run*.txt | grep -c " kept$" || true)
  echo "$(date +%H:%M) $pre batch=$b attempted=$attempted kept=$kept"
done
if [ "$kept" -lt 5 ]; then
  echo "UNDERKEPT $dir/$pre kept=$kept attempted=$attempted"
  echo "UNDERKEPT $dir/$pre kept=$kept attempted=$attempted" >&2
fi
exit 0
