# V-23: one index per partition vs one global index with filters (M3, Track D4)
Status: in-progress | Milestone: M3 | Depends on: V-21, V-22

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
- [ ] Tests: partitioned search with exhaustive settings equals brute force over the partition's rows
- [ ] Gated tables in `results/V-23/`
- [ ] Answer: when to partition, by query mix (partitions per query) and partition size

## Work log
- 2026-12-09 (implementer; code at ef12961; built, clippy clean, tests pass; untimed smokes only, all cycles **NOT REPRESENTATIVE**):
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
    - **Mutation checks:** making the tail insert a no-op, or dropping the modulo wrap in `keep`, each fails the test. The source was restored.
  - **Smokes** (untimed; the machine was loaded by other builds: load 10–23, markers 899–1,100 ns, p_share as low as 0.14):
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
      - Partitioned work grows more slowly than k× one partition. From k = 8, each partition needs only ef 10, because the merged top-10 draws from many partitions.
      - So the unfiltered query costs 4.3× the global index (6,668 vs 1,367 distances, 4.9×), not the predicted 10–16×.
    - **Tenants, recall 0.99** (cycles per query; the cheapest in bold):

      | tenant rows | flat block | partition HNSW (ef) | global pre | global in |
      |---|---|---|---|---|
      | 10–99 | **3.8K** | 7.5K (10) | 7.1K | every query gives up |
      | 100–999 | **14.9K** | 19.9K (10) | 30.1K | 89% give up (recall 0.11) |
      | 1,000–9,999 | 93.5K | **28.5K** (10) | 254.4K | recall 0.94 at ef 10, then dominated |
      | 10,217 (one tenant) | 448.6K | **69.0K** (20) | 627.2K | 580.7K (ef 10) |

      - So the flat/HNSW line falls near 1,000 rows, below the predicted "a few thousand" (to be checked gated).
      - Global pre-filter costs 1.4–2.7× the flat block (scattered rows), and global in-filter fails below ~1,000 rows under V-21's cap.
    - **All 10,000 tenants (unfiltered), recall 0.99:**
      - global in ef 40: 0.401M;
      - partitioned flat: 4.56M (1.1× a flat scan);
      - partitioned with graphs on the 973 tenants of more than 10 rows: 10.6M (38,494 graph distances + 33,519 rows).
      - Partitioning by tenant costs an unfiltered query 11× or more.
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
