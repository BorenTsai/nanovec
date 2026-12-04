# V-21: filtered ANN: post-filter, pre-filter, in-filter (M3, Track D1–D2)
Status: todo | Milestone: M3 | Depends on: V-20, V-07, V-09, V-15

## Question
Given a filter of selectivity s, which strategy wins at each recall target, and where does each break: post-filter (search, then drop), pre-filter (select matching rows, then scan them exactly), or in-filter (search the index but return only matching rows)? Does it matter whether the filter is correlated with the query's neighbourhood?

## Refined
- SIFT 1M (100K first) with V-20's attributes. Filters: **uncorrelated** (`category` random) and **correlated** (`category` = the row's coarse k-means cluster, so a query's filter matches its neighbourhood or not, by construction).
- **Strategies**, k = 10, recall against exact ground truth over the matching rows:
  - **post-filter:** HNSW / IVF-Flat, raising ef / nprobe until k matching results come back;
  - **pre-filter:** V-20's best selection plus an exact scan of the matches, under both layouts;
  - **in-filter:** the existing `search_with(keep)` path from V-15 (tombstones are a filter): IVF skips non-matching rows in probed lists; HNSW routes through all nodes but returns only matching ones.
- Selectivity sweep 50 / 10 / 1 / 0.1 / 0.01%; for each strategy the cheapest setting reaching recall 0.90 / 0.95 / 0.99 (cycles per query).

## Predictions (architect, before any code; arithmetic from PLAN.md §12.3)
- Pre-filter + exact scan beats HNSW at recall 0.99 below ~2.7% selectivity if matching rows are contiguous, but only below ~0.3% if scattered.
- HNSW in-filter keeps recall at 10% selectivity but needs ef rising roughly as 1/s below 1% (uncorrelated); correlated filters that exclude the query's neighbourhood are the worst case for both graph strategies.
- Post-filter wastes work roughly in proportion to 1/s.

## Acceptance criteria
- [ ] Tests: each strategy with exhaustive settings equals brute force over the matching rows
- [ ] Gated tables in `results/V-21/`
- [ ] Answer: the winning strategy per (selectivity, correlation, recall), and the crossover selectivities against the predictions
