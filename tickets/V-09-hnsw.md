# V-09: HNSW (layered proximity graph)
Status: in-progress | Milestone: M2 | Depends on: V-06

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

## Architect notes (2026-11-25, after V-07, V-08 and V-14 code)
- **Tie the access pattern to V-14.** V-14 measures one distance under contiguous, random-independent and dependent access on the same data. HNSW cycles per distance should sit between V-14's random-independent and dependent cells: neighbours of one node are independent, and hops are dependent. The prediction, before any timing, is closer to random-independent at M ≥ 16, because each hop issues M independent reads. The Answer places the HNSW number on that scale.
- **Chain length:** the number of layer-0 expansions on the path where each expansion's node came from the previous expansion's distances. Counting hops as the chain is fine if the code documents that every expansion depends on the heap state the previous one left. Say which one is used in `src/NOTES.md`.
- **Control in the same process:** at ef ≥ n on 10K, recall must be 1.0 and the distance count ≤ n·(M+1). Cycles per distance there are a cache-resident reference.
- **Build cost decides the 1M plan.** Measure single-thread build time at 100K for each M (sustained, markers before and after). If the projected 1M build × 3 M values × 5 gated processes exceeds ~2 h, stop and report before any 1M timing. Don't add graph save/load or a parallel build without asking.
- **Memory:** report adjacency bytes separately from the base, plus peak RSS at 100K before going to 1M.

## Acceptance criteria
- [ ] Test: on a small set with ef ≥ n, results equal brute force
- [ ] Test: graph invariants (degree ≤ cap, every node reachable from the entry point on layer 0)
- [ ] Recall/QPS/build-time/memory table and the per-query counters in `results/V-09/`
- [ ] Answer: ns per distance vs V-01 (L1 and streaming), chain length vs ef, and recall vs QPS against V-07 at equal recall
