#!/bin/bash
# V-00: run gt for one rung RUNS times under the bench lock, saving time -l output. Usage: v00-gt-ladder.sh <n> [runs]
set -euo pipefail
n=$1; runs=${2:-5}; out=results/V-00; mkdir -p $out
{ pmset -g batt; pmset -g | grep lowpowermode; } > $out/power_$n.txt
for i in $(seq 1 $runs); do
  scripts/bench-lock.sh /usr/bin/time -l target/release/gt $n > $out/gt_${n}_run$i.txt 2>&1
  grep -E "^n=|real|maximum resident" $out/gt_${n}_run$i.txt
done
