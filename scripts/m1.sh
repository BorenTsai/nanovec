#!/bin/bash
# M1 timing batch: pending V-02..V-05 runs, then the V-06 sweep, each rung through gated.sh (≥5 marker-passing runs).
# Aborts unless on AC power with Low Power Mode off. Usage: scripts/m1.sh [engines|v06]   (default: both, from the repo root)
set -euo pipefail
stage=${1:-all}
case "$stage" in all|engines|v06) ;; *) echo "m1.sh: unknown stage $stage (want all|engines|v06)" >&2; exit 2 ;; esac
ac() { pmset -g batt | grep -q "AC Power" && pmset -g | grep -Eq "lowpowermode +0"; }
ac || { echo "m1.sh: not on AC power with Low Power Mode off; aborting" >&2; pmset -g batt >&2; exit 1; }
cargo build --release
E="/usr/bin/time -l target/release/engines"
if [ "$stage" != v06 ]; then
for v in v02 v03 v04 v05; do
  dir=results/V-${v#v}
  for rung in "10000 1000" "100000 1000" "1000000 100"; do
    set -- $rung
    ac || { echo "m1.sh: power changed; stopping before $v n=$1" >&2; exit 1; }
    scripts/gated.sh "$dir" "n$1-" $E "$v" sift "$1" "$2"
  done
done
# V-05 E-core set (qualitative: the clock marker discards E-core runs, so it bypasses the gate).
scripts/bench.sh results/V-05 e100k 5 taskpolicy -c background $E v05 sift 100000 1000
fi
[ "$stage" = engines ] && { echo "m1.sh: engines done"; exit 0; }
# V-06: synthetic d ∈ {32, 128, 384, 768} plus SIFT d=128; d=384/768 skip 1M (1.5-3 GB of RAM while swapping).
for rung in "10000 100" "100000 100" "1000000 100"; do
  set -- $rung
  ac || { echo "m1.sh: power changed; stopping before V-06 n=$1 sift" >&2; exit 1; }
  scripts/gated.sh results/V-06 "n$1-sift-" $E v06 sift "$1" "$2"
  for d in 32 128 384 768; do
    [ "$1" = 1000000 ] && [ "$d" -gt 128 ] && continue
    ac || { echo "m1.sh: power changed; stopping before V-06 n=$1 d=$d" >&2; exit 1; }
    scripts/gated.sh results/V-06 "n$1-syn-d$d-" $E v06 syn "$1" "$2" "$d"
  done
done
echo "m1.sh: done"
