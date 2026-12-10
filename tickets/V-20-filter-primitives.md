# V-20: the price of a filter, per row (M3, Track D)
Status: in-progress | Milestone: M3 | Depends on: V-14, V-15

## Question
Before building any filtered index: what does a filter cost per row to evaluate, and what does scanning only the matching rows cost when they sit together versus scattered? V-08's misses came from primitives we had not priced; this prices M3's.

## Refined
- **Attributes** (synthetic, seeded, one column per attribute, row ids as SIFT's): `category` u8 with 16 values, `tenant` u32 with 10,000 values (Zipf-like sizes), `ts` u32 uniform. Selectivity is set by the predicate (e.g. `category == c`, `ts < t`).
- **Cells** (single thread, NEON, SIFT 1M; 100K first):
  1. Predicate over the column alone (branchy and branchless), producing a bitmap (1 bit per row) or a selection vector (matching ids).
  2. Exact scan of the matching rows only, at selectivity 50 / 10 / 1 / 0.1%: rows **contiguous** (layout clustered by the attribute) vs **scattered** (uniform random ids), through the selection vector.
  3. The same scans through a bitmap test per row (skip non-matching rows inside a streamed scan).
- Report cycles per evaluated row (1) and per matching row and per query (2, 3).

## Predictions (architect, before any code)
- A column predicate costs ≲ 1–2 cycles per row (1–4 bytes streamed per row; V-01's bandwidth).
- Contiguous matching rows cost ~36 cycles each (V-14's streamed price) at every selectivity.
- Scattered matching rows approach V-14's random price (~310 cycles) once they are far apart; at 50% selectivity they are still near-streamed (adjacent rows hit the same lines and pages).
- Skipping inside a streamed scan via a bitmap costs the full stream's bandwidth regardless of selectivity until selectivity is low enough that skipped lines are never fetched (hardware prefetch reach; NOT VERIFIED where).

## Acceptance criteria
- [ ] Tests: every filtered scan returns exactly brute force over the matching rows
- [ ] Gated tables in `results/V-20/` (100K, then 1M)
- [ ] Answer: cycles per row for each primitive and layout, and the selectivity at which scattered rows reach the random price

## Work log
- 2026-12-04: filed by the architect with predictions.
- 2026-12-04 (code only, **unbuilt**: a timed queue held the machine, so nothing was built, tested or run):
  - **Code.** `src/filter.rs` holds the columns, `window`, the four predicates, `cluster_by` and the two scans; `src/bin/filter.rs` takes `filter sift <n>` or `filter syn <n> <dim>` (one query, single thread, NEON, k = 10). `scripts/v20-asm.sh` disassembles the predicates. Notes are in `src/NOTES.md` (filter.rs).
  - **Cells.**
    1. Predicates: {branchy, branchless} × {selection vector, bitmap} over `category == 3` (u8, 6.25%) and over `ts` at 50 / 10 / 1 / 0.1%; per evaluated row.
    2. `scan via=selvec` and 3. `scan via=bitmap` (a bit test per row inside a stream of positions 0..n), each on `layout=contiguous` (rows in ts order with an id map) and `layout=scattered` (as loaded), at the four selectivities; per matching row, with `matches_per_query` on the line for per-query cost.
  - **Selectivity by windows.** The predicate is "ts in the j-th of `of` equal u32 ranges" (window 0 is `ts < t`). A timed pass runs one query per window, so every row matches once per pass and the pass reads the whole base, as V-14's cells do. Repeating one window would leave 0.1–1% of the rows (51 KB–5 MB at 1M) in cache and price L2 hits.
  - **Tests** (written, not yet run):
    - `windows_split_u32_into_equal_ranges`: every value, boundaries included, is in exactly one window, the one ⌊t·of/2³²⌋ gives.
    - `predicates_match_a_plain_filter`: all four primitives, dirty buffers, a partial last bitmap word.
    - `every_filtered_scan_equals_brute_force_over_the_matching_rows`: both scans × both layouts × 4 selectivities × 3 windows equal `data::topk_among` over the matching ids. It includes d = 1, where the k-th distance is almost always tied, so ties must break by original id after reordering. It also checks that `cluster_by` is a stable sort with the rows copied, and that a contiguous window is one block.
  - **Choices for the architect.**
    - (a) No `tenant` column: no V-20 cell needs it.
    - (b) Scattered matching rows are visited in ascending id order (a predicate's selection vector is sorted), not shuffled as in V-14's `random`.
    - (c) One kernel call per matching row, no 1024-row distance column.
    - (d) `scan_bitmap` tests every bit and does not skip zero words, as the ticket specifies.
  - **Next, once the machine is free:** build, clippy and tests. Then `scripts/v20-asm.sh > results/V-20/asm_summary.txt`, to confirm that "branchy" branches on the data and "branchless" does not. Then an untimed 100K smoke run to check peak RSS (estimated at ~0.12 GB for 100K and ~1.2 GB for 1M: base + clustered copy + bitmaps), and then the gated runs.
- **Architect decision (2026-12-04): (a)–(d) approved.**
  - (a) No `tenant` column.
  - (b) Ascending ids for scattered rows, the realistic selection-vector order. The Answer must say that this differs from V-14's shuffled order, and that the hardware prefetcher may help ascending strides (NOT VERIFIED).
  - (c) One kernel call per matching row.
  - (d) No zero-word skipping in `scan_bitmap`, as specified.
  - Build, test and run wait for the architect's go-ahead once the queue is idle.
- 2026-12-04 12:28 (build, tests, asm, untimed smoke; corrected after review). The source was unchanged since b683ad5; the result files' header hash 71815a2 is that tree's pre-rewrite name, now 89c33e1. The outputs are in `results/V-20/` as of b0a8629, and the review fixes below replaced them. Queue 8 was paused by the architect, and V-21 was building alongside.
  - **Build and tests:** release build and clippy (all targets) were clean, and 41/41 tests passed, including the three filter tests.
    - **Mutation check:** keying `scan_selvec`'s heap by position instead of `ids[p]` failed the scan test (d = 1, contiguous). The source was restored and rebuilt, and the asm summary was unchanged.
  - **Asm:** every primitive is what its label says. Both branchy kinds branch on the compare, and neither branchless kind does. `bitmap_branchless` is NEON-vectorized (16 rows per iteration); `select_branchless` is scalar.
  - **Smoke** (`filter sift 100000`, untimed, **NOT REPRESENTATIVE**): run at load 10.80 with another build running. Markers were 856–918 ns at the start and 1,196–1,674 ns at the end (the gate would discard the run). Clock was 0.86–3.32 GHz per rep, and p_share went as low as 0.50.
    - **Cost:** wall 49 s; peak RSS 126 MB (estimate ~0.12 GB).
    - **Prices** (median cycles per row; provisional, against V-14's gated 100K prices of 38.4 contiguous and 291 random, one-at-a-time):
      - **Predicates:** branchless bitmap ~1.0, branchless selection vector ~1.7. Branchy costs 11 at 50%, 3.2 at 10% and 1.2–1.4 at ≤ 1%.
        - For selection vectors, branchy beats branchless below a few %.
        - For bitmaps it never does: the branchless bitmap is cheapest at every selectivity.
        - `category` (branchy / branchless, selection vector then bitmap): 2.5 / 1.5 / 2.5 / 1.0.
      - **Contiguous selection-vector scan:** 38.3 / 38.8 / 45 / 83 at 50 / 10 / 1 / 0.1%. The 50% price equals V-14's contiguous price. The rise at 0.1% (100 rows per query) may be a fixed cost per query (NOT VERIFIED).
      - **Scattered selection-vector scan:** 87 / 225 / 264 / 239. That is 0.77× V-14's random price at 10%, 0.82–0.91× at ≤ 1%, and 2.3× the streamed price at 50%.
      - **Bitmap scan:** 37 / 52 / 191 / 1,726 (contiguous) and 64 / 256 / 535 / 1,966 (scattered).
        - At ≤ 1% the n bit tests per query dominate.
        - Subtracting the selection-vector row price leaves ~1.5–1.7 cycles per bit tested (contiguous at 1% and 0.1%, scattered at 0.1%) and ~2.7 for scattered at 1% (NOT VERIFIED: a difference of two contaminated cells).
      - **Unexplained:** the scattered bitmap scan (64) beats the scattered selection-vector scan (87) at 50%, although both score the same rows in the same order.
        - **Reviewer's hypothesis (Q6), NOT VERIFIED:** at 50% the bit test mispredicts about half the time, and the wrong path's loads touch the skipped rows, which helps the prefetcher. The control below tests it.
- 2026-12-09 (review fixes; both reviews FAILed on fixable items; untimed, machine free, V-21's `filtered` running alongside):
  - **Shared with V-21 (architect):**
    - `ts_column` is now a seeded permutation of 0..n, the inverse of `data::sample_ids(n, n, seed)` as in V-21.
    - `window(j, of, n)` splits 0..n at ⌈j·n / of⌉, so every window matches exactly n / of rows (100K: 50,000 / 10,000 / 1,000 / 100, printed as `matches=`).
    - V-21 is to adopt `ts_column`, `window`, `scan_selvec` and `cluster_by` after the merge.
  - **Correctness:**
    - Each pass visits the windows in a seeded order (`sample_ids(of, of, 23)`), so a contiguous pass is no longer one sweep that hides each query's start-up.
    - Dropped the `gb_per_s` note.
    - Predicate labels print `matches`.
    - Added the Q6 control `scan via=selvec_touching` (scattered, 50% and 10%).
    - NOTES now cite the asm for "kernel called through a pointer": the three scans and V-14's `contiguous` / `random` / `dependent` each call it with `blr`, with nothing inlined (`asm_summary.txt`, second part).
    - NOTES list heap pushes (~33 of 100 scored rows at 0.1%) as a per-query contributor.
  - **Simplicity:**
    - The tests use `ts_column`.
    - `cell` moved to `bench::row_cell`, and `bin/access.rs` uses it. `access_format_diff.txt` compares `access sift 10000` (untimed) with `results/V-14/n100000-1_run1.txt` on labels and field names, values stripped: identical, 15 lines.
    - `cluster_by` also returns the reordered key.
    - The loop variable is now `of`.
  - **Build and tests** (`build_test.txt`): build and clippy (debug and release, all targets) are clean, and 41/41 tests pass.
    - The window test now checks every ts value of two permutations (n = 1,037 and 3,000) and the window sizes.
    - The scan test covers the control too.
    - The mutation check was redone on this code (`test_mutation.txt`) and fails as it should.
    - The predicate asm is unchanged (`asm_summary.txt`, `asm/*.s`).
  - **Smoke** (`smoke_n100000.txt`, untimed, **NOT REPRESENTATIVE**, worse than the first):
    - **Conditions:** load 8.04 → 11.86 with V-21's `filtered` holding a core. Markers were 1,674–1,977 ns, clock 0.32–1.80 GHz per rep, and p_share went as low as 0.22, so many reps ran on E-cores and their cycles are not P-core cycles.
    - **Cost:** wall 55 s, peak RSS 124 MB.
    - **Q6 control** (median cycles per matching row, selection vector / bitmap / selection vector touching skipped rows):
      - **50%:** 144.5 / 94.1 / 107.6. Touching closes ~73% of the gap, which is consistent with the hypothesis.
      - **10%:** 427 / 336 / 446. Touching does not close the gap.
      - Both are NOT VERIFIED: p_share in these cells was 0.22–0.49. The gated runs decide.
  - **Gated commands unchanged:** `scripts/gated.sh results/V-20 n100000- /usr/bin/time -l target/release/filter sift 100000`, then the same with `n1000000-` and `sift 1000000`. 1M peak RSS is expected at ~1.2 GB (×10 from 100K; NOT VERIFIED).
