# V-23: one index per partition vs one global index with filters (M3, Track D4)
Status: done | Milestone: M3 | Depends on: V-21, V-22

## Question
If most queries filter on a tenant or category, should the database keep one small index per partition instead of one global index searched with a filter? Where is the crossover in the number and size of partitions?

## Refined
- SIFT 100K, then 1M. Partitions: V-21's 16 `category` values (equal sizes), then V-20's Zipf-sized `tenant` (many small partitions).
- **Global:** V-21's best strategy per selectivity (in-filter HNSW, or pre-filter scan).
- **Partitioned:** one HNSW (M 32) or one flat block per partition, whichever is cheaper at the partition's size.
- **Queries:** a single-partition filter; a filter over k of P partitions (k = 1, 2, 4, …); no filter at all, which searches every partition and merges.
- Report cycles per query at recall 0.9 / 0.95 / 0.99, build cycles, memory, and the insert cost per row.

## Predictions (architect, before any code)
- A single-partition query on a per-partition HNSW costs about an unfiltered HNSW at the partition's size: 3–5× cheaper than global in-filter at 6.25% (V-21 untimed: in-filter at 10% takes 2,465 distances at 100K). Build total is no larger.
- Queries over k partitions cost about k× one partition, so an unfiltered query on 16 partitions costs ~10–16× the global index's: partitioning loses once queries routinely span more than ~3–5 partitions.
- Small tenants: below a few thousand rows, a contiguous flat block beats a per-tenant HNSW at recall 0.99 (V-09 at 10K is only 6.8× Flat). So a Zipf-sized tenant set needs both kinds (NOT VERIFIED: where the line falls).

## Acceptance criteria
- [x] Tests: partitioned search with exhaustive settings equals brute force over the partition's rows
- [x] Gated tables in `results/V-23/` (100K; 1M tenants-only pending a decision)
- [x] Answer: when to partition, by query mix (partitions per query) and partition size (draft, for review)

## Work log
- 2026-12-09 (implementer; code at ef12961, before the rebase onto V-21's eb3e32f, where it is a02f057; built, clippy clean, tests pass; untimed smokes only, all cycles **NOT REPRESENTATIVE**). **The smokes below ran the pre-review binary**, superseded by the 2026-12-10 entry:
  - **One binary**, `src/bin/partitioned.rs` (`partitioned sift <n> <nq>`). Design and rules are in `src/NOTES.md`, "Partitioned indexes". `scripts/v21-cheapest.py` reads its labels unchanged.
  - **Shared code.** `doubling` and `query_index` moved to `bench.rs`; `hnsw_in` (now taking k) and `GRAPH_ROW` moved to `filter.rs`. They had no other change, and `filtered.rs` imports them. This is the second user, so the move is earned. Merging V-21's in-flight fix may need a small conflict resolution in `filtered.rs`.
  - **Partitions** are ranges of V-21's seeded `ts` permutation, so they are uncorrelated with the vectors:
    - 16 equal categories (6,250 rows at 100K);
    - V-20's 10,000 Zipf(1) tenants: 1 to 10,217 rows at 100K, 10 to 102,170 at 1M.
  - **Designs.**
    - **Global:** V-09's HNSW (M 32, efC 200) over the base as loaded, with V-21's in-filter (capped at n/8 distances; give-up = miss) and pre-filter over scattered rows.
    - **Partitioned:** each partition's rows copied, in id order, into one block with its own HNSW. A query runs each of its partitions as a flat scan or as a graph search, and one (distance, id) heap merges them.
    - In `part index=hnsw ef=X`, a partition of ≤ ef rows is scanned instead (a beam of ef would hold it whole).
  - **Query mixes** (nq = 500):
    - categories: 1, 2, 4, 8 and 16 of 16 partitions;
    - tenants: one tenant per query from each size decade of at least k = 10 rows, then all 10,000 (unfiltered).
  - **Sweeps:** ef 10, 20, … with V-21's stop rules (recall 0.99, or the 8m/n dominance limit). Pre-filter and flat are one exact cell each.
  - **Build and insert:** both designs build on ids < 0.99n, then insert the last 1% one at a time, timed. The final graphs equal `Hnsw::build`'s (tested). Memory is adjacency bytes plus the copied rows.
  - **Tests** (`results/V-23/tests.txt`): 48 pass (2 new in `partitioned`, 1 moved into `bench`).
    - At ef = n, partitioned search equals `topk_among` over the query's partitions' rows. This holds for equal, Zipf-100 and Zipf-10,000 partitions, for k ∈ {1, 2, 5, P} from three starts, and with all-graph, mixed and all-flat partitions. So do global pre- and in-filter.
    - The tests also check that every row is in exactly one partition and that the copied rows equal the base. Every graph built and then inserted equals `Hnsw::build` in ids, hops and distances.
    - Zipf sizes are within 1 row of n / ((r + 1)·H_P) at 100K, and each tenant mix targets one size decade.
    - **Mutation checks:** making the tail insert a no-op, or dropping the modulo wrap in `keep`, each failed the test. That run was not saved; the checks were re-run and saved at 55f5cc3 (`results/V-23/mutations.txt`, 2026-12-10 entry).
  - **Smokes** (untimed; the machine was loaded by other builds). The 1-minute load was 10.40 at the 100K start (`smoke_100000_load.txt`) and ~23 at the 10K start (**NOT VERIFIED**: not saved). Markers 899–1,100 ns and p_share as low as 0.14 are in the smoke files.
    - 10K (`smoke_10000*.txt`): 65 s wall, peak RSS 44 MB.
    - 100K (`smoke_100000*.txt`, with `_table` and `_cheapest`): **372 s wall, peak RSS 181 MB**, 52 cells.
    - The global build took 84 s wall here, against V-09's 25–30 s on a quiet machine.
  - **What the 100K smoke already shows.** Distance counts are load-independent; cycles are NOT REPRESENTATIVE.
    - **One category (6.25%), recall 0.99:**
      - The partition's HNSW needs ef 20 and 576 distances.
      - Global in-filter needs ef 10 and 3,382 distances (5.9× more).
      - Cycles: part HNSW 0.136M; flat block 0.241M; global in 0.808M; global pre (scattered) 1.262M.
      - The prediction of 3–5× cheaper than global in-filter looks about right or low.
    - **k of 16 partitions, recall 0.99** (cycles: partitioned HNSW / global in-filter):

      | k | partitioned HNSW | global in-filter |
      |---|---|---|
      | 1 | 0.136M | 0.808M |
      | 2 | 0.340M | 0.870M |
      | 4 | 0.608M | 0.547M |
      | 8 | 0.585M | 0.490M |
      | 16 | 1.361M | 0.319M |

      - The crossover is between 2 and 4 partitions per query, inside the predicted ~3–5.
        - **Contention caveat:** at k = 4 the two are 11% apart (0.608M vs 0.547M), in a run with p_share down to 0.25. Which side k = 4 falls on is within that noise.
      - Partitioned work grows more slowly than k× one partition. From k = 8, each partition needs only ef 10. Why is **NOT VERIFIED**; one guess is that each partition only has to find its share of the merged top-10.
      - So the unfiltered query costs 4.3× the global index (6,668 vs 1,367 distances, 4.9×), not the predicted 10–16×.
    - **Tenants, recall 0.99** (cycles per query; the cheapest in bold). **Cache-resident:** at 100K each decade's pass reads ≤ ~12 MB, under the 16 MiB L2 (review). These are provisional observations, **not tenant conclusions**; those wait for the 1M tenants-only run.

      | tenant rows | flat block | partition HNSW (ef) | global pre | global in |
      |---|---|---|---|---|
      | 10–99 | **3.8K** | 7.5K (10) | 7.1K | every query gives up |
      | 100–999 | **14.9K** | 19.9K (10) | 30.1K | 89% give up (recall 0.11) |
      | 1,000–9,999 | 93.5K | **28.5K** (10) | 254.4K | recall 0.94 at ef 10, then dominated |
      | 10,217 (one tenant) | 448.6K | **69.0K** (20) | 627.2K | 580.7K (ef 10) |

      - Provisional (cache-resident): the flat/HNSW line falls near 1,000 rows here, below the predicted "a few thousand".
      - Provisional (cache-resident): global pre-filter costs 1.4–2.7× the flat block (scattered rows), and global in-filter fails below ~1,000 rows under V-21's cap.
    - **All 10,000 tenants (unfiltered), recall 0.99:**
      - global in ef 40: 0.401M;
      - partitioned flat: 4.56M (1.1× a flat scan);
      - partitioned with graphs on the 973 tenants of more than 10 rows: 10.6M (38,494 graph distances + 33,519 rows).
      - Provisional: partitioning by tenant costs an unfiltered query 11× or more here. This pass reads the whole base (51 MB), so it is not cache-resident like the decades, but it ran on a loaded machine.
    - **Build and insert** (contended, p_share 0.71–0.81):
      - Build cycles to 99K rows: global 138G, categories 49G, tenants 25G.
      - Insert cycles per row: 1.30M / 0.93M / 0.39M.
      - Adjacency: 27.8 / 27.5 / 27.1 MB. The row copy equals the base (51.2 MB).
      - Smaller graphs build and insert cheaper, as predicted.
  - **Gated command** (not started):
    ```
    scripts/gated.sh results/V-23 n100000- target/release/partitioned sift 100000 500
    python3 -I scripts/table.py --min-pshare 0.99 results/V-23/n100000-[0-9]*_run*.txt > results/V-23/table_100000_cycles.txt
    python3 -I scripts/v21-cheapest.py 100000 results/V-23/table_100000_cycles.txt > results/V-23/cheapest_100000.txt
    grep -H "^build\|^insert" results/V-23/n100000-[0-9]*_run*.txt > results/V-23/build_insert_100000.txt
    ```
    About 4–5 min per process on a quiet machine, so ~35–40 min per batch of 8 (arithmetic from the loaded smoke and V-09's builds, NOT VERIFIED).
  - **1M (arithmetic, NOT VERIFIED):**
    - About 35–45 min per process: builds ~17 min (V-09's global 571–597 s, plus 16 + 10,000 partition graphs), and full-scan cells ~10× 100K's.
    - Peak RSS ~1.7 GB (base, global graph, one scheme's copy and graphs).
    - A batch of 8 is ~5–6 h.
- **Architect decisions (2026-12-09, after the smokes):** the binary at ef12961 is the one timed, with no code changes from here.
  1. **Uncorrelated equal categories accepted,** as the tenant case. NOTES and the Answer say partitions follow ts, not the vectors. The correlated case (a partition is a compact cluster, e.g. a product category) is **not measured**, and its effect on per-partition graphs is **NOT VERIFIED**.
  2. **One tenant query per size decade, no k-of-P tenant mix: accepted.** The categories cover k-of-P.
  3. **A graph for every tenant: accepted.** The tenant insert cost is labelled an **upper bound**, since tenants of ≤ ef rows are scanned flat at search time anyway.
  4. **No 1M now.** It is decided after the gated 100K results; a 5–6 h batch must be earned.
  5. **V-21's in-flight fix is not merged here.** The move of `doubling`, `query_index`, `hnsw_in` and `GRAPH_ROW` into the library is reconciled when both tickets merge to main, with an equivalence check then.
  - Queue order: V-23 runs after V-21, V-10 and V-22. Two reviewers are reading the code; anything required before timing comes through the architect.
- 2026-12-09 (implementer, text only): decisions 1 and 3 recorded in `src/NOTES.md`, "Partitioned indexes". No code changed.
- **Reviews (2026-12-09): correctness FAIL, simplicity FAIL.** The architect combined them into one list; what was done is in the next entry.
- 2026-12-10 (implementer, review fixes; build window, untimed smoke, cycles **NOT REPRESENTATIVE**):
  - **Rebased onto V-21's eb3e32f.**
    - The library moves have their own commit (26e6e26), applied onto V-21's final `filtered.rs`; V-21's new `done` stays there.
    - The pre-review V-23 state follows unchanged (a02f057), minus the `v21-cheapest.py` comment edit.
    - The review fixes are 55f5cc3.
  - **Changes to what is timed:**
    1. **Category windows:** first = (i·k) mod 16, so consecutive queries take disjoint windows and every 16/k queries cover the base (every category tag prints `distinct_rows_per_pass=100000`). The k = P special case is gone.
    2. **Tenant decades:** a decade needs ≥ 2 tenants, so the one-tenant 10,217-row decade is dropped. Every tag prints `distinct_rows_per_pass`; at 100K the decades read 12,163 / 23,276 / 19,708 rows (6.2 / 11.9 / 10.1 MB), all under the 16 MiB L2.
       - 100K tenant comparisons are therefore cache-resident and **not tenant conclusions**; the 1M command is below.
       - **Added by me:** tenants come from a decade in a seeded order (`sample_ids`), cycled. Before, `i mod len` took a large decade's first 500 tenants, i.e. its largest.
    3. **Flat/graph switch:** multi-partition mixes sweep `part index=hnsw graph_min=G ef=X` for G ∈ {ef+1, 100, 1000}. G = 100 and 1000 run only where some partition is smaller than G (tenants-all; categories have 6,250 rows).
    4. **Global IVF in-filter** (V-07's IVF-Flat as V-21 builds it, `search_with(keep)`), with its own build line.
    - **Give-up stop:** a sweep also ends once half its queries give up (V-21's rule).
  - **No timing change:**
    - The dead `first` guard became a `filter` on decades of ≥ 2 tenants, then `map`.
    - `Mix` uses a `BTreeMap`.
    - Build lines print `p_share`.
    - An optional fourth argument (`categories` or `tenants`) runs one partitioning, for the 1M tenants-only run.
    - NOTES now covers the stale V-21 references, IVF, the post-filter caveat (below), means over queries, cache residency, `graph_min` and the give-up stop.
    - In the 2026-12-09 entry: load, mutation and mechanism claims are cited or marked NOT VERIFIED. The tenant observations are relabelled provisional and cache-resident, and a contention caveat sits next to the k = 4 crossover.
  - **Build and tests** (`results/V-23/tests.txt`): no warnings, clippy clean, 48 pass.
  - **Mutation checks** (`results/V-23/mutations.txt`, at 55f5cc3): a no-op tail insert, a `keep` without the modulo wrap, and a merge keyed by block position instead of id each fail; the restored source passes.
  - **Smoke** (`results/V-23/smoke_100000_r2*.txt`: raw, `_time`, `_load`, `_table`, `_cheapest`; `partitioned sift 100000 500`):
    - **257 s wall, peak RSS 288 MB**, 111 cells.
    - The machine was quiet: load 3.6–4.2, markers 824–876 / 830–837 ns (the table keeps the run), 6 of 560 reps below p_share 0.99.
    - Untimed, so still **NOT REPRESENTATIVE**.
    - Builds: global HNSW 25.2 s, IVF 13.3 s, 16 category graphs 12.7 s, 10,000 tenant graphs 5.1 s.
  - **What it shows (100K, recall 0.99, cycles per query; provisional):**
    - **k of 16 categories** (partitioned HNSW / best global):

      | k | partitioned HNSW | best global |
      |---|---|---|
      | 1 | 0.134M | 0.830M (HNSW in) |
      | 2 | 0.269M | 0.506M |
      | 4 | 0.532M | 0.498M |
      | 8 | 0.689M | 0.305M |
      | 16 | 1.398M | 0.310M |

      - The crossover is still between 2 and 4 partitions (k = 4 within 7%).
      - Global IVF in-filter is never the cheapest global strategy at 0.99 here (0.644M–1.210M).
    - **Single category:** 3,382 graph distances for global in-filter against the partition's 576 (unchanged, deterministic).
    - **Tenants** (cache-resident):
      - Flat blocks are cheapest at 10–99 and 100–999 rows (0.003M, 0.014M). The partition HNSW is cheapest at 1,000–9,999 rows (0.026M vs flat 0.085M).
      - Global HNSW in-filter gives up on 100% / 92% / 7% of queries in the three decades.
    - **All 10,000 tenants:**
      - Global HNSW in ef 40: 0.315M.
      - Partitioned: best with graphs only on tenants ≥ 1,000 rows, 5.03M (3,365 graph distances + 70,175 rows). Then all flat 5.47M, ≥ 100 rows 6.42M, and ef+1 10.28M.
      - So partitioning by tenant costs an unfiltered query ~16× here, at the best switch.
  - **Post-filter caveat** (NOTES): V-21's post-fix smoke has HNSW post-filter beating HNSW in-filter at uncorrelated 10% for recall 0.95–0.99. V-23 leaves post-filter out (the ticket names in- and pre-filter), so the global graph baseline may be pessimistic there; **NOT VERIFIED** until V-21's gated tables.
  - **Gated 100K** (command unchanged):
    ```
    scripts/gated.sh results/V-23 n100000- target/release/partitioned sift 100000 500
    python3 -I scripts/table.py --min-pshare 0.99 results/V-23/n100000-[0-9]*_run*.txt > results/V-23/table_100000_cycles.txt
    python3 -I scripts/v21-cheapest.py 100000 results/V-23/table_100000_cycles.txt > results/V-23/cheapest_100000.txt
    grep -H "^build\|^insert" results/V-23/n100000-[0-9]*_run*.txt > results/V-23/build_insert_100000.txt
    ```
    About 4.5 min per process (this smoke), so ~35–40 min per batch of 8.
  - **1M tenants-only** (for the tenant conclusions; to be decided after 100K):
    ```
    scripts/gated.sh results/V-23 n1000000-tenants- target/release/partitioned sift 1000000 500 tenants
    ```
    - Estimate (arithmetic, **NOT VERIFIED**): ~25–35 min per process, so ~3.5–4.5 h per batch of 8. Peak RSS ~2.5–3 GB.
      - Builds ~15 min: global HNSW 571–597 s (V-09), IVF 178 s (V-07), tenant graphs ~0.2× the global build as at 100K.
      - Cells ~10–15 min.
    - **Cache residency at 1M with nq 500** (arithmetic): the decades read ~6.6 / 65 / 119 / 101 MB per pass (10–99, 100–999, 1K–9,999, 10K–99,999). The 100K+ decade has one tenant and is dropped.
      - So the 10–99 decade stays cache-resident at nq 500. Each pass hits 500 of its 8,974 tenants, and covering them needs nq ≈ 9,000.
- 2026-12-10 (implementer; architect ran the gated 100K, binary 55f5cc3; tabulation is text only while V-21's 1M queue runs):
  - **Gated run** (`scripts/gated.sh results/V-23 n100000- target/release/partitioned sift 100000 500`, AC, `lowpowermode 0`, load 3.1–4.1 per `power_n100000-1.txt`): 8/8 kept, markers 828.9–831.4 ns. 21 of 4,480 reps dropped below p_share 0.99; 11 of 111 cells keep 37–39 of 40 reps.
  - **Tables**, each file starting with its command line:
    - `table_100000_cycles.txt` (`table.py --min-pshare 0.99`);
    - `cheapest_100000.txt` (`v21-cheapest.py`);
    - `cells_100000.txt` (new `scripts/v23-cells.py`: every cell's recall, work and cycles per query with its min–max over reps);
    - `build_100000.txt` (new `scripts/v23-build.py`: medians of the build and insert lines, which `table.py` skips);
    - `build_insert_100000.txt` (the raw lines).

## Review
- **Code reviews (correctness, simplicity), 2026-12-09: FAIL ×2.** Fixed in 26e6e26 / 55f5cc3: rebase onto V-21's eb3e32f with the library moves in their own commit; (i·k) mod P windows; one-tenant decades dropped and `distinct_rows_per_pass` added; `graph_min` sweep; global IVF in-filter; give-up stop; text items.
- **Re-review: PASS**, then the gated 100K run (binary 55f5cc3, 8/8 kept).
- **Answer review, 2026-12-10: FAIL (text only; arithmetic verified).** 6 fixes applied: §2 grid-limited crossover at 0.99 with an interpolation marked NOT VERIFIED; §3 bound wording and the k× prediction; §5 and the one-line summary give the measured size bracket (253–2,184 rows) and mark "a few thousand" wrong; §6 byte-count caveat; the recommendation marks the 1M reversal claim NOT VERIFIED and defers the run to the M3 checkpoint.

## Answer (2026-12-10, after review)
Evidence: `results/V-23/{table_100000_cycles,cheapest_100000,cells_100000,build_100000}.txt`.
- Gated 100K: 8/8 runs kept, 4,459 of 4,480 reps kept (p_share ≥ 0.99). Cycles per query are medians; ranges are min–max over the kept reps.
- Partitions follow `ts`, not the vectors. The correlated case (a partition is a compact cluster) is **not measured**.
- Post-filter is not among the global strategies (see NOTES, "Partitioned indexes"), so the global baseline may be pessimistic near 10% selectivity (**NOT VERIFIED**).
- 1M is not run.

**1. One partition of 16 (6.25%): the partition's own index wins at every recall target.** Cycles per query:

| recall | partition HNSW | flat block | best global | ratio (global / partition) |
|---|---|---|---|---|
| ≥ 0.90 | 0.085M (ef 10) | 0.235M | IVF in, nprobe 64: 0.351M | 4.1× |
| ≥ 0.95 | 0.085M (ef 10) | 0.235M | IVF in, nprobe 128: 0.639M | 7.5× |
| ≥ 0.99 | 0.133M (ef 20) | 0.235M | HNSW in, ef 10: 0.820M | 6.2× |

- In work: 576 graph distances in the partition against 3,382 for global HNSW in-filter at recall 0.99 (5.9×).
- Even the exact flat block (one contiguous partition) beats every global strategy: 1.5× the best at 0.90, 3.5× at 0.99.
- Global pre-filter over scattered rows costs 1.647M (264 cycles/row against the block's 37.5).
- **Prediction** "3–5× cheaper than global in-filter": met or exceeded, at 4.1–7.5× against the best global strategy including IVF in-filter.
- **Not tested:** "about an unfiltered HNSW at the partition's size" (no same-size unfiltered control in this run).

**2. k of 16 partitions per query: the crossover is between 2 and 4 at 0.90–0.95; between 2 and 8 at 0.99 (grid-limited).** Cycles per query, best partitioned (HNSW, merged) / best global:

| k | ≥ 0.90 | ≥ 0.95 | ≥ 0.99 |
|---|---|---|---|
| 1 | 0.085M / 0.351M | 0.085M / 0.639M | 0.133M / 0.820M |
| 2 | 0.174M / 0.365M | 0.174M / 0.365M | 0.267M / 0.498M |
| 4 | 0.346M / **0.225M** | 0.346M / **0.295M** | 0.526M / **0.492M** |
| 8 | 0.683M / **0.180M** | 0.683M / **0.302M** | 0.683M / **0.302M** |
| 16 | 1.355M / **0.183M** | 1.355M / **0.183M** | 1.355M / **0.305M** |

- **k = 4 at recall 0.99 is close:** 0.526M (0.516–0.535) against 0.492M (0.481–0.507), 7% apart. Every rep was gated at p_share ≥ 0.99 and the ranges do not overlap, so at these grid points global wins narrowly. Both picks are ef 20 on a doubling grid, and partitioned ef 10 reaches 0.9884. Interpolating in recall gives ~0.375M partitioned against ~0.437M global (**NOT VERIFIED**: no ef between 10 and 20 was run). At 0.90–0.95 global wins by 1.2–1.5×.
- At the 0.99 target the partitioned cells reach higher recall than the global ones (0.9984 against 0.9948 at k = 4).
- The best global strategy at k = 4 is HNSW in-filter at 0.95–0.99 and IVF in-filter at 0.90.
- **Prediction** "partitioning loses once queries span more than ~3–5 partitions": confirmed at 0.90–0.95 (it loses from 4); at 0.99, unresolved at k = 4.

**3. Unfiltered over all 16 partitions:**
- Partitioned 1.355M (6,668 graph distances + 160 merged rows, ef 10 per partition) against global HNSW ef 40 at 0.305M (1,367 distances): **4.4×** at recall 0.99, and 7.4× at 0.90–0.95.
- At k ≥ 8 the cheapest partitioned cell is ef 10, the sweep's first setting: recall 0.995 at k = 8 and 0.996 at k = 16. So the partitioned costs at 0.90–0.95 are upper bounds. The global costs are grid points too (at k = 16, ef 10 gives 0.8976), so 7.4× is neither an upper nor a lower bound.
- Why ef 10 per partition gives 0.996 merged is **NOT VERIFIED**.
- **Prediction** "~10–16× the global index's": **not met**. Measured 4.4× at 0.99, and partitioned work grew 1.355 / 0.133 = 10× from k = 1 to 16, not 16×.
- **Prediction** "k partitions cost about k× one": **held** at fixed ef 10 (2.05×, 4.07×, 8.04×, 15.96×). The 10× at 0.99 compares ef 20 at k = 1 with ef 10 at k = 16.

**4. The flat/graph switch (`graph_min`), all 10,000 tenants, unfiltered (provisional: a whole-base pass, at 100K only).**
- Recall ≥ 0.99, cycles per query:
  - graph only on tenants ≥ 1,000 rows: 4.935M;
  - all flat: 5.407M;
  - ≥ 100 rows: 6.363M;
  - `ef+1` (graphs on every tenant over 10 rows): 10.169M.
- Every partitioned variant is worse than global pre-filter scanning the whole base (3.827M) and far worse than global HNSW (0.305M): **16×** at the best switch.
- Flat over 10,000 blocks costs 54.1 cycles per row against 38.3 for one scan of the base. The 1.58M difference would be ~158 cycles per partition of loop and heap overhead (**NOT VERIFIED**: not measured separately).
- Categories (6,250 rows each) never reach a `graph_min` of 100 or 1,000, so the switch is a tenant question.

**5. Tenants by size decade: cache-resident observations, not conclusions.** Each decade's pass reads 12,163 / 23,276 / 19,708 rows (6.2 / 11.9 / 10.1 MB), under the 16 MiB L2. Recall ≥ 0.99, cycles per query:

| tenant rows | flat block | tenant HNSW | global pre (scattered) | global HNSW in | global IVF in |
|---|---|---|---|---|---|
| 10–99 | **2.6K** | 5.3K | 2.9K | gives up on 100% | recall 0.003 at nprobe 1, then dominated |
| 100–999 | **14.1K** | 14.7K | 21.1K | gives up on 92% | ≤ 0.23 until dominated |
| 1,000–9,999 | 84.7K | **26.3K** | 129.7K | 0.934 at ef 10, 7% give up | 1,170K (nprobe 256) |

- So here flat wins at mean sizes of 24 and 253 rows (the latter by 4%), and tenant HNSW wins 3.2× at a mean of 2,184 rows. The line lies between 253 and 2,184 rows.
- **Prediction** "flat below a few thousand": **wrong** (provisional, cache-resident).
- The tenant HNSW's 79 cycles per touched vector at 1,000–9,999 rows (against 198–227 for the category graphs) fits cache residency (**NOT VERIFIED**: no cache counters). So the line can move at 1M.
- A global index is no answer for small tenants: HNSW in-filter gives up under V-21's cap, IVF in-filter is dominated, and pre-filter over scattered rows costs 1.1–1.5× the flat block.

**6. Build, memory and insert** (medians of 8; `build_100000.txt`). Cycles to build on 99,000 rows, plus 1,000 timed inserts:

| design | build | insert per row | total | adjacency |
|---|---|---|---|---|
| global HNSW | 83.6G (24.6 s) | 1.29M | 84.9G | 27.8 MB |
| 16 categories | 43.0G (12.6 s) | 0.79M | 43.8G (0.52×) | 27.5 MB |
| 10,000 tenants | 17.2G (5.1 s) | 0.25M | 17.4G (0.21×) | 27.1 MB |

- The tenant insert price is an **upper bound**: every tenant has a graph, where small ones could take appends.
- The partitioned rows (51.2 MB) replace the base, so memory is equal to within the adjacency (byte counts from `bytes()` and the row copies, not measured RSS; the per-partition `ids` arrays, 0.4 MB, are not counted). The global IVF adds 52.3 MB (built in 44.6G cycles).
- Peak RSS for the whole process: 288 MB (untimed smoke, `smoke_100000_r2_time.txt`).
- **Prediction** "build total is no larger": confirmed, at about half (categories) and a fifth (tenants). Smaller graphs build and insert cheaper.

**In one line (100K):** partition when queries touch one or two of 16 equal partitions, which is 1.9–7.5× cheaper than the best global filtered index. Keep one global index once queries span four or more, and for unfiltered queries (4.4× at 16 partitions; 16× over 10,000 tenants, provisional). Within a partitioned design, small tenants want flat blocks: flat wins at mean sizes of 24 and 253 rows (the latter by 4%), and tenant HNSW wins 3.2× at a mean of 2,184 rows. The line lies between 253 and 2,184 rows; it is cache-resident and waits for 1M.

**Recommendation on 1M.** The 1M tenants-only run is **deferred to the user's M3 checkpoint** (architect, 2026-12-10).
- **Is it earned? Yes, for the tenant line only.** Categories gave a clear answer at 100K, and the all-tenant result is a 16× loss that 1M will not reverse (**NOT VERIFIED**: 1M not run). But the flat/graph size line and the small-tenant global failure were measured on cache-resident rows. At 1M with nq 500, the 100–999, 1K–9,999 and 10K–99,999 decades read ~65 / 119 / 101 MB per pass (arithmetic), so they would be honest.
- **Plan:** first an untimed tenants-only smoke (`partitioned sift 1000000 500 tenants`, ~25–35 min) to check RSS (estimated 2.5–3 GB) and wall time. Then 5 processes via `scripts/bench.sh results/V-23 n1000000-tenants-1 5 target/release/partitioned sift 1000000 500 tenants` (~2–3 h), as V-09 did at 1M, rather than gated batches of 8 (~3.5–4.5 h). All times are **NOT VERIFIED** estimates.
- **The 10–99-row decade stays cache-resident at nq 500** (500 of 8,974 tenants, ~6.6 MB per pass). Covering it needs nq ≈ 9,000 (~18× the cells).
  - I recommend accepting it as cache-resident and labelling it so. At 10–99 rows a flat block reads ≤ 50 KB and computes every distance once, while a tenant graph computes nearly as many plus its walk. Flat should win cold too (**NOT VERIFIED**).
  - A cold-cache control (evicting between queries) would answer it directly, but it is new code; not proposed unless asked.
