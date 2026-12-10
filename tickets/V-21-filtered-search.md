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
- **Architect (2026-12-04/09):** gave-up queries return nothing and score recall 0 (confirmed). Merge `v20-wip` (2c31291) and adopt `src/filter.rs`: `scan_selvec` for pre-filter, `ts_column`, and optionally `cluster_by`.
- 2026-12-09 (implementer; untimed runs while no timed run was active; all timing **NOT REPRESENTATIVE**):
  - **Build and tests** (`results/V-21/tests.txt`): `cargo build --release` and `clippy --all-targets` give no warnings. One clippy fix: a `Run` alias for a complex closure type. `cargo test --release` passes 45 (42 lib incl. V-20's 3 and the new budget test, 1 `buffered`, 2 `filtered`).
  - **Equivalence of the budget change** (`results/V-21/equivalence_10000.txt`): `hnsw sift 10000 1000` matches `results/V-09/table_10000.txt` on 25/25 labels (recall, hops, distances). `sq` matches V-16's smoke on 13/13. Checked before and after the merge.
  - **Merged `v20-wip`; adopted `filter.rs`:**
    - Pre-filter is `scan_selvec` (contiguous: the clustered copy's ids; scattered: the identity map). `pre`, `Filter.pos_ids` and the 1024-row batch are gone.
    - `ts` is `ts_column(n, 31)`, the same construction as before, so the filters are unchanged.
    - The contiguous layout is `cluster_by` on category·n + ts. A test checks that its ids are the categories' ts-ordered lists end to end.
    - `bits: Vec<bool>` stays the `keep`.
  - **Pre-adoption smoke** (`results/V-21/smoke_100000_pre_adoption*.txt`, nq 1,000): 1,825 s wall, peak RSS 215 MB. Most of the time was in dominated cells (`…_summary.txt`):
    - IVF post-filter from nprobe 1 rescans up to 2.7n rows per query at 30–48 s per cell.
    - IVF in-filter sweeps run to nlist.
    - HNSW sweeps continue while 87–99% of queries give up.
  - **Sweep stop rule tightened.** A sweep now stops at the first cell that costs as much as exact pre-filter over scattered rows or a flat scan: touched ≥ min(n, 8m) streamed-row equivalents (an IVF row = 1, an HNSW distance = 8). The recall-0.99 rule stays. Replaying the pre-adoption cells under the new rule cuts cell time 1,711 → 1,011 s at nq 1,000, or ~530 s at nq 500.
  - **Chosen nq = 500.** Post-adoption smoke (`results/V-21/smoke_100000_q500*.txt`): **630 s wall, peak RSS 254 MB.** Its markers are within 1.5% of the reference (an untimed run). `bench::reps` keeps ≥ 100 ms × 5 reps per cell at any nq.
  - **What the untimed run already shows (100K, cycles NOT REPRESENTATIVE; `…_q500_cheapest.txt`):**
    - **Correlation check** (`unfiltered_top10_in_filter`): uncorrelated ≈ s (0.51, 0.11, 0.012); near 1.00 / 0.73 / 0.11 at 50 / 10 / 1%; far ≤ 0.001 at every s.
      - Below one category (~6%), near is a random subset of the query's own category, so it carries less correlation.
    - **Uncorrelated, recall 0.99:**
      - HNSW in-filter wins at 50% (0.50M cycles vs pre contiguous 1.93M).
      - Pre-filter contiguous wins from 10% down (0.39M vs HNSW in 0.91M and IVF in nprobe 128 ~0.69M).
      - So at 100K the crossover lies between 10% and 50%. The prediction's ~2.7% is 1M arithmetic, where flat costs 10× more per query and HNSW only ~3×. Test it at 1M.
    - **Scattered vs contiguous pre-filter at 100K:** 2.4× apart at 50% (4.67M vs 1.93M), ~1.0–1.3× at ≤ 1%. The 100K base (51 MB) is partly cache-resident.
    - **HNSW in-filter work grows ~1/s.**
      - At ef 10: 891 → 2,465 → 9,540 distances at 50 / 10 / 1%.
      - At 1%, 18% of queries hit the n/8 cap (recall 0.82). At ≤ 0.1%, every query gives up.
      - So at 100K the graph breaks at ~1% under the cap, before any ef growth below 1% can be seen.
    - **Post-filter waste:** at 10% from ef 10, 4.8 attempts and 7,598 distances vs in-filter's 2,465 (3.1×). At 50%, 2.4 attempts.
      - At 1% post-filter already gives up on 99.6% of queries.
    - **Correlated near:** graph strategies win at 50% and 10%, with post ef 40 reaching 0.99 at 0.30–0.32M, cheaper than uncorrelated at 10%. At 1%, pre wins (0.044M vs HNSW in 0.70M).
    - **Correlated far is the worst case for both graph strategies, as predicted.**
      - At 50%, in-filter gives up on 94% of queries (recall 0.06). At ≤ 10%, every query gives up.
      - No HNSW cell reaches 0.90 at any selectivity. IVF needs nprobe 1024 of 1,265 at 50%.
      - Pre-filter wins every far cell.
  - **Gated command** (not started):
    ```
    scripts/gated.sh results/V-21 n100000- target/release/filtered sift 100000 500
    python3 -I scripts/table.py --min-pshare 0.99 results/V-21/n100000-[0-9]*_run*.txt > results/V-21/table_100000_cycles.txt
    python3 -I scripts/v21-cheapest.py 100000 results/V-21/table_100000_cycles.txt > results/V-21/cheapest_100000.txt
    ```
    That is ~10.5 min per process, so ~85 min per batch of 8.
