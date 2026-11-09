#!/bin/bash
# Run <cmd...> <runs> times under the bench lock, saving each run's output and the power state before and after.
# Usage: scripts/bench.sh <dir> <tag> <runs> <cmd...>
set -euo pipefail
if [ $# -lt 4 ]; then echo "usage: scripts/bench.sh <dir> <tag> <runs> <cmd...>" >&2; exit 2; fi
dir=$1; tag=$2; runs=$3; shift 3
mkdir -p "$dir"
power() { date; pmset -g batt; pmset -g | grep lowpowermode; uptime; }
power > "$dir/power_$tag.txt"
for i in $(seq 1 "$runs"); do
  scripts/bench-lock.sh "$@" > "$dir/${tag}_run$i.txt" 2>&1
done
power >> "$dir/power_$tag.txt"
