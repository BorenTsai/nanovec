# V-25: indexes on simulated remote storage (M4, Track C1–C3)
Status: todo | Milestone: M4 | Depends on: V-24; sibling lab T-06, T-11

## Question
With the vectors behind a simulated object store (T-06's local range server with injected round-trip time of 1 / 20 / 80 ms; no real cloud endpoint, no credentials), how many dependent round trips does each index make per query, and does "time ≈ dependent rounds × RTT + bytes ÷ bandwidth" (T-11) predict its latency?

## Refined
- SIFT 100K, then 1M if it runs in reasonable time. Objects: IVF lists (one object per list or packed with a manifest), HNSW vectors (one range per node), IVF-PQ full vectors for re-rank.
- Metadata (centroids, adjacency, PQ codes, manifest) cached in RAM, as T-11's best design.
- **Reads:** exact byte ranges vs T-06's merged ranges vs fixed 16 MiB pages (read amplification, Track C3).
- **Report per query:** requests, dependent rounds, bytes fetched, latency at each RTT; compare with the formula.

## Predictions (architect, before any code)
- HNSW at recall 0.99 makes ~90 dependent rounds (one per hop, neighbours fetched together): ~1.8 s at 20 ms RTT. IVF-Flat with a cached manifest makes ~1 round of parallel list GETs but moves ~20 MB (~0.2 s at T-06's 100 MB/s link). IVF-PQ with codes in RAM makes 1 round of ~40–160 parallel re-rank GETs: ~2 RTT, **the remote winner by ~10× at 20 ms**.
- The formula predicts every index's latency within ±20% (T-11's rule held in 47/47 tests on synthetic objects).
- Merged ranges cut IVF's requests but not its rounds; 16 MiB pages multiply its bytes for small lists.

## Acceptance criteria
- [ ] Tests: remote search returns exactly the in-RAM ids
- [ ] Gated tables in `results/V-25/`, server-side counts of requests and bytes saved
- [ ] Answer: rounds, bytes and latency per index and RTT, and the formula's error
