#!/bin/bash
# Run <cmd...> <runs> times under the bench lock, saving each run's output and the power state before and after.
# Stops before any run that would start off AC power or with Low Power Mode on.
# Usage: scripts/bench.sh <dir> <tag> <runs> <cmd...>
set -euo pipefail
dir=$1; tag=$2; runs=$3; shift 3
caffeinate -is -w $$ &  # no sleep for the whole batch: -i alone let V-15 drift run8 sleep; -s should hold on AC (NOT VERIFIED)
mkdir -p "$dir"
ac() { pmset -g batt | grep -q "AC Power" && pmset -g | grep -Eq "lowpowermode +0"; }
power() { date; pmset -g batt; pmset -g | grep lowpowermode; uptime; }
power > "$dir/power_$tag.txt"
quiet() { until awk '{exit !($1 < 6)}' <<<"$(sysctl -n vm.loadavg | tr -d '{}')"; do sleep 10; done; }  # wait for 1-min load < 6; the clock marker is the real gate
for i in $(seq 1 "$runs"); do
  ac || { echo "bench.sh: not on AC power with Low Power Mode off; stopping $tag before run $i" >&2; power >> "$dir/power_$tag.txt"; exit 1; }
  quiet; sysctl -n vm.loadavg >> "$dir/power_$tag.txt"
  scripts/bench-lock.sh "$@" > "$dir/${tag}_run$i.txt" 2>&1
done
power >> "$dir/power_$tag.txt"
