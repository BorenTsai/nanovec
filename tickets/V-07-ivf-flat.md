# V-07: IVF-Flat index (k-means partitions, contiguous posting lists)
Status: in-progress | Milestone: M2 | Depends on: V-06

## Question
How much exact-scan work does partitioning remove, and what recall does it cost? This is the first "scan-shaped" approximate index.

## Refined
- `src/index/ivf.rs`: k-means (Lloyd's, seeded init, fixed iteration count; trained on a sample when n is large, sample size recorded). Assign every base vector to its nearest centroid.
- **Layout decision under test:** posting lists stored as **reordered contiguous copies** of the vectors (plus an id map), so a probe is one sequential block. That doubles RAM while the base is also loaded; record it.
- Search: distances to all centroids → take `nprobe` nearest → scan those lists with the kernel and engine picked at M1 → top-k.
- Sweep: nlist ∈ {√n/4, √n, 4√n} (rounded), nprobe ∈ {1, 2, 4, 8, 16, 32, 64, 128} (capped at nlist). Ladder 10K → 100K → 1M SIFT.
- Per config report: recall@10 (tie-aware, `bench::recall_at_k`), QPS, p50/p99, vectors scanned per query, list-size distribution (min/median/max), build time, index bytes.
- Harness: `run_config` asserts recall 1.0, so add an approximate variant that reports recall instead (one function; don't fork the harness).

## M1 carry-over (architect, 2026-11-24)
- List scans use the M1 winner: single-thread push/vectorized, NEON, batch 1024 (V-03/V-04/V-06). No volcano here; that's V-10.
- Report **cycles per scanned vector** next to ns (CLAUDE.md Evidence). Single-thread ns via `table.py --min-pshare 0.99 --min-ghz 3.3` = burst. Centroid distances count as scanned vectors in a separate column.
- nq: keep every timed cell ≥100 ms; fast configs at low nprobe need more passes, not fewer queries. Ground truth exists for 1,000 queries per rung, so use all of them.
- k-means training and list building are not timed cells: report build time once per (rung, nlist), unfiltered, with the clock marker before and after, labelled sustained.
- RAM at 1M: base 512 MB + reordered copy 512 MB. Check peak RSS at 100K first and record it (`/usr/bin/time -l`).
- Training sample: at most 64·nlist and at most n vectors; 10 Lloyd iterations unless the reviewer asks for more. Record both values.

## Hypotheses (from the lesson, Chapter 8)
- Scanned vectors per query ≈ n·nprobe/nlist, and ns per scanned vector stays near the M1 flat-scan cost (~36 cycles, ~10.5 ns burst per vector at d=128; V-06), because lists are contiguous.
- Recall loss comes from queries near partition boundaries; it falls as nprobe grows. List-size skew (k-means imbalance) sets the p99.

## Acceptance criteria
- [ ] Test: with nprobe = nlist, results equal brute force (ids, ties broken like `data::topk`)
- [ ] Test: k-means on hand-made clusters recovers them
- [ ] Recall/QPS table per (rung, nlist, nprobe) in `results/V-07/`, gated runs
- [ ] Answer: ns per scanned vector vs V-01; recall vs nprobe; where IVF beats Flat (Flat from V-06) at recall ≥ 0.9, 0.95, 0.99
