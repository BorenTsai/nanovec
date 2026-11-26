# V-08: product quantization (PQ) and IVF-PQ with re-ranking
Status: in-progress | Milestone: M2 | Depends on: V-07

## Question
How much memory can compression save, what recall ceiling does it impose, and what does re-ranking with full vectors cost?

## Refined
- `src/index/pq.rs`: split d into m subspaces, k-means with 256 centroids per subspace (8-bit codes). Search by asymmetric distance (ADC): per query, an m×256 table of sub-distances; a code's distance is m table lookups summed.
- IVF-PQ: encode residuals (vector − its IVF centroid) in V-07's lists.
- Re-rank: take the top R by ADC, recompute exact distances from the base vectors (random reads), return top-k. R ∈ {k, 4k, 16k, 64k}.
- Sweep m ∈ {8, 16, 32} at d=128 (16, 8, 4 dims per subspace), nprobe as V-07. Ladder 10K → 100K → 1M.
- Report: code bytes vs float bytes, recall@10 before and after re-rank, ns per code scanned, re-rank ns per candidate, build time.

## Hypotheses
- Memory 16–64× smaller than f32 (128·4 B → m B per vector).
- PQ alone has a recall ceiling well below 1.0; re-ranking recovers it at a cost of R random reads into the base (DRAM-latency rung, ~114 ns each when cold, T-01).
- ADC scanning is table-lookup bound, not FMA bound, so it will **not** get V-01's SIMD speedup unless codes are laid out for SIMD lookup (e.g. 4-bit fast-scan). Measure first; build fast-scan only if earned.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Architect notes (2026-11-25, after V-07 and V-14 code)
- **Re-rank baseline.** The "~114 ns, T-01" figure is not a local measurement. Re-rank cost per candidate is compared against V-14's random-independent and dependent cells for the same rung, which are local. Re-rank reads are independent (all R ids are known up front), so V-14's random-independent cell is the prediction.
- **Reuse V-07.** Use `Ivf`'s k-means, lists and probe selection, and V-07’s control-cell pattern. The control is PQ with m=d at nlist=1 in the same process: SIFT components are integers 0–255, so 1-dim subspaces with 256 centroids can be exact. Its recall should be 1.0 when k-means finds every value, and its cycles per code give the lookup cost against flat’s 36.
- **Cost denominator.** Report touched = codes scanned + nlist centroids + m×256 table entries per probe (residual tables are per list), each counted in its own column.

## Acceptance criteria
- [ ] Test: with m = d (1-dim subspaces) and 256 ≥ distinct values per dim on a tiny integer set, ADC distances are exact
- [ ] Recall/memory/QPS table in `results/V-08/`
- [ ] Answer: the recall ceiling per m, the re-rank cost per candidate vs V-01's streaming cost, and when PQ is worth it
