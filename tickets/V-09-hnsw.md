# V-09: HNSW (layered proximity graph)
Status: todo | Milestone: M2 | Depends on: V-06

## Question
How fast is a graph index in RAM, and what does its access pattern look like? This is the "graph-shaped" side of the central hypothesis.

## Refined
- `src/index/hnsw.rs`: the standard algorithm (random level per node, greedy descent on upper layers, beam search with `ef` on layer 0, neighbour selection heuristic). Parameters M ∈ {8, 16, 32}, efConstruction = 200 (one value unless a reviewer asks for more), ef_search ∈ {10, 20, 40, 80, 160, 320, 640}.
- Adjacency stored as flat fixed-capacity arrays per layer (no per-node allocation), vectors stay in the base array.
- **Instrumentation (the point of this ticket):** per query count hops (expanded nodes), distance computations, and the length of the longest **dependent chain** (expansions that had to wait for the previous one's result). Counters compiled in always; they're two integer adds.
- Ladder 10K → 100K → 1M. Build single-threaded first; parallel build only if 1M build time blocks the ladder (state the time).

## Hypotheses
- HNSW reaches recall ≥ 0.95 with orders of magnitude fewer distance computations than Flat or IVF.
- Per distance it is slower than a scan: each expansion reads ~M scattered vectors, so ns per distance sits between V-01's L1 cost and the DRAM-latency rung, not at the streaming rung.
- Dependent chain length (not distance count) predicts latency on slower tiers (Chapter 8's table; tested for real in M4).

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Test: on a small set with ef ≥ n, results equal brute force
- [ ] Test: graph invariants (degree ≤ cap, every node reachable from the entry point on layer 0)
- [ ] Recall/QPS/build-time/memory table and the per-query counters in `results/V-09/`
- [ ] Answer: ns per distance vs V-01 (L1 and streaming), chain length vs ef, and recall vs QPS against V-07 at equal recall
