# V-09: HNSW (layered proximity graph)
Status: review | Milestone: M2 | Depends on: V-06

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
- [x] Test: on a small set with ef ≥ n, results equal brute force
- [x] Test: graph invariants (degree ≤ cap, every node reachable from the entry point on layer 0)
- [x] Recall/QPS/build-time/memory table and the per-query counters in `results/V-09/`
- [x] Answer: ns per distance vs V-01 (L1 and streaming), chain length vs ef, and recall vs QPS against V-07 at equal recall

## Work log
- 2026-11-25 (code + untimed 10K check):
  - **Index.** `src/hnsw.rs` (flat module): `Hnsw::{build, search, bytes, layer_count, max_degree, reachable_on_layer0}`, with flat per-layer adjacency arrays and `Stats { hops, dists }`. Notes, including which count is the chain (the hop count), are in `src/NOTES.md`.
  - **Tests.** 25/25 pass; build and clippy (all targets) are clean.
    - `ef_at_least_n_equals_brute_force`: 400 synthetic points, M ∈ {4, 8}, k ∈ {1, 10, 400}; ids equal `data::topk`, and distances ≤ n·(M+1) + efC.
    - `degrees_are_capped_and_layer0_is_connected`: 2,000 points, M ∈ {4, 16}; degree ≤ cap (2M on layer 0, M above), and all 2,000 nodes are reachable from the entry point on layer 0.
  - **Deviation, for the architect.** The heuristic keeps pruned connections, filling to the cap. Without it, the first test found an unreachable node at M = 4.
  - **Binary.** `src/bin/hnsw.rs`, run as `hnsw sift <n> <nq>`: a same-process flat vectorized NEON control, then for M ∈ {8, 16, 32} one build (efConstruction 200; build line with `build_s`, `adjacency_bytes`, layers, base bytes, markers before/after) and ef ∈ {10, 20, 40, 80, 160, 320, 640}, plus ef = n at n ≤ 10K as the control. Labels carry the mean `hops_per_query` and `dists_per_query`; cost is per distance (touched = dists).
  - **Untimed 10K check** (`hnsw sift 10000 50`, unsaved, not evidence; the machine was on battery):
    - Build: 0.76 s (M = 8), 1.38 s (16), 3.66 s (32).
    - Adjacency: 0.95 / 1.50 / 2.78 MB against the 5.1 MB base.
    - The ef = n control gives recall 1.0 with ~10,060–10,100 distances (≤ n·(M+1)). Recall at ef = 10 is 0.886 / 0.962 / 0.984.
  - **Build projection, NOT VERIFIED.** Insert work grows ~n log n, so 100K ≈ 12.5× and 1M ≈ 150× the 10K time: 1M ≈ 1.9 / 3.5 / 9.2 min for M = 8 / 16 / 32 at 10K's per-distance cost. The 10K graph sits in L2 while 1M's base is DRAM-resident, so the real figure is likely 2–3× higher; V-14's dependent/random cells will say by how much. **That makes 3 M × 5 gated processes at 1M ≈ 2.4–3.6 h, over the architect's ~2 h budget, so 1M needs a decision after the 100K build times are measured.**
  - **Projected memory at 1M.** Adjacency ≈ 95 MB (M = 8), 150 MB (16), 280 MB (32), from 10K × 100, layer 0 dominating at 2M·4 B per node. One graph is alive at a time, so peak RSS ≈ 512 MB base + ≤ 280 MB adjacency + ~10 MB ≈ 0.8 GB. Check at 100K first.
- **Architect decision (2026-11-25): keep pruned connections, accepted.** This is the paper's `keepPrunedConnections` option. Without it the reachability test fails at M=4. hnswlib's default differs, so recall is not compared against hnswlib numbers.
- **The 1M plan stays open until 100K build times are measured.** The untimed projection (2.4–3.6 h for 3 values of M × 5 processes) is over budget, so the user decides between options: fewer values of M at 1M, fewer gated processes for the build cell only, or graph save/load.
- **Architect decision (2026-11-25, from the code review): a new node selects M neighbours on every layer** (paper Alg. 1). 2M on layer 0 is only the shrink cap. That makes it standard apart from keepPruned, the one documented deviation.
- In the Answer, "chain" means the whole path (greedy steps on the upper layers plus layer-0 pops).
- Peak RSS is reported next to the visited scratch (4n B). The per-layer `slot` map (4n B per layer) is accepted as is: smaller is not earned yet.
- 2026-11-25 (review follow-ups):
  - **Correctness.** A new node now selects **M** neighbours on every layer (paper Alg. 1); the 2M cap on layer 0 only bounds back-link re-pruning. keepPruned fill was accepted by the architect. The reachability test still passes (2,000/2,000 at M ∈ {4, 16}).
  - **Tighter test.** At ef ≥ n, distances ≤ n + (nodes on layers ≥ 1)·(M + 1). Layer 0 computes each node once thanks to the visited marks, and greedy steps compute ≤ M + 1 without revisiting. That bound is near n and would catch a visited-mark bug.
  - **Simplicity.**
    - Dropped `pub m`.
    - `max_degree`, `reachable_on_layer0` and the new `upper_layer_nodes` are test-only.
    - `Stats` derives only `Default`.
    - The binary sums hops and dists in one pass.
    - The level draw is split into lines.
    - `Cand` derives `Clone, Copy`, built once per candidate (volcano.rs; no behaviour change).
    - The NOTES record the architect's acceptance and the M-vs-cap rule.
  - 25/25 tests pass; build and clippy (all targets) are clean.
  - **Untimed 10K re-check** (`hnsw sift 10000 50`, unsaved, on battery, not evidence):
    - Build: 0.57 s (M = 8), 0.80 s (16), 1.42 s (32), down from 0.76 / 1.38 / 3.66 s because new nodes now link to M, not 2M, on layer 0.
    - Adjacency: 0.95 / 1.50 / 2.78 MB, unchanged because capacity is allocated up front.
    - Recall at ef = 10: 0.870 / 0.952 / 0.986. The ef = n control still gives recall 1.0 with ~10,060–10,100 distances.
  - **Revised 1M projection, NOT VERIFIED.**
    - About 150× the 10K time gives 1.4 / 2.0 / 3.6 min per M, roughly 7 min for all three, or 14–21 min per process with the 2–3× DRAM factor.
    - × 5 gated processes ≈ 1.2–1.75 h, now under the ~2 h budget but close. Measure the 100K build first.
- 2026-12-01 (gated 10K and 100K, AC, `lowpowermode 0`): kept 8/8 at both. Peak RSS 16.6–18.9 MB (10K), 102–114 MB (100K). 100K build: 10.1–10.6 / 15.2–17.5 / 25.0–30.1 s (M = 8 / 16 / 32), ~19× the 10K builds (n log n alone predicts 12.5×). Tables and summaries in `results/V-09/`.
- **User decision (2026-12-01): 1M with all three M, 5 processes** (projection 2.7–4 h for 8 was over budget). Run as `scripts/bench.sh results/V-09 n1000000-1 5 /usr/bin/time -l target/release/hnsw sift 1000000 1000`; any marker failures are rerun as `n1000000-2` for the shortfall.

## Answer, part 1: 10K and 100K (2026-12-01, revised after review; 1M pending)
Evidence: `results/V-09/{summary,speedup}.txt` and `table_<n>{,_cycles}.txt`, 8/8 runs kept at both rungs. Cycles unless marked burst. Burst reps dropped below 3.3 GHz: 224 of 1,000 at 10K, 203 of 880 at 100K (V-07's 100K burst table: 811 of 1,000). `speedup.txt` comes from `scripts/v07-speedup.py`, which now also reads HNSW rows (cycles per query = cycles per distance × distances); V-07 and V-08 output unchanged.

**Against Flat and IVF-Flat (V-07), speedup vs Flat in cycles per query:**

| recall | 10K HNSW | 10K IVF-Flat | 100K HNSW | 100K IVF-Flat |
|---|---|---|---|---|
| ≥ 0.90 | 15.8× | 9.1× | 33.2× | 19.5× |
| ≥ 0.95 | 11.0× | 6.1× | 20.6× | 19.5× |
| ≥ 0.99 | 6.8× | 4.8× | 12.4× | 8.4× |

Every best HNSW cell is M = 32 except 10K at ≥ 0.90 (M = 16). At 100K, ≥ 0.95 is nearly a tie: HNSW 0.174M cycles (recall 0.970) vs IVF-Flat 0.190M (0.951). Each column uses its own same-process Flat control (3.60M vs 3.69M cycles at 100K). Burst QPS is not compared: V-07's 100K burst cells rest on as few as 2 reps.

**Why: far fewer distances, each far dearer.** At 100K HNSW computes 607–1,317 distances per query for those cells against IVF-Flat's 4,207–11,292 touched vectors (4.9–8.6× fewer, per threshold), at 179–220 cycles each against IVF-Flat's 39–45 (4.0–5.7× dearer).

**Cost per distance on V-14's scale (100K, NEON):** contiguous 36–38 cycles, random-independent 271–291, dependent 400.
- HNSW costs 179–321 cycles per distance, rising with ef at every M: 179–200 at ef = 10, 294–321 at ef = 640.
- The cheap end sits below V-14's random-independent cell. That is consistent with more cache hits (upper layers, frequent nodes) or more memory-level parallelism (10–28 independent loads per hop) than uniform random reads; the two are **not separated** (no cache counters).
- **The rise with ef is not memory evidence.** At 10K, where everything is cached, cost per distance rises by about the same amount (74 → 187 cycles at M = 32, ef 10 → 640) as at 100K (179 → 294). Most of the rise is heap and visited-set work. So the architect's prediction ("near random-independent at M ≥ 16") matching at ef ≥ 160 says nothing about the access pattern.
- In burst ns at 100K: 52.6–94.7 ns per distance, 5–9.5× V-01's NEON d = 128 streaming cost (10.0 ns) and 6.6–12× its L1 cost (7.95 ns).

**Chain length vs ef:** layer-0 hops are at least ef by construction (`search_layer` stops only when the best candidate is worse than the worst result, so every result was expanded). The measured excess over ef, upper-layer steps included, is 5.3–13.5 and depends on M and n (100K M = 8: 10.4–13.5; 10K M = 32: 5.3–6.3). Distances per hop grow with M: at 100K, ef = 40, there are 9.5 / 17 / 28 for M = 8 / 16 / 32, below 2M. Whether that is because visited nodes are skipped or because layer-0 degree is between M and 2M (new nodes link M) is **NOT VERIFIED**: degree was not measured.

**Control (ef ≥ n, 10K):** recall 1.0 with 10,059–10,098 distances (≤ n + upper-layer work, as tested). It costs 467–603 cycles per distance, 13–17× Flat's 35, and the gap grows with M.

**Build and memory:**
- Single-thread build, sustained and ungated: 10K 0.57–0.58 / 0.78 / 1.36–1.63 s; 100K 10.1–10.6 / 15.2–17.5 / 25.0–30.1 s (M = 8 / 16 / 32). Per-M medians grow 18–20× from 10K to 100K, more than n log n alone (12.5×).
- Adjacency: 0.95 / 1.50 / 2.78 MB at 10K and 9.5 / 15.4 / 27.8 MB at 100K, against 5.1 / 51.2 MB of base vectors (19–54%).
- Peak RSS 16.6–18.9 MB at 10K, 102–114 MB at 100K. Unlike IVF-Flat, HNSW keeps no second copy of the base.
- 2026-12-01/02 (1M, `scripts/bench.sh results/V-09 n1000000-1 5 /usr/bin/time -l target/release/hnsw sift 1000000 1000`, AC, `lowpowermode 0`): kept 5/5 by marker.
  - Run 1 took 61 min wall clock against 22 min of CPU. The Mac idle-slept on AC at 21:30 (`pmset -g log`). Its cycles are within 4.3% of runs 2–5 in all 21 cells (mean 2.2%) and its build times match, so it is kept. `bench.sh` now wraps each run in `caffeinate -i`.
  - Build: 217.7–221.3 / 345.0–359.7 / 571.3–596.6 s (M = 8 / 16 / 32), ~22× the 100K medians. Peak RSS 795–796 MB. Adjacency 102.9 / 158.4 / 282.2 MB against the 512 MB base. Burst reps dropped below 3.3 GHz: 125 of 550.

## Answer, part 2: 1M (2026-12-02)
Evidence: `results/V-09/{summary,table}_1000000*.txt` and `speedup.txt`. Cycles throughout.

**HNSW against IVF-Flat at 1M, speedup vs Flat in cycles per query** (each from its own same-process Flat control, 35.06M vs 36.21M):

| recall | HNSW (M = 32) | IVF-Flat (V-07, nlist 4000) | HNSW / IVF-Flat |
|---|---|---|---|
| ≥ 0.90 | 106.0× (ef 20, recall 0.922) | 61.8× | 1.7× |
| ≥ 0.95 | 63.8× (ef 40, 0.975) | 35.7× | 1.8× |
| ≥ 0.99 | 36.8× (ef 80, 0.993) | 20.1× | 1.8× |

HNSW's lead grows with n: 1.0–1.7× at 100K, 1.7–1.8× at 1M.

**The same trade, sharper:** HNSW computes 1,088–2,772 distances against IVF-Flat's 13,368–39,630 touched vectors (12–14× fewer), at 304–343 cycles each against 44–45 (6.9–7.6× dearer). V-14's implication for V-09 (90–180 ns per distance, so 9–17× fewer distances to break even against a scan) is the right order: against IVF-Flat the break-even is the 6.9–7.6× cost ratio, and HNSW clears it by 1.7–1.8×.

**Cost per distance on V-14's scale (1M, NEON):** contiguous 35–38, random-independent 309–323, dependent 616. HNSW costs 278–446 cycles. The cheapest cells (M = 16 at ef = 10; M = 32 at ef ≤ 20: 278–304) sit below the random-independent cell again; cache hits or memory-level parallelism, not separated. Cost rises with ef by +108 cycles at M = 32 (278 → 386), about the same as the cache-resident 10K rise (+113), so again mostly heap and visited-set work. From 100K to 1M the same cell rises 179 → 278 cycles at M = 32, ef = 10.

**Chain:** hops exceed ef by 8.1–17.1 at 1M (M = 8: 13.3–17.1; M = 32: 8.1–10.4), up from 5.3–13.5 at 10K–100K. More upper layers at 1M (8 / 6 / 5 for M = 8 / 16 / 32) add greedy steps. The chain is still set mostly by ef.

**Build and memory:**
- A 1M build takes 3.6 / 5.9 / 9.8 min single-threaded (M = 8 / 16 / 32), ~22× the 100K build for 10× the data. That is against IVF-Flat's 178 s at nlist 4000 (V-07): HNSW M = 32 costs 3.3× IVF-Flat's build for 1.8× its query speed.
- Memory: adjacency adds 20–55% to the base (103–282 MB), and peak RSS is 0.80 GB. IVF-Flat's reordered copy peaks at 1.20–1.57 GB. **At 1M HNSW is both faster at every recall and smaller in RAM than IVF-Flat; it pays in build time.**
- Writes: insert and delete cost are V-15's question, not measured here.
