# V-22: an attribute index: when does it pay for itself? (M3, Track D3)
Status: review | Milestone: M3 | Depends on: V-20, V-21

## Question
Pre-filtering first has to find the matching rows. V-20 prices a full column scan at ~1 cycle per row, which at 1M rows is about as much as an entire unfiltered HNSW query (~0.95M cycles, V-09). When does an index on the attribute pay for its build, memory and update cost?

## Refined
- **Candidates**, simplest first; roaring bitmaps only if plain structures lose on memory in a measured cell:
  1. Column scan: V-20's predicate, the baseline.
  2. Posting lists: a sorted `Vec<u32>` of ids per `category` value; a `ts` range answered by binary search over the rows sorted by `ts`.
  3. One plain bitmap per `category` value (n/8 bytes each).
- **Cells:**
  - cycles to produce the selection vector, per query, at V-21's selectivities;
  - build cycles and memory;
  - insert cost, as an append to a posting list or a bit set;
  - end-to-end pre-filter (find + `scan_selvec`) against V-21's best graph strategy at the same selectivity.

## Predictions (architect, before any code; arithmetic from V-20's untimed smoke)
- Finding the matches costs: column scan ~n cycles; posting list ~1–2 cycles per match; bitmap ~n/64 word tests plus ~1 per match.
- With a column scan, match finding dominates pre-filter below s ≈ 1/36 ≈ 2.8%, where s·n·36 < n (contiguous rows at ~36 cycles). A posting list removes that term and moves pre-filter's crossover with the graph strategies to a higher selectivity (NOT VERIFIED: needs V-21's 1M crossover first).
- Memory at 1M: posting lists 4 MB per attribute; 16 bitmaps 2 MB. Both are under 1% of the 512 MB base, so memory will not decide; update cost (append vs set bit) will be noise next to HNSW's ~0.4 ms insert (V-15).

## Acceptance criteria
- [x] Tests: each index returns exactly the predicate's matches
- [x] Gated tables in `results/V-22/` (100K, then 1M)
- [ ] Answer: the selectivity below which an attribute index is required, and its build/memory/update price

## Answer (draft for review)
**Evidence.**
- **Runs.** `scripts/gated.sh results/V-22 n100000- /usr/bin/time -l target/release/attrindex sift 100000`, then the same at 1M (2026-12-10).
  - The binary was built from the 141e468 source; the commits up to c81f805 change only text.
  - 8 of 8 processes were kept at each scale, with markers at 810.4–833.5 ns (reference 830). All ran on AC power with Low Power Mode off (`power_n*-1.txt`).
- **Tables.**
  - `table_100000_cycles.txt` and `table_1000000_cycles.txt` (`table.py --min-pshare 0.99`; the command heads each file).
  - `perquery_100000.txt` and `perquery_1000000.txt` (`v22-perquery.py`: median `cycles_per_row` × `matches_per_query`).
  - Reps dropped below p_share 0.99: 14 of 1,920 at 100K and 11 of 1,920 at 1M. 9 and 7 cells keep 37–39 of their 40 reps.
- **Cost.** At 100K: 66.9–68.0 s wall and peak RSS 61–64 MB. At 1M: 163.2–164.3 s and 547–602 MB, against the estimates of 3–4 min and ~0.6 GB.
- **Regime.** One query, single thread.
  - Pre-filter scans the base as loaded (scattered rows), using V-20's passes, so every scanned row is cold (decision 2). The contiguous layout is not measured here.
  - Figures are at 1M unless marked. M and K are cycles per query.

**Headline.** At 1M, finding the matches by the cheaper column scan costs 1.22–1.56M cycles per query at every selectivity. That is more than a whole unfiltered HNSW query at recall 0.99 (0.952M, V-09).
- A sorted index on `ts` replaces it with 20–35 cycles per match.
- End to end, the index beats the best column scan below a crossover between 10% and 1% (~5% by arithmetic): 1.32× at 1%, 4.4× at 0.1% and 33× at 0.01%.
- Its price is 8 B per row, 77 cycles per row to build, and up to 245K cycles per insert at a random key (17–18% of an HNSW insert).

**Pre-filter end to end at 1M, cycles per query.** "Best column" is the cheaper of branchy and branchless. "Find share" is the column find's share of the column pre-filter.

| s | best column | sorted (index + sort by id) | `sorted_run` (index, no sort) | find share |
|---|---|---|---|---|
| 50% | **63.06M** (branchless) | 78.87M | 159.35M | 2.5% |
| 10% | **30.76M** (branchless) | 32.44M | 31.91M | 5.0% |
| 1% | 4.56M (branchy) | 3.44M | **3.20M** | 30% |
| 0.1% | 1.54M (branchy) | 0.349M | **0.327M** | 79% |
| 0.01% | 1.30M (branchy) | 38.9K | **37.0K** | 99% |

- **100K has the same shape.** The column scan wins at 50% (5.47M against 6.78M) and at 10% (2.70M against 2.75–2.80M). The index wins at 1% (0.279–0.300M against 0.417M), at 0.1% (30.0–31.9K against 152.8K) and at 0.01% (3.8–4.1K against 133.4K).
- **Pre-filter = find + V-20's scan.** Subtracting the sorted find from the sorted pre-filter leaves 123.2 / 293.1 / 317.3 / 326.3 cycles per matching row at 50 / 10 / 1 / 0.1%.
  - V-20's cold scattered prices are 122.6 / 293.5 / 319.3 / 328.0 (`results/V-20/table_1000000_cycles.txt` on main), within 1%.
  - So the two terms add, and V-20's per-row prices can stand in for the scan.

**Below which selectivity is an index required? (1M)**
1. **Against the column scan:** the index wins below a crossover between 10% and 1% (measured).
   - At 10% the sorted find costs 31.3 cycles per match. It undercuts the column's ~1.55M (branchless) below m ≈ 50K matches, s ≈ 5% (arithmetic, **NOT VERIFIED**).
   - The column find is 30% of the pre-filter at 1% and 79% at 0.1%, so it passes half between the two.
2. **Against the graph strategies** (V-21's 1M batch has run, but its tables are pending, so these are arithmetic, **NOT VERIFIED**):
   - **Graph cost.** V-21's 100K Answer (in review, v21-wip c3ec2eb) estimates filtered HNSW at recall 0.99 on 1M at H ≈ 1.63–1.89M.
   - **Scattered.** With the index, pre-filter costs ~344–349 cycles per match (measured at 1% and 0.1%), so it beats H below s\* ≈ 0.47–0.55%. With a column scan, V-21 derives s\* ≈ 0.1–0.2%.
     - Measured at 0.1%: 0.349M with the index against 1.54M without. Only the indexed pre-filter beats even an unfiltered HNSW query (0.952M).
   - **Contiguous** (not measured here; V-20 prices 38.4–39.1 cycles per row). With an index the find is two binary searches, so s\* ≈ H / (38.4–39.1 × n) ≈ 4.2–4.9% (V-21's figure). With the column scan V-21 derives 0–1.7%.
   - **So:**
     - The index is what lets pre-filter beat the graph in two bands: ~0.2–0.5% for scattered rows and ~1.7–4.9% for contiguous ones.
     - Below those bands pre-filter wins either way, and the index still cuts its cost by up to 33× (0.01%).
     - V-21's 1M measurement of H decides the band edges.

**Does the sort by id earn its cost (decision 1)? Only at 50%.**
- **At 50%:** a scan in ascending id order costs 123.2 cycles per row, against 318.7 in ts (random) order. The sort (34.5 cycles per match) therefore halves pre-filter: 78.87M against 159.35M (2.02×; 100K 2.03×).
- **From 10% down:** in random order the run costs 319.1–326.9 per row at 10–0.1%, about V-14's shuffled random price (323.0). Ascending order buys little: 293.1 at 10%, 317.3–326.3 below.
  - Skipping the sort is cheaper by 1.6% at 10%, 7.2% at 1%, 6.3% at 0.1% and 4.9% at 0.01% (100K: 1.8 / 7.1 / 6.0 / 7.3%).
- So an index serving selective filters should hand out its run unsorted. The sort pays only where matches are ~2 ids apart, which is where the column scan wins anyway.
- **Alternative, not built (NOT VERIFIED):** at ≥ 10%, write the run's bits into a scratch bitmap and read them back with `select_bits`. That replaces the m log m sort with ~m bit sets plus n/64 word reads and ~6.45 cycles per match (`select_bits` measured on the category bitmaps).
  - With the bit-set prices of the insert cells (3–8 cycles), that is ~5–7M instead of the sort's 17.3M at 50%.
  - It would leave ~67–69M, still above the column scan's 63.06M.

**Category = v (6.25%): posting lists and bitmaps** (one selectivity by construction, decision 4).
- **1M, per query:** posting 19.02M, bitmap 19.51M, column branchless 20.93M and branchy 22.00M. The index saves 9% here.
- **The finds:** the posting list costs nothing (it is the selection vector), the bitmap's `select_bits` costs 403K (6.45 cycles per match), and the column costs 1.46M.
- **100K:** posting is cheapest too (1.652M against 1.823–1.944M), so the smoke's posting anomaly did not reproduce.

**Build, memory and insert at 1M**

| index | memory | build, cycles per row | insert, cycles |
|---|---|---|---|
| posting lists (category) | 4.19 MB (4.19 B per row) | 2.65 | 2.95 per append |
| 16 bitmaps (category) | 2.00 MB | 9.93 | 8.34 per bit set |
| sorted (ts: ids + keys) | 8.00 MB | 77.35 | 244.6K per insert at a random key (**worst case**) |

- **Memory:** each index is at most 1.6% of the 512 MB base.
- **Build:** the sorted index's stable sort is 77.4M cycles at 1M (~22 ms at 3.5 GHz, arithmetic).
- **Insert:** an append or a bit set is noise next to an HNSW insert at 1M (1.33–1.44M cycles, V-15).
  - A sorted insert at a random key shifts about half of 8 MB: 244.6K cycles, 17–18% of an HNSW insert. It grows with n (100K: 25.1K).
  - Per 1,000 inserts that figure includes one clone of the index, a growth realloc and a free (`src/NOTES.md`).
  - Timestamps that arrive in order would make each insert an append: **NOT VERIFIED** (not measured).
- **Bitmaps cost 3–4× more per row at 1M than at 100K** (build 9.93 against 2.49; bit set 8.34 against 2.98). `select_bits` does not (6.45 against 6.08 per match). Cause **NOT VERIFIED**.

**Predictions**
- **Finding by column scan costs ~n cycles: held for branchless.** It costs 1.46–1.56 cycles per table row at every selectivity. Branchy costs 1.22–1.36 at ≤ 1%, but 3.28 at 10% and 11.16 at 50%.
- **A posting list costs ~1–2 cycles per match: held for the category list (0), missed for a range.** The sorted index costs 20.2–34.5 cycles per match with the sort (100K: 18.2–40.9).
- **A bitmap costs ~n/64 word tests + ~1 per match: missed by ~5×.** It costs 403K per query, against the predicted 15.6K + 62.5K = 78K: ~6.45 cycles per match (100K: 6.08). Why the extraction loop costs this much is **NOT VERIFIED**.
- **A column-scan find dominates pre-filter below s ≈ 2.8% (contiguous): not measured here.**
  - Arithmetic with V-20's contiguous price (38.4–39.1) and this find (1.22–1.56 per row) gives 3.1–4.1%.
  - For scattered rows (measured), the find passes half of pre-filter between 1% (30%) and 0.1% (79%).
- **An index moves pre-filter's crossover with the graph strategies to a higher selectivity: held by arithmetic.** Scattered moves from ~0.1–0.2% to ~0.5%, and contiguous from ~0–1.7% to 4.2–4.9%. **NOT VERIFIED** until V-21's 1M.
- **Memory stays under 1% of the base: held for posting lists (0.8%) and bitmaps (0.4%).** The sorted index stores keys too and takes 1.6%. Memory does not decide.
- **Update cost is noise next to HNSW's insert: held for appends and bit sets** (3–8 cycles against 1.33–1.44M). **Missed for a sorted index at random keys** (17–18%, the worst case).

**Surprises**
- **The smoke's "index already pays at 10%" did not reproduce.** At 10% the column scan wins at both scales.
- **Order matters only at 50%.** In random order the scan pays the random price even at 50% (318.7 cycles per row), where ascending order costs 123.2.
- **Branchless column find alone costs more than find plus scan at 0.01%, now at p_share ≥ 0.99.** That is 1.563M against 1.492M at 1M, and 164.5K against 148.9K at 100K.
  - This rules out the E/P-core explanation given after the smoke. The cause is **NOT VERIFIED**.
  - Branchy does not show it, and no verdict depends on it: branchy is the cheaper column find at ≤ 1%.

## Work log
- 2026-12-09 (implementer; written while a timed queue ran, then built, tested and smoke-run in the architect's build window; all timing **NOT REPRESENTATIVE**):
  - **Code.** No new dependency, no roaring. Notes are in `src/NOTES.md`, "Attribute indexes (V-22)".
    - `src/filter.rs` adds `posting_lists`, `value_bitmaps`, `select_bits` (bitmap → selection vector) and `Sorted`: ids in key order plus keys, with `run` (two binary searches), `select` (the run copied and sorted by id) and `insert`.
    - Two V-20 functions changed shape, not behaviour. `window_range` is split out of `window` (the index needs the bounds), and `cluster_by` now calls `Sorted::build`.
    - `src/bin/attrindex.rs` (`attrindex sift <n>`, one query, single thread) holds the cells; `scripts/v22-perquery.py` turns a `table.py` output into cycles per query.
  - **Cells** (V-20's units: per matching row, n per pass; per query = × `matches_per_query`):
    - `find` and `prefilter` (find + `scan_selvec`, scattered rows) for `category = v` (6.25%): column branchy/branchless, bitmap, and posting (prefilter only: the list is the selection vector).
    - The same for `ts` windows at V-21's 50 / 10 / 1 / 0.1 / 0.01%: column branchy/branchless and sorted. `prefilter via=sorted_run` scans the run in ts order without the sort (decision 1).
    - `index_build` for all three; `insert` as a posting-list append, a bitmap bit set, and a sorted insert at a random key; `memory` from capacities.
  - **Tests** (`results/V-22/build_test.txt`): build and clippy (release and debug, all targets) are clean; 47/47 pass (44 lib incl. 2 new, 1 `buffered`, 2 `filtered`).
    - `every_index_selects_exactly_the_predicate_matches_in_id_order`: posting lists and `select_bits` equal `select_branchless` for all 16 values (partial last word, dirty buffer). `Sorted::select` equals it for ts windows (of 1…1000) and for key ranges with ties.
    - `sorted_inserts_equal_a_build_and_runs_scan_like_selection_vectors`: half a tied column built, half inserted equals a full build. `scan_selvec` over an unsorted run equals `topk_among` (d = 1 and 16).
    - **Mutation check** (`test_mutation.txt`): dropping the sort in `select`, inserting before equal keys, and losing a bit in `select_bits` each fail a test.
  - **Asm** (`asm_check.txt`): `scripts/v20-asm.sh` on this tree. V-20's eight predicate instances are identical to the committed ones, modulo addresses and symbol hashes.
    - `access::dependent` moved from 93 to 90 instructions. HEAD's `filter.rs` rebuilt here gives 93, so this is the lib's codegen partitioning, not `access.rs`. It still has `blr=2` and no inlined kernel op.
    - The script reads the `filter` binary only. **`attrindex`'s own `select_*` instances were not disassembled (NOT VERIFIED).**
      - What supports them is the per-row prices in the saved 10K smoke (`smoke_n10000.txt`, p_share 1.00), which agree with V-20's smoke (V-20 Work log).
      - Per evaluated row: ts branchless 1.69 (1% and 0.1%) against V-20's ~1.7; ts branchy 1.39 (1%) and 1.18 (0.1%) against 1.2–1.4; category branchy / branchless 2.45 / 1.46 against 2.5 / 1.5.
  - **Smokes** (untimed, another worktree building; the 100K stamp `smoke_n100000_stamp.txt` shows 1-min load 10.87 at the start and 10.09 at the end):
    - 10K (`smoke_n10000.txt`): 55 s wall, peak RSS 10 MB.
    - 100K (`smoke_n100000*.txt`, `…_perquery.txt`): 92 s wall, peak RSS 79 MB. Markers were 922–961 ns at the start and 1,939–2,146 ns at the end (reference 830), and the cells' lowest p_share was 0.08–0.14 at 0.1% and 0.01–0.58 at 0.01%.
      - **Other contaminated cells** (p_share min–max over 5 reps, from `smoke_n100000_table.txt`):
        - 1%: sorted find 0.29–0.78 and `sorted_run` 0.56–0.97.
        - 10%: sorted prefilter 0.75–1.00 and `sorted_run` 0.88–1.00.
        - Every build and insert cell: 0.34–0.91, at ~1.5 GHz (medians 1.45–1.58).
        - Their cycles mix E- and P-core cycles, so they are not P-core prices.
      - **Tables:** `python3 -I scripts/table.py --no-marker-gate results/V-22/smoke_n100000.txt > results/V-22/smoke_n100000_table.txt`, then `python3 -I scripts/v22-perquery.py results/V-22/smoke_n100000_table.txt > results/V-22/smoke_n100000_perquery.txt`. `--no-marker-gate` is there because the end marker fails the gate.
  - **What the 100K smoke suggests (cycles per query, NOT REPRESENTATIVE):**
    - **Finding, column scan:**
      - Branchless: 146–207K at every selectivity.
      - Branchy: 1,094K at 50%, 327K at 10%, 248K at 6.25% and 137–156K at ≤ 1%.
      - In find cells the columns and indexes are L2-resident (ts 0.4 MB, sorted index 0.8 MB at 100K; 4 / 8 MB at 1M, against the 16 MiB L2). Only the prefilter cells read the base from DRAM.
    - **Finding, sorted index:** 1,457K at 50% (the sort), 259K at 10%, 28K at 1%, 2.9K at 0.1% and 0.5K at 0.01%. Bitmap 38K vs column 146K at 6.25%; posting 0.
    - **Pre-filter end to end, best column vs sorted:**
      - 50%: 6.4M vs 7.1M; 10%: 2.90M (2.82–2.92M) vs 2.73M.
      - 1%: 364K vs 203K (1.8×); 0.1%: 211K vs 64K (3.3×); 0.01%: 169K vs 4.3K (39×).
    - **`sorted_run`** (no sort, random id order):
      - 50%: 15.3M, against the sorted select's 7.1M.
      - 10%: 2.40M (2.25–2.62M), below both the best column (2.90M) and the sorted select (2.73M). So in this smoke the index already pays at 10%, and the sort does not.
        - Its p_share was 0.88–1.00, and the sorted select's 0.75–1.00.
      - ≤ 1%: level with the sorted select. At 0.01% both cost 4.3K per query, so the sort costs nothing measurable there.
    - **For the Answer:** at ≥ 10%, setting a run's bits and then `select_bits` (n/64 words + m) is an alternative to the sort. Not built.
    - **Build** (cycles per row): posting 3.3, bitmaps 2.9, sorted 75.5.
    - **Insert:** posting append 3.7, bit set 3.4, sorted insert 46K at 100K (a tail shift, the worst case: random keys).
      - The posting-append and bit-set loops are written inline in the binary and are **not tested**. Only `Sorted::insert` has a test.
    - **Memory** (bytes per row): posting 5.24 (Vec growth slack: 4.0 in use), bitmaps 2.0, sorted 8.0.
  - **Against the predictions (provisional):**
    - **Posting list ~1–2 cycles per match:** the category list costs 0.
      - The ts index's `find` costs 26–29 per match at 50–0.1% (copy and sort by id, plus two binary searches).
      - At 0.01% it costs ~50 per match: ~0.5K per query for 10 matches. That is likely the two binary searches, not the sort (**NOT VERIFIED**), since the sorted and `sorted_run` pre-filters cost the same there.
    - Bitmap ~n/64 + 1 per match: ~6 per match at 6.25%.
  - **To watch in the gated runs:**
    - **0.01%, branchless column.** At 100K, `find` alone (206.6K) costs more than `find` plus the scan (180.1K), from the same instance.
      - p_share was 0.06–0.26 for find and 0.47–0.71 for prefilter, so the two cells split differently between E- and P-cores. That is the likely cause (**NOT VERIFIED**).
      - The saved 10K re-run does not show it at 0.1% (1.69 vs 1.77 cycles per evaluated row, p_share 1.00). An earlier 10K run did, but it was overwritten and is not evidence.
    - **6.25%, posting.** At 100K, `prefilter via=posting` is the slowest at 2,476K per query, above column branchy at 2,155K. p_share was ≥ 0.975 in both, so cause **NOT VERIFIED**.
      - At 10K posting is the cheapest: 52.8 cycles per row, against bitmap 57.8 and column 78–93.
  - **Gated commands** (not started). The 1M wall time is ~3–4 min per process (arithmetic: the 0.01% column cells read the column 10,000 times per pass). The 1M peak RSS estimate is ~0.6 GB (base 512 MB + indexes and buffers; NOT VERIFIED).
    ```
    scripts/gated.sh results/V-22 n100000- /usr/bin/time -l target/release/attrindex sift 100000
    python3 -I scripts/table.py --min-pshare 0.99 results/V-22/n100000-[0-9]*_run*.txt > results/V-22/table_100000_cycles.txt
    python3 -I scripts/v22-perquery.py results/V-22/table_100000_cycles.txt > results/V-22/perquery_100000.txt
    ```
    Then the same with `n1000000-`, `sift 1000000` and `_1000000` file names.
  - **Choices for the architect:**
    1. Keep `prefilter via=sorted_run`? It is beyond the spec, but it decides whether an index should hand out sorted ids.
    2. Pre-filter runs on the scattered layout with V-20's passes (cold rows), while V-21's pre cells repeat one filter (rows at ≤ 1% stay in cache). The comparison with V-21's graph strategies therefore crosses cache regimes.
    3. The sorted insert is priced at random keys (a tail shift), not as an in-order timestamp append.
    4. Bitmaps and posting lists are measured only at 6.25%, with no multi-value predicates.
    5. Accept the V-20 refactors (`window_range`, `cluster_by` via `Sorted::build`)?
- **Architect decisions (2026-12-09).** The binary at 141e468 is the one timed; no source changes after it.
  1. **`sorted_run` stays.** It is the control for whether the sort by id earns anything. In the smoke, `find` cost 26–29 cycles per match at 50–0.1%. At 0.01%, ~50 per match is likely the binary searches (NOT VERIFIED; corrected after review). V-20 measured scattered rows in ascending id order at ~320 cycles per row at 1M, against V-14's shuffled 323, so at low selectivity the sort may buy nothing. The Answer must say which.
  2. **Cache regimes.** V-22's pre-filter cells use V-20's passes: every row matches once per pass, so the scanned rows are cold. V-21's pre cells repeat one filter for all queries, so at ≤ 1% their rows stay in cache (100K) and their prices are warm. The Answer compares against V-21 at 1M where possible, and prices pre-filter scans with V-20's cold per-row prices, not V-21's warm 100K cells.
  3. **The sorted insert is the worst case.** It is priced at random keys, each insert shifting the tail of both arrays. Timestamps usually arrive in order, which makes an insert an append; that case is **NOT VERIFIED** (not measured).
  4. **Bitmaps and posting lists at 6.25% only: accepted.** The 16-value category has one selectivity by construction.
  5. **The V-20 refactors are accepted** (`window_range` split out of `window`; `cluster_by` built on `Sorted::build`). V-20 is on main, so a trivial merge is expected later.
  - **Next:** timed runs, queued after V-21 and V-10.
- 2026-12-10 (implementer; text only, while V-21's 1M queue ran): tabulated the gated runs (`table_*_cycles.txt`, `perquery_*.txt`, each headed by its command) and drafted the Answer. Status: review.
  - The comparisons use V-20's 1M tables and V-15's and V-09's results, all on main, and V-21's 100K Answer draft on v21-wip (c3ec2eb).
  - V-21's 1M batch finished afterwards; no 1M table was in its `results/V-21/` when this was committed, so V-21's 1M is cited as pending.
