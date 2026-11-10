#!/bin/bash
# Batches of 8 via bench.sh until >=5 runs pass the clock marker or 40 are attempted.
# Usage: scripts/gated.sh <dir> <tag-prefix> <cmd...>   (run from the repo root)
set -euo pipefail
dir=$1; pre=$2; shift 2; attempted=0; b=0
while [ $attempted -lt 40 ]; do
  b=$((b+1))
  scripts/bench.sh "$dir" "$pre$b" 8 "$@"
  attempted=$((attempted+8))
  kept=$(python3 -I scripts/table.py "$dir/$pre"[0-9]*_run*.txt | grep -c " kept$" || true)
  echo "$(date +%H:%M) $pre batch=$b attempted=$attempted kept=$kept"
  [ "$kept" -ge 5 ] && break
done
