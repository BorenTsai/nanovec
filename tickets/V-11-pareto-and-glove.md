# V-11: fairness and generality: reference HNSW, the IVF sweep edge, GloVe and high dimension
Status: todo | Milestone: M2 | Depends on: V-07, V-08, V-09

## Question
Before "HNSW does 1.7–1.8× less work than IVF-Flat" (V-09) goes further: are our implementations fair rather than strawmen, did V-07's sweep cut IVF short, and does the ranking hold on a harder distribution and at modern embedding dimensions?

## Refined
- **Reference check.** One established HNSW library (candidates: `hnsw_rs`, `usearch`) in a throwaway crate under `refcheck/`, so nanovec stays dependency-free. Same SIFT1M data, M and efConstruction matched; compare recall against distances per query and against QPS. Curve shape and rough position only; never a building block.
- **IVF sweep edge.** V-07's best 1M cells sat at nlist 4000 and the nprobe cap of 128. Extend at 1M to nlist 8000 and 16000, nprobe up to 512, reported as V-07 does.
- **Datasets.** GloVe-100 (angular: the `dot` kernels on normalized vectors; download through `scripts/`, sha256 recorded) at 100K and 1.18M, and one high-dimensional set at 100K (candidate: GIST-960 from ANN-benchmarks; download size recorded before use; the user manages disk). Ground truth through `gt` with the tie-aware check.
- Pareto curves come from the existing V-07/V-08/V-09 sweeps plus these runs; no separate sweep (plan revision, 2026-12-02).

## Hypotheses (architect, before any code)
- Our HNSW needs at most ~1.5× the reference's distances at equal recall (no basis for a tighter bound; the keepPruned deviation can move it either way).
- A larger nlist narrows HNSW's lead at 1M: centroid distances are 10–30% of IVF's work at nlist 4000.
- At d = 960 a random row costs relatively less against a streamed one (V-14: 17× at d = 128, 6× at d = 768), so HNSW's lead grows.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Reference library within a stated factor of our HNSW at equal recall, or the gap explained
- [ ] IVF extension table, and curves for both new datasets, in `results/V-11/`; disk use recorded
- [ ] Answer: the "data fits in RAM" rows of the map for the new datasets, and whether V-09's ranking survives
