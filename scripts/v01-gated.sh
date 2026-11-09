#!/bin/bash
# V-01: batches of 8 via bench.sh until >=5 runs pass the clock marker or 40 are attempted.
# Usage: scripts/v01-gated.sh <tag-prefix> <cmd...>   (run from the repo root)
set -euo pipefail
pre=$1; shift; attempted=0; b=0
while [ $attempted -lt 40 ]; do
  b=$((b+1)); n=$(( 40 - attempted < 8 ? 40 - attempted : 8 ))
  scripts/bench.sh results/V-01 "$pre$b" $n "$@"
  attempted=$((attempted+n))
  kept=$(python3 -I scripts/v01-table.py results/V-01/"$pre"[0-9]*_run*.txt | grep -c " kept$" || true)
  echo "$(date +%H:%M) $pre batch=$b attempted=$attempted kept=$kept"
  [ "$kept" -ge 5 ] && break
done
