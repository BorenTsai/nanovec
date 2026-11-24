# V-10: execution models on IVF and HNSW (Tracks A2–A4)
Status: todo | Milestone: M2 | Depends on: V-07, V-09

## Question
Does the execution-model result from M1 carry over to real indexes? In particular, can batching help graph search, whose work arrives in small dependent steps?

## Refined
- IVF probe under volcano vs the M1-chosen batch engine, at the V-07 config that reaches recall ≥ 0.95.
- HNSW expansion two ways: (a) one neighbour distance at a time, (b) gather a node's ~M neighbour vectors and score them as one batch (prefetch the rows first). Same recall by construction; assert identical results.
- Random vs streamed cost inside nanovec: score V vectors chosen at random from the 1M base vs V contiguous vectors (V = 10K). This checks the lesson's estimate "one random DRAM access ≈ 11 streamed distances" (currently NOT VERIFIED, built from T-01 + V-01).
- Thread scaling 1→8 for IVF (parallel over lists) and HNSW (parallel over queries; one query is a dependent chain).

## Hypotheses
- IVF behaves like Flat: batching gives the M1 speedup.
- HNSW gains little from batching because each batch is only M rows and the next batch depends on this one; prefetching the neighbours helps more than batching does.
- The random/streamed ratio is ~10× at d=128 in DRAM.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Results identical between the engine variants (tests)
- [ ] Tables in `results/V-10/`; random-vs-streamed table with gated runs
- [ ] Answer: does the scan engine choice from M1 matter for each index, and why
