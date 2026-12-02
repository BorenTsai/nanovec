# V-10: throughput under concurrency, and HNSW prefetch (Tracks A3–A4)
Status: todo | Milestone: M2 | Depends on: V-07, V-08, V-09

## Question
Every M2 number so far is one query on one thread, in a short burst. How many queries per second can each index serve on this machine, what limits each one (memory bandwidth, memory latency or compute), and does the winner change under load? Separately: can HNSW hide its random reads by prefetching a node's neighbours?

## Refined
- **Throughput.** QPS against threads 1, 2, 4, 8, parallel over queries (one index shared read-only, per-thread scratch), for Flat, IVF-Flat, IVF-PQ and HNSW at the 1M configs that reach recall 0.95 and 0.99 (`results/V-07`, `V-08`, `V-09` speedup files). Report QPS, p_share and per-thread GHz; for the scans, machine-wide GB/s.
- **Sustained.** Each cell at its best thread count for ≥ 60 s, with effective GHz per 5 s window (V-12's method).
- **HNSW prefetch.** Issue loads for all neighbours of the expanded node before computing any distance; assert identical results; cycles per distance at 1M against V-09.
- Dropped from the first version (plan revision, 2026-12-02): IVF under volcano (predictable at ≈ 1.33× from V-06 and V-07) and random-vs-streamed reads (done by V-14).

## Hypotheses (architect, before any code)
- IVF-Flat at 1M and recall 0.99 touches ~39.6K vectors (~20 MB per query), so it flattens at 2–4 threads near V-05's ~64 GB/s ceiling: at most ~3,000 QPS machine-wide.
- HNSW is latency-bound (V-14, V-09) and IVF-PQ is compute-bound with 32× fewer bytes per vector, so both keep scaling to 4 P-cores. The index ranking under load can differ from the single-thread one.
- Sustained: NEON scans lose ~28% after 20–40 s (V-12); latency-bound HNSW loses less (weak: power draw not measured).
- Prefetch lowers HNSW's cost per distance by at most V-14's gap between dependent and independent random reads (1.96× at d = 128).

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Tests: identical results with and without prefetch, and single- vs multi-threaded
- [ ] Gated tables in `results/V-10/`, including the ≥ 60 s sustained cells
- [ ] Answer: QPS per index and thread count, the limiting resource of each, and whether the ranking changes under load
