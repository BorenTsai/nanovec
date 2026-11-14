# V-05: morsel-driven parallel execution
Status: in-review | Milestone: M1 | Depends on: V-04

## Question
How does a vector scan scale across cores when work is split into small morsels handed out dynamically, compared with a static split?

## Refined
- `src/exec/morsel.rs`: the base vectors are split into morsels (a size parameter). Workers (`std::thread::scope`) claim the next morsel through an `AtomicUsize`, run the push/vectorized pipeline on it, and keep a thread-local top-k. The top-k lists are merged at the end.
- Baseline: a static split into T equal ranges.
- Sweep threads 1, 2, 4, 8 and morsel size, at 100K and 1M. Record P-core vs E-core effects (the M2 has 4P + 4E, so a static split should suffer when E-cores lag).
- Batch many queries per pass vs one query per pass, if that turns out to be the dominant factor; report it.

## Acceptance criteria
- [x] recall@10 = 1.0
- [x] Scaling curves (QPS vs threads) for morsel vs static, saved in `results/V-05/`
- [x] Answer explains the scaling limit with evidence: memory bandwidth vs E-core imbalance vs merge cost

## Work log
- 2026-11-10 (untimed; the machine is on battery with Low Power Mode on):
  - **Engine.** `src/exec/morsel.rs`: `search_morsel` (atomic claim) and `search_static` (T equal ranges). Both run V-04's push pipeline per worker and merge thread-local top-k by (distance, id); notes are in `src/exec/NOTES.md`.
  - **Tests.** `parallel_matches_brute_force_with_ties`: ids equal `data::topk` for threads ∈ {1, 2, 3, 8} × size ∈ {1, 7, 64, 1000 (> n = 200)} × k ∈ {1, 10, 200, 500} × auto/NEON, on integer data with many ties. 13/13 tests pass.
  - **Binary.** `src/bin/morsel.rs <n> <nq>`: NEON, threads ∈ {1, 2, 4, 8} × size ∈ {1024, 16384}, morsel vs static, all in one process via `bench::run_config`, with recall@10 asserted to be 1.0. For E-cores, prefix the command with `taskpolicy -c background`.
  - **Disassembly** (`scripts/calls.sh target/release/morsel 6morsel6worker 6morsel5merge` → `results/V-05/asm_calls.txt`). The worker calls `push::flat` and then makes the pipeline's indirect calls; the morsel claim is a single `ldadd`.
  - **Pending:** timing at 100K and 1M on AC: `scripts/gated.sh results/V-05 n<rung> /usr/bin/time -l target/release/morsel <n> <nq>`, plus one E-clamped set.

- 2026-11-10 (V-03/V-04 review): each worker's pipeline is `black_box(push::flat(..))`. `worker` makes the same two-slot vtable calls as `push::search` (`results/V-03/asm_calls.txt`; `results/V-05/asm_calls.txt` removed). All timing binaries are now one, `src/bin/engines.rs <v02|v03|v04|v05> <n> <nq>`. Each group runs its engines in one process; prefix `taskpolicy -c background` for E-cores. Shared setup is in `bench::start`/`bench::end`, and the recall = 1.0 assert is in `bench::run_config`. The `batch.min(n)` clamp now lives inside each `flat()`. `src/bin/morsel.rs` → `engines v05`. **Timing command:** `scripts/gated.sh results/V-05 n<rung> /usr/bin/time -l target/release/engines v05 <n> <nq>`, plus one E-clamped set with `taskpolicy -c background`.
## Review
- **Final M1 fixes (2026-11-14):**
  - The 10K T = 1 effective-GHz shortfall is the per-query spawn/join wait (wall time with no cycles), not the clock, so `--min-ghz` is invalid for spawning cells; the policy now says so, and the `table_*_t1.txt` filtered tables were removed.
  - ghz/T is allowed only as an explicit exception (p_share = 1.00, T ≤ 4, lower bound).
  - The two spawn-cost bullets are merged into one.

## Answer / Evidence
### Gated results (AC power, Low Power Mode off)
Command: `scripts/gated.sh results/V-05 n<N>- /usr/bin/time -l target/release/engines v05 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M**. NEON kernel. threads ∈ {1, 2, 4, 8} × size ∈ {1024, 16384}, morsel vs static, all in one process. Power: `results/V-05/power_n*-1.txt`, AC with `lowpowermode 0`.

**Kept / attempted:** 10K 8/8, 100K 8/8, 1M 8/8 (`results/V-05/table_{10000,100000,1000000}.txt`). recall@10 = 1.000000 on every line.
- **Gate disclosure:** the 1M rerun (01:44) passed only after ff2fc27 added a 10 s rest before the end marker. The first 1M attempt kept 1/40 (`results/V-05/attempt1-endmarker/`). The 10K and 100K runs (00:34, 00:36) predate that change, so **the gate is not the same across rungs**.

**Reporting policy** (architect, 2026-11-14):
- **No `--min-ghz` filter on any V-05 cell, T = 1 included.** Every morsel/static query spawns and joins its workers, so wall time includes waits with no counted cycles. That lowers effective GHz for reasons other than the clock: tiny-n T = 1 is 82.7k cycles in 31.7 µs ≈ 2.6 GHz. T = 1 cells are compared in cycles/row.
- Multi-thread cells: ns/row plus p_share. Their cycles/row is total CPU cost summed over threads, including E-core cycles, so it is never compared with single-thread cycles. Summed ghz is not quoted.
- **Exception:** ghz/T (summed cycles / ns / T) may be quoted as a lower bound on per-thread clock, and only when p_share = 1.00 and T ≤ 4.

ns/row (QPS) medians, unfiltered, with p_share in brackets for T = 8:

| rung | engine | T=1 | T=2 | T=4 | T=8 |
|---|---|---|---|---|---|
| 10K | morsel 1024 | 12.79 (7,820) | 8.35 (11,981) | 8.16 (12,252) | 11.46 (8,722) [0.96] |
| 10K | static 1024 | 12.81 (7,806) | 8.60 (11,634) | 8.59 (11,636) | 11.96 (8,364) [0.96] |
| 10K | morsel 16384 | 12.84 | 13.55 | 14.33 | 15.74 [0.99] |
| 10K | static 16384 | 12.80 | 8.87 | 8.58 | 11.57 [0.97] |
| 100K | morsel 1024 | 12.51 † | 9.38 (1,067) | 8.61 (1,162) | 8.93 (1,120) [0.51] |
| 100K | static 1024 | 15.02 † | 9.06 (1,103) | 8.54 (1,171) | 9.14 (1,094) [0.56] |
| 100K | morsel 16384 | 13.55 † | 9.20 | 8.77 | 8.96 [0.67] |
| 100K | static 16384 | 13.32 † | 9.22 | 8.66 | 9.31 [0.57] |
| 1M | morsel 1024 | 10.75 (93.0) | 8.16 (122.6) | 7.98 (125.3) | 8.02 (124.8) [0.57] |
| 1M | static 1024 | 10.73 (93.2) | 8.15 (122.7) | 8.00 (125.0) | 8.02 (124.7) [0.58] |
| 1M | morsel 16384 | 10.65 | 8.37 | 8.08 | 8.08 [0.57] |
| 1M | static 16384 | 10.71 | 8.43 | 8.05 | 8.11 [0.56] |

† **T = 1 is compared in cycles/row.**
- At 10K, effective GHz is 3.15 in every T = 1 cell (`table_10000.txt`, ghz 3.05–3.19 per rep). That is the spawn/join wait inside a ~128 µs query, which adds wall time with no cycles. It is not evidence of a clock drop.
- At 100K the same wait is < 2% of a ~1.3 ms query, yet morsel 1024 vs static 1024 is 12.51 vs 15.02 ns at equal cycles (36.3 vs 35.5, `table_100000.txt`). So **that gap is a clock difference, not an engine difference.**
- At 1M, T = 1 runs at 36.0–36.5 cycles/row and 10.65–10.75 ns.

Spawn + join + merge baseline (`scripts/gated.sh results/V-05 tiny-n1000- /usr/bin/time -l target/release/engines v05 syn 1000 1000 128` → `results/V-05/table_tiny_n1000.txt`, 8/8 kept). With n = 1,000 synthetic rows the scan is small, so per-query time is mostly **spawn + join + merge combined; merge is not separated, and the ~1,000-row scan (≈ 10 µs at V-02's ~10 ns/row, cross-process estimate) is included**. Morsel 1024 / static 1024:

| T | µs per query (1 / QPS) | total cycles per query (cycles/row × 1000) |
|---|---|---|
| 1 | 31.7 / 31.7 | 82.7k / 82.2k |
| 2 | 38.3 / 33.7 | 129.5k / 136.5k |
| 4 | 44.5 / 46.4 | 236.3k / 276.9k |
| 8 | 71.8 / 76.5 | 543.1k / 561.1k |

**Answers.**
- **Scaling stops at 2–4 threads, at the memory-bandwidth ceiling.** At 1M (the most clock-stable rung): T = 1 → 2 → 4 → 8 gives 10.7 → 8.15 → 7.98 → 8.02 ns/row, so 1.32× at T = 2, 1.34× at T = 4 and nothing after. 512 B / 7.98 ns ≈ 64 GB/s of aggregate scan bandwidth. Two threads already reach ~63 GB/s (512 / 8.15). At 100K the curve is the same shape (best 8.54–8.77 ns at T = 4). The ~64 GB/s ceiling is measured; that it is the DRAM limit and not something else is **NOT VERIFIED** (no bandwidth counters).
  - Under the policy exception (p_share = 1.00, T ≤ 4), ghz/T at 1M is ≥ 3.30 at T = 2 and ≥ 3.19 at T = 4 (lower bounds). So the flat curve is not a clock collapse.
- **E-core imbalance barely shows**, because the scan is bandwidth-bound well before T = 8. At T = 8, p_share falls to 0.51–0.67 at 100K and 0.56–0.58 at 1M (E-cores join), yet ns/row doesn't get worse than at T = 4. Static is 0–4% behind morsel at T = 8 (100K: 9.14 vs 8.93 at size 1024, 9.31 vs 8.96 at 16384; 1M: equal).
- **Morsel size matters when morsels outnumber work.** At 10K a 16384-row morsel holds the whole base, so one worker does everything and morsel-16384 is *slower* with more threads (12.84 → 15.74 ns) while static-16384 still splits (8.58 at T = 4). With 1024-row morsels, morsel and static are within ~5% everywhere (largest gap: 10K T = 4, 8.16 vs 8.59).
- **Spawn + join + merge cost** is 32–77 µs per query from T = 1 to 8 (tiny-n table, combined and including the small scan). That is significant at 10K, where a query takes ~80–130 µs and T = 8 is slower than T = 4 (11.46 vs 8.16 ns/row), and under 1% at 1M (~8 ms per query). Batching queries per pass to amortize it was not implemented.
- **E-cores alone** (qualitative, ungated: `taskpolicy -c background`, `results/V-05/table_e100k.txt` with `--no-marker-gate`, 5 runs, marker medians 1,329–3,376 ns): 100K morsel 1024 goes from ~75 ns/row at T = 1 to ~24–25 ns at T = 4–8, with p_share 0.00. The E clock under background QoS varies (marker), so these are **NOT REPRESENTATIVE** in absolute terms.
