#!/bin/bash
# V-15 phase-2 review: hops, dists and recall in labels before vs after the shared helpers. Run from the repo root.
set -euo pipefail
d=results/V-15
h() { grep -E "^(control )?(hnsw|vectorized)|^build m=" "$1" | sed -E 's/ build_s=[0-9.]+//; s/ build_marker_before_ns=.*//; s/ ns_per_touched=.*//; s/ passes=[0-9]+//'; }
b() { grep -E "^(buffered|reference) " "$1" | sed -E 's/ ns_per_touched=.*//; s/ passes=[0-9]+//'; }
for pair in "h equiv_hnsw_10000_before.txt equiv_hnsw_10000_after.txt" "b buffered_100000_q1000_smoke.txt buffered_100000_q1000_smoke_r2.txt"; do
  read -r f x y <<< "$pair"
  echo "== $x vs $y: $($f "$d/$x" | wc -l | tr -d ' ') label lines"
  diff <($f "$d/$x") <($f "$d/$y") && echo "IDENTICAL"
done
grep -h "^settings" "$d/buffered_100000_q1000_smoke_r2.txt"
