# V-11: recall/QPS Pareto curves on SIFT1M and GloVe-100, with a reference check
Status: todo | Milestone: M2 | Depends on: V-07, V-08, V-09

## Question
Which index wins at which recall target, on two datasets with different difficulty, and are our implementations fair (not strawmen)?

## Refined
- Pareto curves (recall@10 vs QPS, single thread and 8 threads) for Flat, IVF-Flat, IVF-PQ (+re-rank), HNSW on SIFT1M.
- GloVe-100 enters here (first use): download per `scripts/`, record sha256, angular distance as dot product on normalized vectors (the `dot` kernels from V-01), ground truth via `gt` with the same tie-aware check. Ladder 10K → 100K → 1.18M.
- Build time, index bytes and peak RSS vs n (100K → 1M): Track B2.
- **Reference check:** one established library (candidate: `hnsw_rs` or `usearch`) built in a separate throwaway crate under `refcheck/`, so nanovec stays dependency-free. Same data, comparable parameters; we compare curve shape and rough position only, never use it as a building block.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Curves (CSV + table) for both datasets in `results/V-11/`; disk use for GloVe recorded
- [ ] Reference library within a stated factor of our HNSW at equal recall, or the gap explained
- [ ] Answer: the first rows of the properties map for "data fits in RAM": which index per recall target and dataset
