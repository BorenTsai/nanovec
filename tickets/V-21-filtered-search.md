# V-21: filtered ANN: post-filter, pre-filter, in-filter (M3, Track D1–D2)
Status: in-progress | Milestone: M3 | Depends on: V-20, V-07, V-09, V-15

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

## Work log
- 2026-12-04 (implementer, code only, **not yet built or tested**: a timed queue was running, so no cargo):
  - **One binary**, `src/bin/filtered.rs` (`filtered sift <n> <nq>`), plus `scripts/v21-cheapest.py`. Design and rules are in `src/NOTES.md`, "Filtered search". No library code changed; the V-15 `search_with(keep)` paths are used as they are.
  - **Indexes:** V-07's IVF-Flat (nlist 4√n, seed 7) and V-09's HNSW (M 32, efC 200, seed 7), plus a same-process flat control.
  - **Attributes:** `ts`, a seeded permutation (uncorrelated), and the category, the row's cluster among 16 coarse k-means clusters (`Ivf::build`, correlated). V-20 has no code yet. Its `category` (16 values, random) and uniform `ts` have the same shape, so the two generators can merge when V-20 lands.
  - **Filters,** exactly m = round(s·n) rows, at s = 50/10/1/0.1/0.01%:
    - **uncorrelated:** `ts < m`.
    - **near / far:** whole categories by centroid distance from the query's own category, nearest or farthest first, the last one cut by ts. Near includes the query's neighbourhood by construction and far excludes it.
    - A printed check, `unfiltered_top10_in_filter`, measures that per filter.
  - **Strategies:**
    - **pre:** exact scan of the given matching rows, contiguous (a (category, ts) copy of the base) or scattered (ids). One loop for both.
    - **in:** `search_with(keep)`.
    - **post:** HNSW returns its whole unfiltered ef-beam, then filters; ef doubles until k match, giving up after n/8 distances (≈ a flat scan's cycles). IVF probes nprobe lists and doubles nprobe until k match. For IVF-Flat that is in-filter plus retries, since every probed row is scored either way.
  - **Sweeps** (nprobe 1…nlist, ef 10…n) stop at the first cell with recall ≥ 0.99 in one attempt per query, or at a flat scan's worth of work. Labels carry `touched_per_query` and `attempts_per_query`, so cycles per query = cycles_per_touched × touched.
  - **Tests** (in the binary, as `buffered.rs`): every strategy at exhaustive settings (pre both layouts, IVF in/post at nprobe = nlist, HNSW in/post at ef = n) equals `topk_among` over the matching rows. They cover every kind, every query group and m = 50%, 10%, 1% and k of n = 2,000, with filter invariants: exactly m rows, bitmap and both layouts agree, near/far own-category share. A second test checks the post-filter retries and budget, `doubling` and `query_index`.

