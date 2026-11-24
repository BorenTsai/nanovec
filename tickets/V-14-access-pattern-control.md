# V-14: same scan, three access patterns (where vectorization stops mattering)
Status: todo | Milestone: M2 | Depends on: V-06, before V-09

## Question
M1 found "SIMD and batching win" for a contiguous scan. Is that a property of the *access pattern*, not of vector search? Predict, from numbers already measured, how much SIMD and batching still buy when rows are visited in random order, and when each row's address depends on the previous row's result (a graph walk). This explains HNSW (V-09) before we build it.

## Refined
- One binary, `src/bin/access.rs`, single thread, P-core. It scores a fixed sequence of rows with a given kernel, in three patterns:
  1. **contiguous:** rows 0..n in order (the M1 scan).
  2. **random, independent:** rows in a precomputed seeded permutation of 0..n. Addresses are known in advance, so the CPU can overlap misses.
  3. **random, dependent:** next row = `splitmix64(row ^ dist.to_bits()) % n`. The address depends on the distance just computed, so no overlap is possible.
- Each pattern touches n rows per pass; the sink is `black_box`ed. Patterns 1 and 2 have a batched (1024 ids, then score) and a one-at-a-time variant. Pattern 3 can only be one-at-a-time; that is the point.
- Kernels: scalar and NEON.
- Data: SIFT 1M d=128 (512 MB). Synthetic d=768 at n=250K (768 MB), so a row is 48 cache lines instead of 8. Both are far beyond the caches.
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
- The row's other 7 (or 47) cache lines may not stream behind the first miss, making dependent rows costlier than predicted.
- TLB misses on 16 KiB pages may add to the 114 ns. 512 MB is 32K pages; T-01's 114 ns was measured at 1 GiB and may already include them.
- The hardware prefetcher may detect nothing in patterns 2 and 3. That's expected, but if pattern 2 runs near contiguous speed, the prefetcher or the CPU's overlapping of misses is doing more than assumed.

## M1 carry-over
Compare in cycles alongside ns. Single-thread ns is burst. The dependent pattern is low-power work, so it may hold full clock longer; report GHz per cell.

## Acceptance criteria
- [ ] Test: all three patterns over the same row set with the scalar kernel return the same sum of distances for patterns 1 and 2. For pattern 3, a reference loop gives an identical sequence of row ids.
- [ ] Gated tables in `results/V-14/` (100K, then 1M SIFT; 250K d=768)
- [ ] Answer: each prediction marked held / missed by how much, with the cause where the data shows it. In one line, what this implies for HNSW (V-09) and for slower tiers (M4).

## Work log
- 2026-11-24: filed by the architect at the user's request, as a deliberate counterpoint to M1's "vectorize everything".
