#!/bin/bash
# V-13 validation: p_share calibration (P vs background/E), 4 vs 5 busy threads, cycles per distance, one V-02 run.
# Usage: scripts/v13.sh   (from the repo root; every run goes through bench.sh, which stops off AC)
set -euo pipefail
cargo build --release
d=results/V-13; R=target/release; BG="taskpolicy -c background"
rest() { sleep 60; }
scripts/bench.sh $d cal-p 1 $R/clock 1 60 0; rest
scripts/bench.sh $d cal-e 1 $BG $R/clock 1 60 0; rest
scripts/bench.sh $d t4 1 $R/clock 4 60 30; rest
scripts/bench.sh $d t5 1 $R/clock 5 60 30; rest
scripts/bench.sh $d kern-p 1 $R/kernels; rest
scripts/bench.sh $d kern-e 1 $BG $R/kernels; rest
scripts/bench.sh $d v02 1 /usr/bin/time -l $R/engines v02 sift 10000 1000
echo "v13.sh: done"
