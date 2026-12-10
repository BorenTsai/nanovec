# V-21: filtered ANN: post-filter, pre-filter, in-filter (M3, Track D1–D2)
Status: done | Milestone: M3 | Depends on: V-20, V-07, V-09, V-15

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
- [x] Tests: each strategy with exhaustive settings equals brute force over the matching rows (`results/V-21/tests.txt`)
- [x] Gated tables in `results/V-21/` (100K: `table_100000_cycles.txt`, `cheapest_100000.txt`; 1M crossover: `table_1000000_cycles.txt`, `cheapest_1000000.txt`)
- [x] Answer: the winning strategy per (selectivity, correlation, recall), and the crossover selectivities against the predictions (in review)


## Answer
### 100K (all three filters)
**Evidence.**
- **Run.** `scripts/gated.sh results/V-21 n100000- target/release/filtered sift 100000 500`: batch 1 (2026-12-09, binary eb3e32f), k = 10, nq = 500.
  - 7 of 8 processes were kept. run5 was discarded: its end marker read 946.3 ns.
  - 526 of 8,925 reps were dropped below p_share 0.99.
  - 175 of 254 cells have fewer than the full 35 reps (26–34).
- **Tables.**
  - `results/V-21/table_100000_cycles.txt` (`table.py --min-pshare 0.99`).
  - `results/V-21/cheapest_100000.txt` (`v21-cheapest.py`): cycles per query = median `cycles_per_touched` × `touched_per_query`. Flat is 3.594M.
- **"None"** means a strategy's sweep stopped before reaching that recall, for one of three reasons (src/NOTES.md, "Sweeps"):
  - at the n/8 graph cap, where queries give up and score 0;
  - at ≥ 50% give-ups;
  - once its first attempt cost as much as scattered pre-filter or flat.

  It means "not reachable below that bound", not "unreachable".

**Winner at recall ≥ 0.99, M cycles per query** (in brackets: the runner-up first, then other strategies):

| s | uncorrelated | near (filter holds the query's neighbourhood) | far (filter excludes it) |
|---|---|---|---|
| 50% | HNSW in ef 40 **0.494** (post ef 80 0.496; pre contiguous 1.933) | HNSW post ef 40 **0.294** (in 0.300) | pre contiguous **1.918** (IVF nprobe 1024: 4.148) |
| 10% | pre contiguous **0.408** (HNSW in ef 10: 0.573; IVF in nprobe 256: 1.147) | HNSW post ef 40 **0.310** (pre contiguous 0.395) | pre contiguous **0.384** (scattered 0.730; IVF, all 1,265 lists: 5.426) |
| 1% | pre contiguous **0.047** (scattered 0.055†; HNSW none) | pre contiguous **0.044** (scattered 0.055†; IVF in 0.598; HNSW in 0.684) | pre contiguous **0.044** |
| 0.1% | pre contiguous **0.008** | pre contiguous **0.007** | pre contiguous **0.007** |
| 0.01% | pre, both layouts **0.001** | pre contiguous **0.001** | pre contiguous **0.001** |

† **Cache-resident.** The 1% scattered price, 54.7 cycles per row, comes from rows that stay in cache; V-20 measured 277.4 at 100K.
- At that price scattered costs 0.277M, or 0.413M with the find term.
- It still beats every index cell (IVF in 0.590M at 0.95; none reaches 0.99), so the winner holds.

At lower recall targets the index strategies reach further down:
- Uncorrelated 10% at 0.90 and 0.95: IVF in nprobe 64, 0.338M, beats pre contiguous at 0.408M.
- Near 10%: HNSW in ef 10 at 0.153M (0.90); post ef 20 at 0.229M (0.95).

**Prediction 1, crossovers (PLAN arithmetic for 1M: contiguous pre beats HNSW at 0.99 below ~2.7%, scattered below ~0.3%).** Tested at 1M below. At 100K:
- **Contiguous pre-filter (uncorrelated)** wins at ≤ 10% and loses at 50%, so the crossover lies between 10% and 50%. At near 10% it loses: contiguous pre costs 0.395M against HNSW post's 0.310M.
- **Scattered pre-filter (uncorrelated)** loses to HNSW in at 10% (1.907M vs 0.573M). At ≤ 1% it beats every index strategy, so its crossover lies between 1% and 10%.
  - At 1% it costs 0.055M, but that price is cache-resident (†). At V-20's 277.4 cycles per row it would cost 0.277M, or 0.413M with the find term, and still beat every index cell.
- **Arithmetic check (not a measurement):** s\* = HNSW cost / (cycles per matching row × n).
  - Contiguous rows cost 38.7 cycles at 50% and 40.8 at 10%. Against HNSW in at 0.494–0.573M, s\* = 12.8–14.0%.
  - Scattered rows cost 104.0 cycles at 50% and 190.7 at 10% here. V-20's same `scan_selvec` costs 253.3 (10%) and 277.4 (1%) at 100K, and V-14's random rows cost 290.6.
    - Against HNSW in at 0.573M, s\* = 3.0% with V-21's 10% price, or 2.1–2.3% with V-20's.
    - The 4.8% from my first draft paired two 50% cells, outside the 1–10% bracket.
  - The contiguous s\* and the scattered s\* (with either price) fall inside the measured brackets.
- **The find term is excluded.** V-20's cheapest selection vector at 100K costs 1.24–1.68 cycles per table row, which is 0.12–0.17M per query (`results/V-20/table_100000_cycles.txt` on main: `ts` 10% branchless 1.677, 1% branchy 1.354, 0.1% branchy 1.236).
  - Added at 10%, contiguous pre costs 0.408 + 0.168 = 0.576M against HNSW in's 0.573M, which is a **tie**. This is a loose upper bound: the contiguous layout finds its ≤ 16 runs by binary search, not by a column scan.
  - At 1% pre still wins: 0.047 + 0.135 = 0.182M, and no graph cell reaches 0.99. Scattered pre at V-20's price also wins (0.413M, †).
  - The find term is an upper bound: an attribute index (V-22) would remove most of it.
- **What 100K implies for 1M (NOT VERIFIED, arithmetic):**
  - The filter itself raises HNSW's cost. At 100K, in-filter at 0.99 costs 1.7–2.0× the unfiltered 0.289M (`results/V-09/speedup.txt`).
    - That ratio comes from s ≥ 10% only; at 100K the in-filter is already capped at 1%.
  - With the same ratio at 1M (unfiltered 0.952M), filtered HNSW would cost H ≈ 1.63–1.89M.
  - **Without the find term,** the thresholds would sit near 4.2–4.9% contiguous (V-20 1M: 38.4–39.1 cycles per row) and 0.50–0.64% scattered (V-20 1M: 293–328), 1.6–2.1× PLAN's.
  - **With it:** V-20's selection-vector find costs 1.2–1.7M at 1M (1.225–1.652 cycles per row, `results/V-20/table_1000000_cycles.txt`), and s\* = (H − find)/(c·n).
    - Contiguous: ≈ 0–1.7%. The low end is negative, so ≈ 0; the high end is (1.89 − 1.225)M / 38.4M.
    - Scattered, with the ≤ 1% branchy find of 1.225–1.353M: ≈ 0.1–0.2%.
    - Both are below PLAN's 2.7% and 0.3%.

**Prediction 2a, HNSW in-filter keeps recall at 10%:** **held.** Uncorrelated 10% at ef 10 reaches recall 0.9928 with 2,481 distances, 0.573M.

**Prediction 2b, ef rising ~1/s below 1%:** **not tested.**
- At 100K the in-filter hits the n/8 cap already at 1%: at ef 10, 26% of queries give up and recall is 0.740. At ≤ 0.1% every query gives up.
- Above 1% its work at ef 10 grows sublinearly in 1/s: 2.8× for 5× lower s (896 → 2,481 distances, 50 → 10%), then 4.1× for 10× (10,147 at 1%, already capped).

**Prediction 2c, filters that exclude the neighbourhood are the worst case for both graph strategies:** **held.**
- **Far:** every HNSW sweep stopped at its first cell, ef 10 (≥ 50% give-ups), with recall ≤ 0.063. Higher ef was not run; under the n/8 cap it can only add work (NOT VERIFIED).
  - At 50% and ef 10, in-filter gives up on 93.6% of queries and post-filter on 99.8%. At ≤ 10% every query gives up.
  - IVF reaches 0.99 only near-exhaustively, above flat's 3.594M: nprobe 1024 of 1,265 at 50% (4.148M), all lists at 10% (5.426M).
  - Pre-filter wins every far cell.
- **Near is the best case:** at 10% the graph wins at 0.310M, against 0.573M for HNSW on the uncorrelated filter.

**Prediction 3, post-filter wastes work roughly in proportion to 1/s:** **partly held.** The waste grows as s falls, sublinearly over the measured range, and then the cap stops it.
- **HNSW post from ef 10:**
  - 50%: 2.4 attempts and 2,095 distances.
  - 10%: 4.8 attempts and 7,604 distances, 3.6× for 5×.
  - 1%: 99.8% of queries give up.
  - At the cheapest 0.99 cells, post costs 1.00× in-filter at 50% (0.496M vs 0.494M) and 1.56× at 10% (0.894M vs 0.573M).
- **IVF post equals IVF in by construction:** the same rows are scored (0.716M vs 0.717M at 50%). Its only extra cost is retries. From nprobe 1 at 0.01% it takes 11.9 attempts over 2.65n rows: 13.118M cycles, 3.65× flat.

**Layouts and caveats.**
- **Cycles per matching row at ≥ 10%,** scattered against contiguous: uncorrelated 104 / 191 vs 38.7 / 40.8; near 84 / 170; far 83 / 73.
- **At ≤ 1% the two layouts converge** (44–125 cycles per row in both). Per-query fixed costs dominate small m, and the 16 query groups touch at most 16·m rows, which fit in cache at 100K. Small-m per-row prices are therefore optimistic (src/NOTES.md).
- **NOT VERIFIED:** whole-category "scattered" filters may hold id runs, because SIFT stores neighbouring descriptors at nearby ids.
- **NOT VERIFIED:** far 10% scattered (73 cycles per row) is cheaper than far 50% (83), possibly because far filters overlap across query groups and their rows stay cached.

### 1M (uncorrelated filter only)
**Evidence.**
- **Run.** `scripts/gated.sh results/V-21 n1000000- target/release/filtered sift 1000000 250 crossover`: batch 1 (2026-12-10; binary c3ec2eb, source a123b0a), nq = 250.
  - 8 of 8 processes were kept.
  - 8 of 1,600 reps were dropped below p_share 0.99.
  - 7 of 40 cells have fewer than the full 40 reps.
- **Tables.** `results/V-21/table_1000000_cycles.txt` and `results/V-21/cheapest_1000000.txt`. Flat is 36.057M cycles per query.
- **Scope.** The uncorrelated filter at 10 / 3 / 1 / 0.3 / 0.1%, with pre-filter (both layouts), HNSW in and HNSW post. No IVF.

**Cheapest cell per strategy, M cycles per query (recall; HNSW setting):**

| s | pre contiguous | pre scattered | HNSW in | HNSW post (cheapest ≥ 0.99) |
|---|---|---|---|---|
| 10% | 3.855 | 29.119 | 1.108 (0.978, ef 10); 1.889 (0.995, ef 20) | 1.695 (0.990, ef 160) |
| 3% | 1.186 | 8.906 | 2.774 (0.996, ef 10) | 4.689 (0.999, ef 320) |
| 1% | 0.414 | 2.583 (cold: 3.193‡) | 6.883 (0.998, ef 10) | 13.764 (0.999, ef 640) |
| 0.3% | 0.126 | 0.387 (cold: ~0.96–0.98‡) | 16.725 (0.9996, ef 10) | none: 53% give up |
| 0.1% | 0.048 | 0.069 (cold: 0.328‡) | 36.741 (0.956, ef 10; 4.4% give up) | none: 97% give up |

‡ **Cheaper than cold (partly cached at 1%, 82 MB; NOT VERIFIED: no cache counters).** Scattered rows cost 291–297 cycles at 10–3%, but 258, 129 and 69 at 1 / 0.3 / 0.1%. The 16 query groups touch at most 16·m rows, which is 8–25 MB at ≤ 0.3%.
- The cold prices are V-20's at 1M: 319.3 cycles per row at 1% and 328.0 at 0.1%, with 0.3% taken between them (interpolated, NOT VERIFIED).
- At those prices scattered still beats HNSW at ≤ 1%.
- Contiguous pre is near V-20's cold prices (38.5 / 41.4 / 47.6 cycles per row at 10 / 1 / 0.1%, against V-20's 38.6 / 39.1 / 46.2), so it needs no cold adjustment.

**Measured crossovers, HNSW against pre-filter (no find term).** The brackets are the same at recall 0.90, 0.95 and 0.99:
- **Contiguous: between 3% and 10%.**
  - At 10% HNSW wins: in ef 10 at 1.108M for 0.90/0.95, post ef 160 at 1.695M for 0.99, against 3.855M.
  - At 3% pre wins: 1.186M against HNSW in's 2.774M.
  - Log-interpolating HNSW's cost between 10% and 3% puts s\* near 4.9% (0.90/0.95) and 5.6–5.8% (0.99) (NOT VERIFIED).
  - **Interpolation:** H(s) = H₁₀·(s/0.1)^b, with b = ln(H₃/H₁₀)/ln 0.3; pre = c·s·n, with c = 38.5 (contiguous) or 297–319 (scattered). s\* is where the two meet. For scattered, the 3% and 1% cells take the place of 10% and 3%.
- **Scattered: between 1% and 3%.**
  - At 3% HNSW wins (2.774M against 8.906M).
  - At 1% scattered wins (2.583M, or 3.193M at V-20's cold price, against HNSW in's 6.883M).
  - Interpolated, s\* ≈ 1.5–1.6% (NOT VERIFIED).

**With V-20's 1M find term** (a selection-vector column scan: 1.225–1.652M per query, i.e. 1.2–1.7M; `results/V-20/table_1000000_cycles.txt`: branchless 1.582–1.652, branchy 1.225–1.353 at ≤ 1%):
- **Contiguous at 3% becomes a tie.** Pre costs 1.186 + 1.35–1.65 = 2.54–2.84M against HNSW in's 2.774M. V-20 has no 3% find: 1.35 is its 1% branchy price and 1.65 its 10% branchless one (NOT VERIFIED).
  - So the bracket moves to ~3%, with 1% still a clear pre win: 0.414 + 1.353 = 1.77M against 6.883M.
  - This is an upper bound. In this layout the matching rows are ≤ 16 runs found by binary search, so there the find is ~0.
- **Scattered is unchanged at 1–3%.**
  - At 1%: 3.193M cold + 1.353M = 4.55M against 6.883M, so pre still wins.
  - At 3%: ≥ 10.1M against 2.774M, so HNSW still wins.
  - Interpolated, s\* ≈ 1.3% (NOT VERIFIED).

**Against the predictions.**
- **PLAN §12.3 (2.7% contiguous, 0.3% scattered, from unfiltered HNSW at 0.95M): missed without the find term.** The measured brackets are 3–10% and 1–3%, so scattered is 3–10× higher than predicted by bracket, and ~5× at the interpolated 1.5–1.6% (NOT VERIFIED).
  - The cause is measured: the filter raises HNSW's cost as s falls. In-filter costs 1.9M at 10% (recall 0.995, 2.0×), 2.8M at 3%, 6.9M at 1% and 16.7M at 0.3%, against 0.952M unfiltered (`results/V-09/speedup.txt`). At 1% that is 7.2×.
    - V-09 is another batch: its flat costs 35.06M against 36.06M here, so these ratios carry that ~3% offset.
  - With the find term, contiguous lands at ~3%, near PLAN's 2.7%. That agreement is a coincidence of two omissions: a higher HNSW cost and an added find cost (NOT VERIFIED that they cancel elsewhere).
- **My 100K-based extrapolation** (4.2–4.9% contiguous and 0.50–0.64% scattered without find; 0–1.7% and 0.1–0.2% with find):
  - **Contiguous without find: partly held.** It sits inside the 3–10% bracket, but at 0.99 the interpolated 5.6–5.8% is above the predicted 4.2–4.9%.
  - **Scattered: missed** (1–3% measured), and **both with-find figures missed** (too low).
  - The extrapolation carried the 1.7–2.0× filtered/unfiltered ratio from s ≥ 10%. At 1M the ratio rises to 2.9× at 3% and 7.2× at 1% (2.774 and 6.883 against 0.952M).

**Prediction 2b at 1M (HNSW in needs ef rising ~1/s below 1%): wrong in form.**
- ef 10 already reaches recall ≥ 0.99 at 3%, 1% and 0.3% (0.996 / 0.998 / 0.9996). Only 10% needs ef 20.
- Instead the work rises by itself. A rare filter keeps the beam expanding until it has found ef matches: 3,215 → 7,608 → 17,843 → 40,048 → 79,693 distances at 10 → 0.1%. That is ~2.0–2.4× per 3–3.3× step in 1/s, roughly s^−0.7 (NOT VERIFIED as a law).
- At 0.1% HNSW in costs 36.7M, 1.02× a flat scan.

**Prediction 3 at 1M (post-filter waste ~1/s): partly held, sublinear.**
- From ef 10, post-filter takes 4.8 / 6.5 / 8.1 attempts and 9.8K / 24.9K / 57.2K distances at 10 / 3 / 1%.
- Against the cheapest in-filter cell at 0.99, post costs 0.90× at 10% (1.695M vs 1.889M; its one-shot ef 160 beam is efficient), 1.69× at 3% and 2.0× at 1%.
  - The 1% figure is the cheapest measured cell. The first-attempt rule stopped that sweep at ef 640 (12,674 × 8 ≥ 80,000), so ef 1280 was not run.

**Where the cap bites at 1M (n/8 = 125K distances).**
- **In-filter:** no give-ups down to 0.3% (40K distances). At 0.1%, 4.4% of queries give up and recall is 0.956, so 0.99 is not reached.
- **Post-filter:** 53% give up at 0.3% and 97% at 0.1%.
- **Every capped cell is one pre-filter wins by ≥ 17×**:
  - contiguous by 133× (0.3%: 0.126M against 16.7M) and 765× (0.1%: 0.048M against 36.7M);
  - scattered at V-20's cold price by 17× (~0.96–0.98M) and 112× (0.328M).
  - So the cap changes no winner at 1M (NOT VERIFIED for uncapped graph runs, which can only cost more).

## Review
- **Code, round 1: correctness FAIL, simplicity FAIL.** The uncorrelated filter used the same rows for every query; the post-filter sweep stopped on total cost; graph sweeps continued past their give-ups. There were also the simplicity items. All are fixed in eb3e32f. The timed batch run before the fix is set aside in `results/V-21/aborted-2026-12-09-same-rows/` and never cited.
- **Code, round 2 (merge and V-20 adoption): FAIL.** Fixed with round 1 before any cited timing.
- **100K Answer: FAIL with 6 text fixes,** applied in c3ec2eb.
- **1M Answer: FAIL with 6 text fixes, every number verified correct,** applied in this commit along with the optional fixes.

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
  - **Pre-adoption smoke** (`results/V-21/smoke_100000_pre_adoption*.txt`, nq 1,000): 1,825 s wall, peak RSS 215 MB. Most cells were dominated (`…_summary.txt`, from `scripts/v21-cells.py`):
    - IVF post-filter from nprobe 1 rescans up to 2.7n rows per query.
    - IVF in-filter sweeps run to nlist.
    - HNSW sweeps continue while 87–99% of queries give up.
  - **Sweep stop rule tightened.** A sweep now stops at the first cell that costs as much as exact pre-filter over scattered rows or a flat scan: touched ≥ min(n, 8m) streamed-row equivalents (an IVF row = 1, an HNSW distance = 8). The recall-0.99 rule stays. Replaying the pre-adoption cells under the new rule gives an estimated 1,711 → 1,011 s of cells at nq 1,000, or ~530 s at nq 500. **NOT VERIFIED:** arithmetic over the saved cells; the replay was not saved.
  - **Chosen nq = 500.** Post-adoption smoke (`results/V-21/smoke_100000_q500*.txt`): **630 s wall, peak RSS 254 MB.** Its markers are within 1.5% of the reference (an untimed run). `bench::reps` keeps ≥ 100 ms × 5 reps per cell at any nq.
  - **What the untimed run already shows (100K, cycles NOT REPRESENTATIVE; `…_q500_cheapest.txt`).** Every uncorrelated number here is **superseded**: the filter was the same rows for every query (review FAIL, see the review-fix entry below).
    - **Correlation check** (`unfiltered_top10_in_filter`): uncorrelated ≈ s (0.51, 0.11, 0.012); near 1.00 / 0.73 / 0.11 at 50 / 10 / 1%; far ≤ 0.001 at every s.
      - Below one category (~6%), near is a random subset of the query's own category, so it carries less correlation.
    - **Uncorrelated, recall 0.99:**
      - HNSW in-filter wins at 50% (0.50M cycles vs pre contiguous 1.93M).
      - Pre-filter contiguous wins from 10% down (0.39M vs HNSW in 0.91M and IVF in nprobe 128 0.61M = 49.18 × 12,373.9).
      - So at 100K the crossover lies between 10% and 50%. The prediction's ~2.7% is 1M arithmetic. From 100K to 1M, flat costs 9.7× more per query (3.60M → 35.06M) and HNSW at recall 0.99 only 3.3× more (0.289M → 0.952M) (`results/V-09/speedup.txt`). Test it at 1M.
    - **Scattered vs contiguous pre-filter at 100K:** 2.4× apart at 50% (4.67M vs 1.93M). At 10% the ratios are near 4.1×, far 2.2×, uncorrelated 1.26× (cycles per row: 161.6 / 39.5, 102.3 / 46.5, 48.6 / 38.7).
      - The narrow uncorrelated gap at ≤ 10% comes from the same-rows filter (every query re-read one cached set), not from the 51 MB base.
      - **NOT VERIFIED:** SIFT stores neighbouring descriptors of an image at nearby ids, so a whole-category "scattered" filter may hold id runs. Near 50% scattered costs 60 cycles/row against 93 for uncorrelated.
    - **HNSW in-filter work grows more slowly than 1/s:** 2.8× for 5× lower s (50 → 10%), 3.9× for 10× (10 → 1%), and the 1% figure is already cut by the cap.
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
- **Reviews (2026-12-09): correctness FAIL, simplicity FAIL.** The architect aborted the timed batch after 4 runs; they are set aside in `results/V-21/aborted-2026-12-09-same-rows/` and never cited. The fixes:
  1. **Uncorrelated filter: same rows for every query.** Small-m cells priced cache hits.
  2. **Post sweeps stopped on total cost.** That cost falls as the start rises.
  3. **Graph sweeps ran on after most queries gave up.**
  4. **Notes, log and evidence.** The NOTES equivalence pointer, several Work log numbers and the unsaved summary generator needed fixing.
  5. **Simplicity items.**
- 2026-12-09 (implementer, review fixes; untimed runs while no timed run was active, timing **NOT REPRESENTATIVE**):
  - **Uncorrelated filter.** Group g takes the ts window j·m ≤ ts < (j+1)·m with j = g mod n/m (two `partition_point`s per category list), so `Filter` now holds one ts range per category. The test checks the window for every group.
    - 16 groups touch at most 16·m distinct rows, which still fit in cache at 100K for small m.
  - **Stop rules.**
    - Post sweeps stop on the **first attempt's** cost: `first_touched_per_query`, new on every label.
    - Every sweep stops once ≥ half its queries give up.
    - NOTES, "Sweeps", explains why.
  - **Simplicity.**
    - `layout` is `lists.concat()` plus a gather; the `cluster_by` key is gone.
    - `Ivf::skew` moved from `fresh.rs` into `ivf.rs`, and the category line uses it.
    - 1024 is inlined, the unreachable `|| e == base.n()` is removed, and m is computed once and passed to `sweep`.
    - `v21-cheapest.py` warns when `table.py` dropped reps.
  - **Evidence.**
    - `scripts/v21-cells.py` generates every `results/V-21/*_summary.txt`.
    - The `*_stamped.txt` duplicates are dropped, and with them the per-cell-seconds claims.
    - NOTES now points to `results/V-21/equivalence_10000.txt`.
  - **Build and tests** (`results/V-21/tests.txt`): no warnings; 45 pass.
  - **Equivalence** (`equivalence_10000.txt`): V-09 25/25 and V-16 13/13 labels identical, after the fixes.
  - **Smoke** (`results/V-21/smoke_100000_q500_windows*.txt`, nq 500): **837 s wall, peak RSS 210 MB**, longer than the 630 s target run. Post-filter IVF sweeps grow 60 → 86 cells, because the first-attempt rule lets them run to larger starts.
  - **Uncorrelated check:** `unfiltered_top10_in_filter` = 0.498 / 0.098 / 0.0098 / 0.0012 at 50 / 10 / 1 / 0.1%, now ≈ s exactly.
  - **Scattered pre-filter per matching row** (`…_windows_summary.txt`, median of 5 reps, one untimed process):
    - 10%: uncorrelated **217**, near 187, far 76 cycles. Contiguous: 42 / 40 / 38.
    - 50%: uncorrelated 110, near 70, far 72.
    - So the uncorrelated filter is no longer the cheapest; the same-rows artefact is gone.
    - HNSW cycles per distance in this run (344–575) are well above V-09's 180–300, so this process was disturbed. Only the gated runs count.
- **Architect, 2026-12-09/10: gated 100K batch done.** 7 of 8 processes kept (run5 failed the marker gate); 526 reps dropped below p_share 0.99. The architect wrote `table_100000_cycles.txt` and `cheapest_100000.txt`.
- 2026-12-10 (implementer; text only: no cargo, no binaries):
  - The exact commands are now header lines of `table_100000_cycles.txt` and `cheapest_100000.txt`.
  - **Answer (100K)** drafted above. Every number comes from those two files, `results/V-09/speedup.txt` or V-20's `results/V-20/table_100000_cycles.txt` (on main); inferences are marked.
    - Where my reading differs from the architect's: the scattered arithmetic uses the measured 100K scattered price (104–191 cycles per row). V-14's random price is ~300 at 100K too (290.6, `results/V-14/table_n100000_cycles.txt`), and V-21's 10% price is 0.75× V-20's at the same scale (NOT VERIFIED why). That puts s\* at 3.0–4.8% rather than ~1.6%; both fit the measured bracket of 1–10%.
  - **1M proposal** (nothing run; every time and RSS below is arithmetic, NOT VERIFIED):
    - **Scope.** Ask only the open 1M question, the uncorrelated crossover at recall 0.99:
      - filter `uncorrelated` only. The far and near outcomes at 100K are not crossovers PLAN predicted;
      - selectivities 10 / 3 / 1 / 0.3 / 0.1%, which bracket PLAN's 2.7% and 0.3% and the 100K-implied ~4–5% and ~0.5–0.6%;
      - pre contiguous, pre scattered, HNSW in and HNSW post. IVF goes: at 100K it won at 0.99 in no uncorrelated cell, and dropping it saves its 178 s 1M build (`results/V-07/build_1000000.txt`) and ~518 MB.
      - nq 250.
    - **Code:** a `crossover` argument (like V-11's `edge` and V-17's `pairs`) selecting that subset. About 10 lines; not written yet.
    - **Fixed cost per process ≈ 10.5 min.**
      - HNSW M 32 build: 593 s (`results/V-09`, 1M build line).
      - Flat control: 35.06M cycles per query (`results/V-09/speedup.txt`) × 250 queries × ~8 passes ≈ 20 s.
      - Coarse k-means and the layout copy: ~20 s (guess).
      - End rest: 10 s.
    - **Cells ≈ 6–7 min** (~8 passes of 250 queries each, at least ~0.7 s):
      - pre contiguous ~4 s (38.4 cycles per row at 1M, V-20);
      - pre scattered ~26 s (~300 cycles per row at 1M, V-20; 17 s at 10%);
      - HNSW in ~3 min and HNSW post ~2.5 min. A capped cell is 125K distances × ~400 cycles ≈ 14 ms per query ≈ 29 s, at most about one per sweep (give-up stop); uncapped cells take 1–3 s.
    - **Total ≈ 17–18 min per process.**
      - A `gated.sh` batch of 8 takes ≈ 2.4 h.
      - Under 2 h would need nq 200 (≈ 2.1 h), or 5 runs through `bench.sh` plus a top-up (≈ 1.5 h).
      - Peak RSS ≈ 1.35 GB: base 512 MB + layout 512 MB + HNSW 282 MB + filters.
    - **Before timing,** an untimed 1M smoke (~18 min) checks time and RSS.
    - Near at 1M is optional, as a second batch: it would add ~6 min per process.
- **Architect, 2026-12-10:** 1M proposal approved: uncorrelated only at 10 / 3 / 1 / 0.3 / 0.1%, pre (both layouts), HNSW in and post, nq 250; a 2.4 h batch is fine.
- 2026-12-10 (implementer; untimed, during a build window, timing **NOT REPRESENTATIVE**):
  - **`crossover` argument** (`filtered sift <n> <nq> crossover`): only the uncorrelated filter at those five selectivities, and `Indexes.ivf` is None, so there is no IVF build or sweep. Cell labels keep their format; the build line prints `nlist=0`.
  - **Tests** (`results/V-21/tests.txt`): no warnings, 45 pass.
  - **Equivalence** (`equivalence_10000.txt`): V-09 25/25 and V-16 13/13 labels identical.
  - **1M smoke** (`results/V-21/smoke_1000000_q250_crossover*.txt`, `smoke_1000000_q250_mem.txt`): **816 s wall, peak RSS 1.37 GB.**
    - `/usr/bin/time` reports 0 page faults and 0 swaps for the process.
    - System swap went 4,821 → 4,911 MB over the run; it was already high from other work, and V-23 was building alongside.
    - The HNSW build took 564 s. The markers sit within 1.2% of the reference.
  - **Untimed readings, to be confirmed by the gated batch:**
    - Contiguous pre loses to HNSW in at 10% (3.89M vs 1.90M at recall 0.995) and wins at 3% (1.19M vs 2.81M).
    - Scattered pre loses at 3% (8.99M) and wins at 1% (2.64M vs HNSW in 6.95M).
  - **Gated command:**
    ```
    scripts/gated.sh results/V-21 n1000000- target/release/filtered sift 1000000 250 crossover
    python3 -I scripts/table.py --min-pshare 0.99 results/V-21/n1000000-[0-9]*_run*.txt > results/V-21/table_1000000_cycles.txt
    python3 -I scripts/v21-cheapest.py 1000000 results/V-21/table_1000000_cycles.txt > results/V-21/cheapest_1000000.txt
    ```
    That is ≈ 14 min per process, ≈ 1.9 h per batch of 8.
- **Review of the 100K Answer, 2026-12-10: FAIL, 6 text fixes, all applied (text only).**
  - The scattered s\* now cites V-20 and V-14 prices.
  - The 1% scattered price is marked cache-resident (†) and the winner rechecked at V-20's price.
  - The bracket labels are fixed (near 1%, far 10%).
  - The far HNSW sweeps are described as stopping at ef 10.
  - Prediction 1 is scoped to the uncorrelated filter, with the near-10% loss stated.
  - The 1M arithmetic now gives 1.6–2.1×, a find term of 1.2–1.7M and an explicit (H − find)/(c·n) derivation.
  - Suggestions applied: the 10% tie is a loose upper bound, the far 10% < 50% caveat, and "293–328".
- **1M batch queued** (architect): queue 12 after queue 11, binary a123b0a, with the gated command above (`n1000000-`, nq 250, `crossover`). The untimed 1M smoke (816 s, 1.37 GB) is recorded in the 2026-12-10 entry.
- **Architect, 2026-12-10: gated 1M crossover batch done.** 8 of 8 processes kept, binary c3ec2eb (source a123b0a).
- 2026-12-10 (implementer; python over text only):
  - Tabulated `table_1000000_cycles.txt` and `cheapest_1000000.txt`, with their commands as header lines. 8 of 1,600 reps were dropped below p_share 0.99, and 7 cells are short of 40 reps.
  - Added the 1M Answer section and ticked the gated-tables and Answer boxes. Status stays review.
- 2026-12-10: 1M Answer review fixes applied (text only); Status: done.
