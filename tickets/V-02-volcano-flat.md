# V-02: volcano (pull, one row at a time) engine + Flat search
Status: in-review | Milestone: M1 | Depends on: V-01

## Question
What does the classic iterator model cost per row on a vector scan?

## Refined
- `src/exec/volcano.rs`: `trait Operator { fn next(&mut self) -> Option<Row> }`, with Scan, Distance(query, kernel) and TopK(k). Each row is one vector (an id plus a slice). Operators are boxed (`Box<dyn Operator>`), as in the classic model; that dynamic dispatch per row is part of what we measure.
- A Flat search plan: `TopK(Distance(Scan))`.
- Timing harness in `src/bench.rs`: QPS, per-query latency p50/p99, recall@10 (must be 1.0 for Flat).
- Run 10K → 100K → 1M (SIFT), with 1,000 queries. If 1M takes too long, the ticket states the sample size used.

## Acceptance criteria
- [x] recall@10 = 1.0 at every rung (Flat search is exact)
- [ ] ns per row and QPS per rung saved in `results/V-02/` (10K and 100K done; 1M timing pending AC power)
- [x] The NEON and scalar kernels both run under volcano, so the kernel effect can be separated from the model effect

## Work log
- 2026-11-09:
  - **Engine.** `src/exec/volcano.rs`: `trait Operator<'a> { fn next(&mut self) -> Option<Row<'a>> }` with `Scan`, `Distance(query, kernel)` and `TopK(k)`, each holding its child as a `Box<dyn Operator>`, and plan `flat() = TopK(Distance(Scan))`. `Row` borrows its vector slice, so there is no per-row allocation. Design notes are in `src/exec/NOTES.md`. Test `flat_matches_brute_force`: 200 integer-valued 5-d points (many ties), 7 queries, k ∈ {1, 10, 200, 500}, all three kernels, ids identical to `data::topk`.
  - **Harness** (`src/bench.rs`, engine-agnostic). `time_queries(queries, passes, &mut |q| -> Vec<u32>)` returns per-query ns. `reps()` doubles passes until a rep takes ≥100 ms, then does 5 in-process reps. `quantile()` is a plain helper. `print_marker` / `request_p_cores` / `kernel_cell` moved here from the V-01 binary unchanged.
  - **Binary.** `src/bin/volcano.rs <n> <nq>` runs each kernel (scalar, auto, NEON; `l2sq`) under `volcano` and under `direct`, a plain loop with the same fn-pointer kernel call and the same top-k heap. Recall@10 is asserted to be exactly 1.0 before timing.
  - **Scripts.** `scripts/table.py` gates runs on the clock marker and reports median (min–max) of each metric. `scripts/gated.sh <dir> <prefix> <cmd>` generalizes `v01-gated.sh`.
  - **No new dependencies.**
- 2026-11-09: Ladder (`scripts/gated.sh results/V-02 n<rung> /usr/bin/time -l target/release/volcano <n> <nq>`).
  - **10K**, 1,000 queries: 8 kept / 0 discarded. Peak RSS ~10 MiB.
  - **100K**, 1,000 queries: 7 kept / 1 discarded. Peak RSS ~53 MiB. Projected for 1M: ~500 MiB, fine for 16 GB.
  - **1M**, 100 queries (a sample, to keep a scalar pass under 10 s): 4 attempted, **all discarded**. The machine switched to battery with Low Power Mode on at ~17:43, during 100K run 8, which the gate discarded, and stayed that way (markers ~1440–1460 ns vs 830). I stopped the batch. 1M correctness and RSS are valid: recall@10 = 1.0 for all 6 configs; peak RSS 492 MiB.

- 2026-11-09 (resumed after the rate-limit pause): still on battery with Low Power Mode on at 21:24. I waited for AC power with Low Power Mode off until 22:26, but it never came back, so no new timed runs were made. The **1M timing remains outstanding**: rerun with `scripts/gated.sh results/V-02 n1m /usr/bin/time -l target/release/volcano 1000000 100` once on AC.

- 2026-11-10 (review fixes): `direct` called `push_topk` out of line (one `bl …push_topk`, per the review and `objdump … | grep -c 'bl.*push_topk'` = 1 before the fix), while `TopK::next` inlined it. `push_topk` is now `#[inline]`. After the fix, both functions make the same out-of-line calls (`BinaryHeap::pop`, `grow_one`, `into_sorted_vec`) plus one indirect call each, and neither calls `push_topk` (`scripts/calls.sh target/release/volcano volcano6direct …TopK…4next` → `results/V-02/asm_calls.txt`; the script generalizes the earlier `v02-asm.sh`). **This supersedes the 10K/100K volcano-vs-direct numbers below; they need re-timing on AC.** The marker block size is now the named constant `MARKER_FLOATS`. `scripts/v01-table.py` was deleted.

- 2026-11-10 (V-03/V-04 review): All timing binaries are now one, `src/bin/engines.rs <v02|v03|v04|v05> <n> <nq>`. Each group runs its engines in one process; prefix `taskpolicy -c background` for E-cores. Shared setup is in `bench::start`/`bench::end`, and the recall = 1.0 assert is in `bench::run_config`. The `batch.min(n)` clamp now lives inside each `flat()`. `src/bin/volcano.rs` was folded into `engines v02` with the same configs and line format (the header no longer prints `k=`). `volcano::search` wraps its plan in `std::hint::black_box`, like the other engines. `results/V-02/asm_calls.txt` was regenerated from `engines`: `direct` makes one indirect call (the kernel) and no `push_topk` call, and `TopK::next` makes one vtable call per row. **Re-timing command:** `scripts/gated.sh results/V-02 n<rung> /usr/bin/time -l target/release/engines v02 <n> <nq>`.
## Review
- **Gated-answer review (2026-11-14). Correctness: PASS. Simplicity: FAIL.** Delete the superseded section and raw files; fix "26–32%" (the low end is 25.8%).
- **Architect decisions:**
  - Replace the "Earlier" section with a git-history pointer.
  - Delete the superseded raw files and the redundant closing bullet.
  - Add a one-line caveat: marker-gated only, with no per-rep counters, but corroborated in cycles by V-04.
  - Delete the table CSVs. The new per-rep policy (`--min-pshare 0.99 --min-ghz 3.3`) is in CLAUDE.md.

## Answer / Evidence
### Gated results (2026-11-12, AC power, Low Power Mode off); these supersede everything below this section
Commands: `scripts/gated.sh results/V-02 n<N>- /usr/bin/time -l target/release/engines v02 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M** (V-12: a 1M process must stay short to keep the clock). This binary includes the review fixes: `push_topk` inlined in both `direct` and `TopK`, and the plan wrapped in `black_box`. Tables: `results/V-02/table_{10000,100000,1000000}.txt` (+ `.csv`). Power state: `power_n*-1.txt`, AC with `lowpowermode 0` before and after.

**Caveat:** marker-gated only, with no per-rep counters, so a mid-process clock drop can't be excluded. The ratio is corroborated in cycles by V-04 (`results/V-04/table_{100000,1000000}.txt`; `--min-pshare 0.99` alone for the 48.1/35.2 ends): volcano NEON 47.5–48.1 cycles/row vs batched (1024) 35.2–35.7 is ≈1.35×, close to this ticket's volcano/direct NEON time ratio of 1.38× at 100K.

**Kept / attempted (clock-marker gate):** 10K 8/8, 100K 8/8, 1M 7/8 (`runs=` lines in the tables). The earlier stage-1 attempt under sustained heat is archived in `results/V-02/stage1-thermal/`: 10K 8/8, 100K 10/32, 1M 3/40 (`python3 -I scripts/table.py results/V-02/stage1-thermal/n<N>-*_run*.txt`). Correctness: recall@10 = 1.000000 on every line (asserted in `run_config`).

Medians over kept processes × 5 reps (n = 40, 40 and 35 per cell); min–max is in the tables. Units: ns/row, QPS, µs.

| rung | kernel | volcano ns/row | direct ns/row | volcano − direct | volcano QPS | direct QPS | volcano p50 / p99 | direct p50 / p99 |
|---|---|---|---|---|---|---|---|---|
| 10K | scalar | 99.26 | 93.14 | +6.1 | 1,007 | 1,074 | 975 / 1,165 | 928 / 971 |
| 10K | auto | 17.43 | 12.50 | +4.9 | 5,738 | 7,999 | 169 / 199 | 124 / 137 |
| 10K | neon | 14.14 | 10.00 | +4.1 | 7,070 | 10,001 | 140 / 156 | 99 / 111 |
| 100K | scalar | 97.59 | 92.28 | +5.3 | 102.5 | 108.4 | 9,649 / 10,763 | 9,216 / 9,457 |
| 100K | auto | 16.64 | 12.34 | +4.3 | 601 | 810 | 1,611 / 1,922 | 1,232 / 1,284 |
| 100K | neon | 14.31 | 10.37 | +3.9 | 699 | 964 | 1,426 / 1,587 | 1,032 / 1,105 |
| 1M | scalar | 97.58 | 92.59 | +5.0 | 10.25 | 10.80 | 97,561 / 101,700 | 92,389 / 94,093 |
| 1M | auto | 18.63 | 12.63 | +6.0 | 53.7 | 79.2 | 18,113 / 19,499 | 12,637 / 13,690 |
| 1M | neon | 14.62 | 10.68 | +3.9 | 68.4 | 93.7 | 14,392 / 16,234 | 10,542 / 11,421 |

Key lines (`results/V-02/table_100000.txt`):
```
volcano neon n=100000 recall10=1.000000 | ns_per_row | n=40 | 14.310 (13.842-20.322)
direct neon n=100000 recall10=1.000000 | ns_per_row | n=40 | 10.374 (10.099-13.657)
```

**Answer: what the classic iterator model costs per row.**
- **Volcano adds ~4–6 ns per row** over a plain loop with the same kernel call and the same top-k heap: NEON +3.9–4.1, auto +4.3–6.0, scalar +5.0–6.1. That is two virtual `next()` calls plus moving a `Row` (call structure verified in `results/V-02/asm_calls.txt` and `results/V-03/asm_calls.txt`).
- With SIMD kernels that is **25.8–32% of volcano's time**: NEON 4.1/14.14, 3.9/14.31, 3.9/14.62; auto 4.9/17.43, 4.3/16.64, 6.0/18.63. With the scalar kernel it is 5–6%, because ~92 ns of arithmetic per row hides it.
- **The kernel effect is larger than the model effect.** Under volcano, scalar → NEON is 97.6 → 14.3 ns/row at 100K (6.8×). Volcano → direct with NEON is 14.3 → 10.4 (1.38×).
- **Against V-01's raw kernel** (d = 128 gated medians in the V-01 ticket, from `results/V-01/table_g.txt`; a different process and day): NEON 7.95 ns (L1) / 10.01 ns (streaming), auto 10.03 / 10.81, scalar 90.4 / 90.6.
  - `direct` NEON at 100K/1M (10.37 / 10.68 ns, ≈ 48–49 GB/s) is at V-01's streaming ceiling.
  - Volcano NEON (14.3–14.6 ns, ≈ 35–36 GB/s) is not: volcano is bound by per-row overhead, not memory.
- **Rung barely matters** (5 MB → 51 MB → 512 MB of base): every volcano cell is within 7% of its 10K value, and the largest move is auto at 1M (18.63 vs 17.43).
- **Tail:** volcano scalar p99 is 1,165 µs vs p50 975 µs at 10K (+20%), against +5% for direct scalar. The cause is **NOT VERIFIED** (see the review-fixes entry).

### Earlier (superseded)
The pre-review and battery-period analysis, and the raw files it cited (`n10k1_*`, `n100k1_*`, `n1m1_*`, `table_{10k,100k,1m}.txt`, `power_n{10k1,100k1,1m1}.txt`, now deleted), are in git history: `git show 364fbc5:tickets/V-02-volcano-flat.md` and `git show 364fbc5:results/V-02/<file>`.
