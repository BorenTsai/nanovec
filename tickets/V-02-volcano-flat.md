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

## Answer / Evidence
### Gated results (2026-11-12, AC power, Low Power Mode off); these supersede everything below this section
Commands: `scripts/gated.sh results/V-02 n<N>- /usr/bin/time -l target/release/engines v02 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M** (V-12: a 1M process must stay short to keep the clock). This binary includes the review fixes: `push_topk` inlined in both `direct` and `TopK`, and the plan wrapped in `black_box`. Tables: `results/V-02/table_{10000,100000,1000000}.txt` (+ `.csv`). Power state: `power_n*-1.txt`, AC with `lowpowermode 0` before and after.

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
- With SIMD kernels that is **26–32% of volcano's time**: NEON 4.1/14.14, 3.9/14.31, 3.9/14.62; auto 4.9/17.43, 4.3/16.64, 6.0/18.63. With the scalar kernel it is 5–6%, because ~92 ns of arithmetic per row hides it.
- **The kernel effect is larger than the model effect.** Under volcano, scalar → NEON is 97.6 → 14.3 ns/row at 100K (6.8×). Volcano → direct with NEON is 14.3 → 10.4 (1.38×).
- **Against V-01's raw kernel** (d = 128 gated medians in the V-01 ticket, from `results/V-01/table_g.txt`; a different process and day): NEON 7.95 ns (L1) / 10.01 ns (streaming), auto 10.03 / 10.81, scalar 90.4 / 90.6.
  - `direct` NEON at 100K/1M (10.37 / 10.68 ns, ≈ 48–49 GB/s) is at V-01's streaming ceiling.
  - Volcano NEON (14.3–14.6 ns, ≈ 35–36 GB/s) is not: volcano is bound by per-row overhead, not memory.
- **Rung barely matters** (5 MB → 51 MB → 512 MB of base): every volcano cell is within 7% of its 10K value, and the largest move is auto at 1M (18.63 vs 17.43).
- **Tail:** volcano scalar p99 is 1,165 µs vs p50 975 µs at 10K (+20%), against +5% for direct scalar. The cause is **NOT VERIFIED** (see the review-fixes entry).
- The earlier sections below come from before the review fixes or from the battery period, and are superseded.

### Earlier (superseded)
**Correctness.** recall@10 is exactly 1.0 for volcano and direct × {scalar, auto, NEON} at 10K and 100K (1,000 queries) and at 1M (first 100 queries). The binary asserts it and prints `recall10=1.000000` on every line (`results/V-02/n*_run*.txt`). Tests: `results/V-02/tests.txt` (8/8).

**SUPERSEDED, pending re-timing on AC** (the `direct` baseline then called `push_topk` out of line, which biased volcano − direct). **Per row and per query** (`results/V-02/table_10k.txt`, `table_100k.txt`). Medians over the gated processes × 5 in-process reps (n = 40 at 10K, 35 at 100K); min–max is in the tables. AC power, Low Power Mode off, QoS USER_INTERACTIVE. Both clock markers were within 10% of 830 ns for every kept process. SIFT d = 128, k = 10, `l2sq`.

| rung | kernel | volcano ns/row | direct ns/row | volcano − direct | volcano QPS | volcano p50 / p99 µs | direct p50 / p99 µs |
|---|---|---|---|---|---|---|---|
| 10K | scalar | 99.76 | 94.91 | +4.9 | 1,002 | 983 / 1,550 | 946 / 992 |
| 10K | auto | 16.94 | 13.15 | +3.8 | 5,905 | 168 / 190 | 131 / 147 |
| 10K | neon | 14.12 | 10.38 | +3.7 | 7,082 | 140 / 158 | 103 / 116 |
| 100K | scalar | 97.45 | 94.10 | +3.4 | 102.6 | 9,662 / 10,960 | 9,395 / 9,672 |
| 100K | auto | 16.21 | 12.89 | +3.3 | 617 | 1,596 / 1,833 | 1,285 / 1,332 |
| 100K | neon | 13.96 | 10.79 | +3.2 | 716 | 1,390 / 1,449 | 1,085 / 1,138 |

**What volcano costs.**
- **The operator model adds a flat ~3.2–3.8 ns per row** with SIMD kernels, whatever the kernel: volcano minus direct, with identical kernel calls and top-k. That is the two virtual `next()` calls plus moving a 32-byte `Row` up the chain. It is **20–26% of volcano's per-row time with SIMD kernels**, but only 3.4–4.9% with the scalar kernel, whose arithmetic (~90 ns/row) hides it.
- **The kernel effect is separable and larger.** Under volcano, scalar → NEON is 97.5 → 14.0 ns/row (7.0×) at 100K. Under direct it is 94.1 → 10.8 (8.7×). Volcano's fixed overhead eats part of the SIMD gain.
- **Against V-01's raw kernel cost** (d = 128, `l2sq`, from V-01's ticket): auto 10.03 ns in L1 / 10.81 ns streaming, NEON 7.95 / 10.01, scalar 90.4 / 90.6.
  - `direct` is 2–3 ns/row above the raw auto kernel and 0.8–2.4 above raw NEON: loop and top-k heap upkeep.
  - Volcano is 4–7 ns/row (auto, NEON) above the raw kernel, so with SIMD kernels 28–44% of volcano's per-row time is not distance arithmetic.
  - At 100K (51 MB, DRAM-resident) volcano NEON moves 512 B / 13.96 ns ≈ 37 GB/s, below the ~50 GB/s streaming ceiling V-01 measured. Volcano is per-row-overhead-bound, not memory-bound. Direct NEON at 10.8 ns (~47 GB/s) is already at the memory ceiling.
- **10K vs 100K:** ns/row is the same within ~5% (5 MB vs 51 MB of base), consistent with the per-row cost being compute and overhead rather than memory for volcano.
- **Volcano scalar has a fat p99** (10K: p99 1,550 µs vs p50 983; direct scalar p99 992). **NOT VERIFIED.** The reviewer sees a fixed group of slower reps with p99 at 1,549–1,585 µs, likely a clock or core change mid-rep; nothing here can show which.
- **1M timing: NOT MEASURED UNDER THE GATE (battery + Low Power Mode).** The 4 discarded processes (`n1m1_run1–4.txt`, `table_1m.txt`) are kept only as evidence of the gate working. Their numbers are NOT REPRESENTATIVE and not used here.
