# V-14: same scan, three access patterns (where vectorization stops mattering)
Status: done | Milestone: M2 | Depends on: V-06, before V-09

## Question
M1 found "SIMD and batching win" for a contiguous scan. Is that a property of the *access pattern*, not of vector search? Predict, from numbers already measured, how much SIMD and batching still buy when rows are visited in random order, and when each row's address depends on the previous row's result (a graph walk). This explains HNSW (V-09) before we build it.

## Refined
- One binary, `src/bin/access.rs`, single thread, P-core. It scores a fixed sequence of rows with a given kernel, in three patterns:
  1. **contiguous:** rows 0..n in order (the M1 scan).
  2. **random, independent:** rows in a precomputed seeded permutation of 0..n. Addresses are known in advance, so the CPU can overlap misses.
  3. **random, dependent:** next row = `splitmix64(row ^ dist.to_bits()) % n`. The address depends on the distance just computed, so no overlap is possible.
- Each pattern touches n rows per pass; the sink is `black_box`ed. Patterns 1 and 2 have a batched (1024 ids, then score) and a one-at-a-time variant. Pattern 3 can only be one-at-a-time; that is the point.
- Kernels: scalar and NEON.
- **Control (not a prediction):** `dependent_l2`, the same dependent walk over only the first 2,048 rows (cache-resident). It measures the walk's own cost (hash, udiv, call) without DRAM misses, to subtract from the dependent DRAM cell.
- Data: SIFT 1M d=128 (512 MB). Synthetic d=768 at n=250K (768 MB), so a row is 24 cache lines of 128 B instead of 4 (M2 lines are 128 B). Both are far beyond the caches.
- Report per cell: ns/row and cycles/row (burst: `--min-pshare 0.99 --min-ghz 3.3`), and GB/s. Gated runs; each cell ≥100 ms.
- Run the 100K SIFT rung first (51 MB) as a smaller sanity check, then 1M.

## Predictions (architect, written before any run)
From T-01 (dependent DRAM load ≈ 114 ns at a 1 GiB working set) and V-06 (burst, 100K; single thread).

| cell | predicted | basis |
|---|---|---|
| contiguous NEON d=128 | ~10.5 ns, ~36 cycles | V-06 |
| contiguous scalar d=128 | ~92 ns | V-06 |
| **dependent NEON d=128** | ~125 ns (114 + 10.5) → **~12× contiguous** | T-01 + V-06 |
| **dependent scalar d=128** | ~206 ns (114 + 92) | T-01 + V-06 |
| **NEON gain, dependent d=128** | **~1.65×** (vs 8.8× contiguous) | ratio of the two above |
| dependent NEON d=768 | ~175 ns (114 + ~60 streaming) → ~3× contiguous | T-01 + V-01 |
| NEON gain, dependent d=768 | ~5.4× ((114 + 830) / 175) | T-01 + V-06 |
| random independent, either d | between contiguous and dependent, ≥3× faster than dependent | weak: no independent-miss throughput measured yet |
| batching, random independent | gains much less than the contiguous 1.3× (V-06) | the miss, not the call overhead, dominates |

Ways it could be wrong, each worth a finding:
- The row's other 3 (or 23) 128-B cache lines may not stream behind the first miss, making dependent rows costlier than predicted.
- TLB misses on 16 KiB pages may add to the 114 ns. 512 MB is 32K pages; T-01's 114 ns was measured at 1 GiB and may already include them.
- The hardware prefetcher may detect nothing in patterns 2 and 3. That's expected, but if pattern 2 runs near contiguous speed, the prefetcher or the CPU's overlapping of misses is doing more than assumed.

## M1 carry-over
Compare in cycles alongside ns. Single-thread ns is burst. The dependent pattern is low-power work, so it may hold full clock longer; report GHz per cell.

## Acceptance criteria
- [x] Test: on integer data, patterns 1 and 2 give the same f64 sum of distances (exact, because every distance is an integer). Pattern 3's row-id sequence equals a plain reference loop's.
- [x] Gated tables in `results/V-14/` (100K, then 1M SIFT; 250K d=768)
- [x] Answer: each prediction marked held / missed by how much, with the cause where the data shows it. In one line, what this implies for HNSW (V-09) and for slower tiers (M4).

## Work log
- 2026-11-24: filed by the architect at the user's request, as a deliberate counterpoint to M1's "vectorize everything".
- 2026-11-25 (code, untimed; for review before any timing):
  - **Code.** `src/access.rs` holds `contiguous`, `random`, `dependent` and `next_row`; notes are in `src/NOTES.md`. `src/bin/access.rs` takes `access sift <n>` or `access syn <n> <dim>`: one query, single thread, {scalar, NEON} × {contiguous b=1, contiguous b=1024, random b=1, random b=1024, dependent}. Each cell is `bench::reps` (≥100 ms × 5) and prints `ns_per_row`, `p_share` and `cycles_per_row`; `d=` in the key lets `table.py` derive GB/s.
  - **Shared helper.** `data::sample_ids` (moved from `ivf.rs`) gives the seeded permutation. `results/V-07/rebuild_check.txt` shows ivf's deterministic output is unchanged by the move.
  - **Tests.**
    - `contiguous_and_random_sum_exactly_the_same`: integer data, scalar and NEON, batch 1 and 1024.
    - `dependent_walk_matches_a_plain_reference_loop`: same sum and last row as a plain loop, and at least 300 distinct rows visited in 1000 steps over 500 rows.
    - 19/19 tests pass; build and clippy (all targets) are clean.
  - **Deviation, needs an architect decision.** The ticket's `next = splitmix64(row ^ dist.to_bits()) % n` is a fixed map of `row` when the query is fixed, so the walk cycles after ~√(πn/2) rows: ~1,250 at 1M, which is cache-resident. The test caught it (≈30 distinct rows at n = 500). `next_row` now also mixes in the step index, so the address still depends on the distance but the rows visited are ~uniform. The Predictions table is untouched.
  - **Smoke run** (unsaved, on battery, not evidence): the binary runs every cell at 10K.
  - **Architect decision (2026-11-25): step-index mixing accepted.** With a fixed query the ticket's map depends only on `row`, so the walk is a functional graph and must cycle (rho). Mixing in `step` keeps every address dependent on the distance just computed, which is the property under test. The predictions still stand as written.
- 2026-11-25 (review follow-ups, source only; build and test after the V-07 1M timing):
  - Added the `dependent_l2` control cell; see Refined.
  - `contiguous` and `random` now share one loop (`score`), differing only in `i` vs `perm[i]`, which removes the extra per-row `extend` call random paid at batch 1.
  - `next_row` is private, and `dependent` returns only the sum.
  - **Correction:** M2 cache lines are 128 B, so a row is 4 lines at d = 128 and 24 at d = 768, not 8 / 48. Fixed in the Refined and "could be wrong" text; the Predictions table is unchanged.
- 2026-11-30 (gated timing; binary built at b912108, `access` code unchanged since 309e0b6):
  - `scripts/gated.sh results/V-14 <tag> /usr/bin/time -l target/release/access sift 100000 | sift 1000000 | syn 250000 768`. AC, `lowpowermode 0` (`*-pmset.txt`, `power_*.txt`).
  - **Kept by the marker:** 8/8 (100K), 7/8 (1M: run2's end marker 1,036 ns), 7/8 (d=768: run5).
  - **Tables:** `table_<tag>_cycles.txt` (`--min-pshare 0.99`) and `table_<tag>.txt` (burst, adds `--min-ghz 3.3`). Burst reps kept: 355/480, 359/420 and 238/420.
  - **Peak RSS:** 57 MB / 780 MB / 524 MB.
  - **GHz:** NEON cells median 3.33–3.45 GHz. The dependent cell's minimum dropped to 2.52 GHz at 1M, which the burst filter removes.

## Answer
Burst ns from `table_<tag>.txt`, cycles from `table_<tag>_cycles.txt`; single thread, NEON = batch 1024 unless noted. T-01 is the pointer-chase experiment on this machine in `../experiments/T-01` (sibling lab, outside nanovec).

| prediction | measured | verdict |
|---|---|---|
| contiguous NEON d=128 ~10.5 ns, ~36 cycles | 10.32 ns, 35.3 cycles | **held** |
| contiguous scalar d=128 ~92 ns | 91.1 ns | **held** |
| dependent NEON d=128 ~125 ns, ~12× contiguous | 177.6 ns, 17.2× | **missed, +42%** |
| dependent scalar d=128 ~206 ns | 270.3 ns | **missed, +31%** |
| NEON gain, dependent d=128 ~1.65× | 1.52× (vs 8.8× contiguous) | **held within 8%**, but both terms missed and the ratio held by compensation |
| dependent NEON d=768 ~175 ns, ~3× contiguous | 365.5 ns, 6.1× | **missed, 2.1× slower** |
| NEON gain, dependent d=768 ~5.4× | 2.87× | **missed** |
| random-independent ≥3× faster than dependent | 1.96× (d=128), 1.14× (d=768) | **missed** (prediction marked weak) |
| batching random gains ≪ 1.3× | 1.05× (d=128), 1.01× (d=768) | **held**, but the in-process contiguous reference is only 1.08× (11.16 → 10.32 ns), so this doesn't show the miss dominates |

- **Causes the data shows:**
  - **Dependence costs more than the memory wait.** With the walk cache-resident (`dependent_l2`, 2,048 rows), a step costs 32.1 ns NEON vs 10.3 contiguous, and 163 ns scalar vs 91. That step includes a dependent L2 hit (1 MB > 128 KiB L1d), the hash + udiv + call, and the loss of cross-row overlap. The loss is clear for scalar: contiguous runs at 310 cycles/row, below one serial FMA chain (128 × 4 = 512 cycles), while the walk costs 570. The predictions left all three out.
  - **The memory part doesn't add up neatly.** Subtracting the control leaves 145 ns NEON and 107 ns scalar at d=128, against T-01's 114 ns (1 GiB pointer chase). The costs are not additive, so treat these as bounds, not a decomposition.
  - **At d=768, random-independent is almost as slow as dependent** (321 vs 366 ns). A 3 KB row is 24 cache lines whose misses already overlap within the row, so independence across rows adds little.
  - **A random row reads at ~9.6 GB/s (d=768) and ~5.6 GB/s (d=128), against ~50 GB/s contiguous.** Even with independent addresses, a single thread gets about 5–9× less bandwidth from random rows than from a stream.
  - **NOT VERIFIED** whether the extra over 114 ns is TLB misses (16 KiB pages), a follow-on-line stream slower than the first miss, or prefetcher behaviour. Separating them needs counters we don't have without sudo.
- **SIMD hides behind contiguous access.** NEON over random rows (90.7 ns) is no faster than scalar over contiguous rows (91.1 ns) at d=128. Vectorizing the kernel buys ~9× only when the rows stream.
- **Implication for V-09 (HNSW):** a hop's neighbours are independent random rows, so expect ~90–180 ns (300–620 cycles) per distance at 1M d=128. HNSW must compute about 9–17× fewer distances than a scan just to break even per query. The main way this could be wrong: frequently visited nodes (upper layers, hubs) stay in cache, which would make it cheaper. V-09 tests it. **Hypothesis for M4 (not measured here):** on slower tiers the dependent chain, not the distance count, sets latency, because cross-row independence buys only 1.1–2×.
