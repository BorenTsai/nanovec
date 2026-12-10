# V-22: an attribute index: when does it pay for itself? (M3, Track D3)
Status: in-progress | Milestone: M3 | Depends on: V-20, V-21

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
- [ ] Tests: each index returns exactly the predicate's matches
- [ ] Gated tables in `results/V-22/` (100K, then 1M)
- [ ] Answer: the selectivity below which an attribute index is required, and its build/memory/update price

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
  - **Smokes** (untimed, another worktree building, load 10–18):
    - 10K (`smoke_n10000.txt`): 55 s wall, peak RSS 10 MB.
    - 100K (`smoke_n100000*.txt`, `…_perquery.txt`): 92 s wall, peak RSS 79 MB. Markers were 922–961 ns at the start and 1,939–2,146 ns at the end (reference 830), and the cells' lowest p_share was 0.08–0.14 at 0.1% and 0.01–0.58 at 0.01%.
  - **What the 100K smoke suggests (cycles per query, NOT REPRESENTATIVE):**
    - **Finding, column scan:** ~140–210K at every selectivity.
    - **Finding, sorted index:** 1,457K at 50% (the sort), 259K at 10%, 28K at 1%, 2.9K at 0.1% and 0.5K at 0.01%. Bitmap 38K vs column 146K at 6.25%; posting 0.
    - **Pre-filter end to end, best column vs sorted:**
      - 50%: 6.4M vs 7.1M; 10%: 2.9M vs 2.7M.
      - 1%: 364K vs 203K (1.8×); 0.1%: 211K vs 64K (3.3×); 0.01%: 169K vs 4.3K (39×).
      - So the index starts to pay between 10% and 1% here.
    - **`sorted_run`** (no sort, random id order) costs 15.3M at 50% against the sorted select's 7.1M, and is level with it at ≤ 1%.
    - **Build** (cycles per row): posting 3.3, bitmaps 2.9, sorted 75.5.
    - **Insert:** posting append 3.7, bit set 3.4, sorted insert 46K at 100K (a tail shift).
    - **Memory** (bytes per row): posting 5.24 (Vec growth slack: 4.0 in use), bitmaps 2.0, sorted 8.0.
  - **Against the predictions (provisional):**
    - Posting list ~1–2 cycles per match: the category list costs 0, but the ts index's selection vector costs ~26–50 per match because of the sort by id.
    - Bitmap ~n/64 + 1 per match: ~6 per match at 6.25%.
  - **To watch in the gated runs:** at 100K and 0.01%, branchless `find` alone (206.6K) costs more than `find` plus the scan (180.1K), from the same instance; both cells are contaminated (p_share ≤ 0.47). The saved 10K re-run does not show this at 0.1% (1.69 vs 1.77 cycles per evaluated row, p_share 1.00). An earlier 10K run did, but it was overwritten and is not evidence. Cause **NOT VERIFIED**.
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
  1. **`sorted_run` stays.** It is the control for whether the sort by id (26–50 cycles per match in the smoke) earns anything. V-20 measured scattered rows in ascending id order at ~320 cycles per row at 1M, against V-14's shuffled 323, so at low selectivity the sort may buy nothing. The Answer must say which.
  2. **Cache regimes.** V-22's pre-filter cells use V-20's passes: every row matches once per pass, so the scanned rows are cold. V-21's pre cells repeat one filter for all queries, so at ≤ 1% their rows stay in cache (100K) and their prices are warm. The Answer compares against V-21 at 1M where possible, and prices pre-filter scans with V-20's cold per-row prices, not V-21's warm 100K cells.
  3. **The sorted insert is the worst case.** It is priced at random keys, each insert shifting the tail of both arrays. Timestamps usually arrive in order, which makes an insert an append; that case is **NOT VERIFIED** (not measured).
  4. **Bitmaps and posting lists at 6.25% only: accepted.** The 16-value category has one selectivity by construction.
  5. **The V-20 refactors are accepted** (`window_range` split out of `window`; `cluster_by` built on `Sorted::build`). V-20 is on main, so a trivial merge is expected later.
  - **Next:** timed runs, queued after V-21 and V-10.
