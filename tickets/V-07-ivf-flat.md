# V-07: IVF-Flat index (k-means partitions, contiguous posting lists)
Status: todo | Milestone: M2 | Depends on: V-06

## Question
How much exact-scan work does partitioning remove, and what recall does it cost? This is the first "scan-shaped" approximate index.

## Refined
- `src/index/ivf.rs`: k-means (Lloyd's, seeded init, fixed iteration count; trained on a sample when n is large, sample size recorded). Assign every base vector to its nearest centroid.
- **Layout decision under test:** posting lists stored as **reordered contiguous copies** of the vectors (plus an id map), so a probe is one sequential block. That doubles RAM while the base is also loaded; record it.
- Search: distances to all centroids → take `nprobe` nearest → scan those lists with the kernel and engine picked at M1 → top-k.
- Sweep: nlist ∈ {√n/4, √n, 4√n} (rounded), nprobe ∈ {1, 2, 4, 8, 16, 32, 64, 128} (capped at nlist). Ladder 10K → 100K → 1M SIFT.
- Per config report: recall@10 (tie-aware, `bench::recall_at_k`), QPS, p50/p99, vectors scanned per query, list-size distribution (min/median/max), build time, index bytes.
- Harness: `run_config` asserts recall 1.0, so add an approximate variant that reports recall instead (one function; don't fork the harness).

## Hypotheses (from the lesson, Chapter 8)
- Scanned vectors per query ≈ n·nprobe/nlist, and ns per scanned vector stays near V-01's streaming cost (~10 ns at d=128), because lists are contiguous.
- Recall loss comes from queries near partition boundaries; it falls as nprobe grows. List-size skew (k-means imbalance) sets the p99.

## Acceptance criteria
- [ ] Test: with nprobe = nlist, results equal brute force (ids, ties broken like `data::topk`)
- [ ] Test: k-means on hand-made clusters recovers them
- [ ] Recall/QPS table per (rung, nlist, nprobe) in `results/V-07/`, gated runs
- [ ] Answer: ns per scanned vector vs V-01; recall vs nprobe; where IVF beats Flat (Flat from V-06) at recall ≥ 0.9, 0.95, 0.99
