# V-24: indexes with vectors on SSD (M4, Track C1–C2)
Status: todo | Milestone: M4 | Depends on: V-07, V-08, V-09, V-10; sibling lab T-05, T-08

## Question
Move the full vectors from RAM to the NVMe SSD, behind our own page pool with uncached I/O (T-08's `F_NOCACHE` design), with RAM capped at 10% and 1% of the data. Which index wins per query now, and does a graph's random-read pattern lose as the plan predicts?

## Refined
- SIFT 100K, then 1M; the existing on-disk base and index files, no new datasets (disk is limited: under 1 GB of new files).
- **Storage:** 16 KiB pages read with `F_NOCACHE` into a fixed pool (LRU or CLOCK, whichever is simpler); pool = 10% or 1% of the vector bytes; everything else (centroids, graph adjacency, PQ codes, attribute data) in RAM, stated per index.
- **Indexes:** IVF-Flat (lists laid out contiguously on disk), HNSW (vectors on SSD, adjacency in RAM), IVF-PQ (codes in RAM, full vectors on SSD for re-rank). DiskANN-style graphs only if HNSW's numbers earn them.
- **I/O modes:** one read at a time (queue depth 1), and each search step's reads issued in parallel (all of a hop's neighbours; all of a probe's lists; all re-rank candidates).
- **Report per query:** SSD reads, bytes read, pool hit rate, wall-clock latency (p50, p99) at matched recall 0.9 / 0.95 / 0.99; single query stream first.

## Predictions (architect, before any code; from PLAN §12.3, T-05, T-08)
- A cold random 16 KiB read costs ~107 µs at queue depth 1 (T-08), ~600× a streamed in-RAM vector. HNSW at recall 0.99 (~2,800 distances, ~90 hops at 1M) then costs ~0.3 s per query at QD1 with a cold pool, and IVF-Flat (~128 lists, ~20 MB) ~20 ms: **IVF wins by ~15×**.
- Issuing each hop's neighbours in parallel cuts HNSW to roughly hops × one read latency (~10 ms) plus bandwidth, within ~2× of IVF-Flat (NOT VERIFIED: depends on the SSD's parallel IOPS, ~105K at 32 threads in T-05).
- **IVF-PQ is the SSD winner:** codes in RAM do the search, and ~40–160 re-rank reads go out in one parallel round: ~1–2 ms per query.
- A 10% pool helps HNSW more than IVF (upper layers and hub nodes are reused across queries); at 1% neither is cached.

## Acceptance criteria
- [ ] Tests: on-SSD search returns exactly the in-RAM search's ids for each index and setting
- [ ] Gated tables in `results/V-24/` (100K, then 1M), with the page cache verified cold (T-08's `resid`)
- [ ] Answer: the winning index per recall target and pool size, and each prediction's verdict
