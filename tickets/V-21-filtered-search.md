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

- **Architect decisions (2026-12-04, before any build):**
  1. **`query_index` accepted.** It must assert that `q` is a whole row inside the query set.
  2. **IVF post-filter = in-filter + nprobe doubling, accepted.** `ivf::scan` scores every probed row and applies `keep` after the kernel, so filtering before or after the heap costs the same scoring. A variant that skips non-matching rows before scoring is **not measured** here; V-20 prices that primitive.
  3. **HNSW cap of n/8 distances applies to in-filter too,** so no graph strategy costs more than about a flat scan. Capped cells print `gave_up_per_query`, and gave-up queries count as misses in recall.
  4. **Pre-filter timing excludes finding the matches.** The Answer must add V-20's measured predicate cost explicitly, as an upper bound, since a secondary index could make it near zero.
  5. **1M is decided after 100K** (scale ladder). Target: one 100K process in about 10 min or less, with the cap and, if needed, 500 queries (bench's ≥ 100 ms × 5 reps per cell holds at any nq).
- 2026-12-04 (implementer, after decisions 1–5; code only, **still not built or tested**, queue running):
  - **`query_index`** asserts `q.len() == dim`, an in-range row and an exact row boundary, so a foreign slice panics.
  - **Cap.**
    - `Hnsw::search_rows` gains a `budget` that `search_layer` checks before each layer-0 expansion. Every existing caller passes `usize::MAX`: `search_with`, `insert`, and V-16's `hnsw_search` (`sq.rs`).
    - New test in `hnsw.rs`: a budget one above the uncut distance count returns identical ids, hops and distances; half that count cuts within one expansion (< 2M extra).
    - **Merge note:** the walk now has one compare per expansion, so a V-09 10K equivalence run before merge would confirm the labels are unchanged.
  - **Graph strategies give up at the cap.**
    - `hnsw_in` (V-15's keep search, capped) and `hnsw_post` (each attempt gets the remaining budget, cut mid-search) return **no ids** once a query reaches n/8 distances. A give-up therefore scores recall 0 for that query.
    - Before, post-filter "returned what it had"; that rule is replaced.
    - Labels add `gave_up_per_query` on every cell (0 for pre and IVF). `scripts/v21-cheapest.py` prints it.
  - Strategy functions now use the constant K, which keeps the graph ones at 7 arguments. The tests also check that a budget equal to the uncut work makes both graph strategies give up, and one above it changes nothing.
  - **Runtime estimate for one 100K process at 1,000 queries: ~11–12 min (arithmetic, NOT VERIFIED).**
    - About 1 min of builds.
    - IVF sweeps ~5.5 min, dominated by far and rare filters, where nprobe runs to nlist at ≤ 1 flat scan per query.
    - HNSW ~4.5 min, with capped cells at ~1 ms per query.
    - Pre ~0.5 min.
    - At 500 queries, about 7 min. The untimed smoke run will set nq.
