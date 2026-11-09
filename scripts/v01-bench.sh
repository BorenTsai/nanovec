#!/bin/bash
# V-01: run the kernel microbenchmark RUNS times under the bench lock. Usage: v01-bench.sh <tag> [runs] [prefix cmd...]
set -euo pipefail
tag=$1; runs=${2:-5}; shift $(( $# >= 2 ? 2 : 1 )); out=results/V-01; mkdir -p $out
{ date; pmset -g batt; pmset -g | grep lowpowermode; uptime; } > $out/power_$tag.txt
for i in $(seq 1 $runs); do
  scripts/bench-lock.sh ${@+"$@"} target/release/kernels > $out/${tag}_run$i.txt
done
{ date; pmset -g batt; pmset -g | grep lowpowermode; uptime; } >> $out/power_$tag.txt
cat $out/power_$tag.txt
