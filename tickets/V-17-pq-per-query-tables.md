# V-17: PQ with per-query tables (V-08 follow-up)
Status: done | Milestone: M2 | Depends on: V-08

## Question
Does IVF-PQ become a speed tool once each probed list stops building its own lookup table? V-08 found per-probe work at m = 16 cost 66K cycles against ~41K to scan the same rows as floats, and V-15's insert path puts one table at ~38K cycles (4,096 entries at ~9.4 cycles).

## Refined
- Residual decomposition (standard IVFADC; design guidance, not evidence): with r̂ the reconstructed residual, ‖q − c − r̂‖² = ‖q − c‖² + (‖r̂‖² + 2⟨c, r̂⟩) − 2⟨q, r̂⟩. The first term is the centroid distance already computed per probe, the second is precomputed once per vector at build (4 B per vector), and ⟨q, r̂⟩ comes from **one m × 256 table per query** shared by every probe.
- Same configs as V-08 at 1M; assert the same top-k as V-08's search up to float rounding (distance ties resolved by id).
- Add V-08's open item: a table-only timing cell, so the table's cost is measured directly.

## Predictions (architect, before any code; arithmetic from V-08 and V-15)
- At m = 16, nprobe 64, rerank 0: removing 64 per-probe tables (~38K cycles each) and adding one per-query table takes V-08's 4.28M cycles per query to ~1.9M.
- With rerank 640 (recall 0.995; re-rank unchanged at ~910 cycles per candidate) that is ~2.5M against IVF-Flat's 2.67M at the same nprobe: **IVF-PQ roughly ties IVF-Flat in RAM**, at 14–40× less index memory.
- The table-only cell lands near V-15's ~9.4 cycles per entry.

## Acceptance criteria
- [ ] Test: identical results to V-08's search at matching settings
- [ ] Gated tables in `results/V-17/`, including the table-only cell
- [ ] Answer: does PQ's verdict ("memory, not speed, in RAM") still hold with per-query tables

## Work log
- 2026-12-02 (implementer; worktree `nanovec-v17`, branch `v17-wip` from c0568a8). A V-15 timed run held bench-lock throughout, so every build, test and run used `taskpolicy -b`. Nothing here is timed or gated.
  - **Code** (dc85d25; notes in `src/NOTES.md`, "pq.rs: per-query tables (V-17)"):
    - `IvfPq::search_query_table_with` scores a code as ‖q − c‖² + term − 2⟨q, r̂⟩.
      - ‖q − c‖² comes from probe selection: `Ivf::probe_dists`, which `probes` now wraps.
      - ⟨q, r̂⟩ comes from one table per query, `Pq::table(q, dot_neon)` (V-08's function, inner-product kernel).
      - The term ‖r̂‖² + 2⟨c, r̂⟩ is one f32 per row: `terms`, filled by `build`, and `tail_terms`, filled by `insert` (V-15).
    - V-08's path stays: `search_with`'s scan loop is unchanged, and its re-rank tail moved verbatim into `finish`, which both paths call. Both skip tombstoned ids before scoring.
    - `IvfPq::bytes()` now counts the terms (+4 B per row); the build line adds `term_bytes`.
  - **Tests** (`results/V-17/tests.txt`): 30/30 pass; build and clippy (all targets) have no warnings.
    - `per_query_table_search_returns_the_per_probe_ids` covers 600 rows, where rows 300..600 repeat rows 0..300 (exact ties, broken by id) and 150 are inserted after the build. Over nprobe ∈ {1, 3, 6}, k ∈ {1, 10} and rerank ∈ {0, 40, 600 = every candidate}, with and without tombstones, the ids equal `search` / `search_with`. It also asserts that every query's top 10 holds a tied pair.
    - `per_query_terms_reproduce_the_per_probe_adc`: for every built and inserted code in every list, the per-query distance equals that list's residual-table ADC within 1e-5 relative.
    - `one_dim_subspaces_on_small_integers_are_exact` now also requires the per-query path to equal brute force exactly (m = d, nlist = 1).
    - Mutation check (`results/V-17/mutations.txt`): dropping the term, ignoring `keep` in the new path, giving inserted rows a term computed with the wrong centroid, or dropping ‖q − c‖² each fails at least one of these tests.
  - **Binary** `pq`:
    - Every V-08 cell (label unchanged) is followed by its pair `ivfpq neon tables=per_query ...`, with `table_entries` = m·256 and touched = scanned + nlist + m·256.
    - Per build, `table_only l2sq_neon` (V-08's table kind, its open item) and `table_only dot_neon` (this ticket's table): one m×256 table per query and nothing else, touched = m·256, so `cycles_per_touched` is cycles per entry. Their recall prints 0.
  - **Smoke run, 10K, 1,000 queries** (`results/V-17/smoke_10000.txt`; NOT REPRESENTATIVE, recall only): `taskpolicy -b` kept it on E-cores (p_share 0.000 in every rep). All 131 cells ran.
    - Recall@10 is equal in **61 of 61** pairs (`results/V-17/smoke_10000_recall_pairs.txt`, which embeds its script). That covers the m = d control (0.9761 both) and every m × nprobe × rerank cell, e.g. m = 16, nprobe 64: 0.6939 at rerank 0, 1.0000 at rerank 640, in both paths.
    - The build lines show `term_bytes` = 40,000 (4 B × 10K rows) in every build.
  - **For the architect:**
    - **Merge order vs V-15.** `IvfPq::insert` now also computes the term (a decode and two d-dim dots), and `bytes()` counts +4 B per row. V-15's queued 1M `fresh` runs would therefore print shifted `insert index=ivfpq` costs and `ivfpq` bytes against its 100K results if V-17 merges first. The bytes shift is +4 B per row; the insert shift is expected under 1% but is NOT VERIFIED (untimed). Merge after those runs, or note the shift in V-15.
    - **Index memory with terms** (arithmetic from V-08's 1M sizes; the gated build lines will measure it): 16.7 / 24.7 / 40.7 MB at m = 8 / 16 / 32, so 12.6–31× smaller than the floats rather than the prediction's 14–40×. V-08's index size is `index_bytes` − `term_bytes`.
    - **Two table-only cells per build** rather than one: l2sq answers V-08's open item, and dot is the table this path actually builds. They also run for the m = d control.
    - **Gated run length.** A process now has 131 cells against V-08's 62, and V-08's 1M processes took 19–39 min each.
- **Architect decisions (2026-12-02):**
  - Merge V-17 into main only after V-15's 1M runs.
  - **Prediction refined** (allowed: nothing has been timed): index memory with the per-row term is ~16.7 / 24.7 / 40.7 MB at 1M, so 12.6–31× smaller than floats, not 14–40× (arithmetic from V-08's sizes; the gated build lines measure it).
  - Two table-only cells per build: accepted.
  - Gated runs use `pq sift <n> <nq> pairs`: V-17's grid only (the m = d control unpaired, then m 8/16/32 × nprobe 16/64 × rerank 0/160/640 paired, plus the table-only cells).
  - Review follow-ups: `decode` private; `per_probe`, `per_query` and `scanned + nlist` computed once per nprobe; the distance test uses `idx.pq.m`; no allocation when computing a term (V-15 times inserts); an untimed `ids_equal` on every pair; a label filter for `scripts/v07-speedup.py`.
- 2026-12-02 (implementer, after the decisions; `taskpolicy -b` while the V-15 queue ran):
  - **Code** (80395d9):
    - `pairs` (4th argument) runs 45 cells against 131 without it.
    - Each per-query label ends with `ids_equal`: the fraction of queries whose top-k ids equal V-08's, computed once before timing.
    - `Pq::term` now sums per-subspace dots straight from the codebook rows, so no decode and no allocation. That reaches the "decode into a reused buffer" goal with less code: `decode` is test-only again, as in V-08.
    - `scripts/v07-speedup.py` takes an optional label filter (`!` negates). Without it, the V-07/V-08/V-09 outputs are byte-identical (`results/V-17/speedup_unchanged.txt`). The filter keeps the intended rows (`speedup_filter_check.txt`, NOT REPRESENTATIVE numbers).
  - **Tests** (`results/V-17/tests.txt`, resaved at 80395d9): 30/30 pass, no warnings. The mutation check was re-run at 80395d9 and all 4 bugs are still caught (`mutations.txt`).
  - **`pairs` smoke, 10K** (`smoke_10000_pairs.txt`; NOT REPRESENTATIVE; E-cores, p_share 0.000):
    - 45 cells: no flat control, the m = d control unpaired (recall 0.9761), 18 pairs and 8 table-only cells.
    - Recall is equal and `ids_equal` = 1.0000 in **18 of 18** pairs: every one of the 1,000 queries returns the same top-10 ids from both paths (`smoke_10000_pairs_check.txt`).
  - **Estimate: one 1M `pairs` process takes 16.4–19.1 min, NOT VERIFIED** (`estimate_1M_pairs.txt`; medians over all 8 of V-08's 1M runs, including the one its marker gate discarded):
    - Builds take ~205 s.
    - The unpaired m = d control cell takes ~584 s, about half the total.
    - The 18 V-08 cells take ~138 s, and the untimed `ids_equal` passes ≤ 39 s.
    - The 18 per-query cells are bounded by ~0 and their V-08 pairs (138 s).
    - Table-only cells, load, markers and the end rest add ~38 s (rough).
    - It is not scaled from the 10K smoke: 1M lists are ~10× longer, so the 10K per-query/per-probe ratio would understate 1M.
  - **For the architect:** `pairs` output has no flat control line, so `v07-speedup.py` cannot compute vs_flat on it (`speedup_filter_check.txt` ends in a NameError). Either re-add the flat cell in `pairs` mode (~101 s per 1M process, 90–151 s; `estimate_1M_pairs.txt`) or quote V-08's Flat (35.17M cycles at 1M).
- **Architect decision (2026-12-02):** `pairs` runs the same-process flat control first, as V-08 does, and drops the m = d control (V-08 measured it, and it costs ~584 s per 1M run). Default mode is unchanged.
- 2026-12-02 (implementer; `taskpolicy -b` throughout):
  - **Code** (e0d2a0b): `pairs` is now 43 cells: the flat control, then m 8/16/32 × nprobe 16/64 × rerank 0/160/640 each paired, plus 6 table-only cells. Tests 30/30, no warnings (`results/V-17/tests.txt`, resaved at e0d2a0b).
  - **`pairs` smoke r2, 10K** (`smoke_10000_pairs_r2.txt`; NOT REPRESENTATIVE):
    - It has 1 flat line, no m = d control, 6 table-only cells and 3 builds. Recall is equal and `ids_equal` = 1.0000 in **18 of 18** pairs (`smoke_10000_pairs_r2_check.txt`).
    - `v07-speedup.py 10000 <table> tables=per_query` and `'!tables=per_query'` both run on its table and keep the right rows, with vs_flat computed (`speedup_filter_check_r2.txt`). A per-query row's touched includes its m·256 entries, e.g. 3,943 = 1,794.9 + 100 + 2,048.
  - **Estimate: one 1M `pairs` process takes 6.7–9.4 min, NOT VERIFIED** (`estimate_1M_pairs_r2.txt`, same method as `estimate_1M_pairs.txt`):
    - Builds take ~109 s and the flat cell ~101 s.
    - The 18 V-08 cells take ~138 s, the untimed `ids_equal` passes ≤ 39 s, and the per-query cells between 0 and 138 s.
    - About 36 s goes to the rest.
    - Five 1M processes therefore take ~34–47 min, plus `bench.sh`'s waits for a load below 6.
  - **Gated commands** (not run here):
    - **Lock.** `bench-lock.sh` locks `<repo root>/.bench.lock`, so runs started from this worktree would not serialize with main's queue. Run them from main's root, with absolute paths to this worktree's binary and results directory.
    - **Scripts and data.** Main's `gated.sh`, `bench.sh`, `bench-lock.sh` and `table.py` are identical to v17-wip's (main 9d19fca). `pq` reads `data/sift` relative to the current directory, which here holds the same files.
    - 100K gated: `cd /Users/user/Projects/dbs/nanovec && scripts/gated.sh /Users/user/Projects/dbs/nanovec-v17/results/V-17 n100000-pairs- /usr/bin/time -l /Users/user/Projects/dbs/nanovec-v17/target/release/pq sift 100000 1000 pairs`
    - 1M ×5: `cd /Users/user/Projects/dbs/nanovec && scripts/bench.sh /Users/user/Projects/dbs/nanovec-v17/results/V-17 n1000000-pairs-1 5 /usr/bin/time -l /Users/user/Projects/dbs/nanovec-v17/target/release/pq sift 1000000 1000 pairs`
    - `nanovec-v17/target/release/pq` is built from e0d2a0b. Later commits change only results and this ticket.
- 2026-12-03 (architect; timing queue 4, AC throughout, one run per `bench.sh` call): 100K `pq sift 100000 1000 pairs` ×8, all kept; 1M: five ran, three kept (r2 and r3 start markers 934 and 1,037 ns); two more are queued (queue 5). The 1M figures below are **provisional on 3 kept runs**, and the 1M Flat scan every 1M speedup divides by rests on 6 of 15 reps after the P-core filter (34.98–35.55 cycles per row). Tables: `results/V-17/table_{100000,1000000}_cycles.txt`; speedups from `scripts/v07-speedup.py <n> <table> '!tables=per_query'` and `'tables=per_query'`.

## Answer (2026-12-03; 1M final on 5 kept runs)
**With one lookup table per query instead of one per probed list, IVF-PQ does 1.6–1.9× less work at 1M and 2.3–2.8× less at 100K, with the same recall. At 1M with V-08's partitioning (nlist 1,000) it ties IVF-Flat: 2.50M against 2.67M cycles per query at recall 0.995 (about 6% apart, cross-process). At 100K with equal partitioning it still does 1.27–1.39× more work, and IVF-Flat's best configuration does 1.3–1.8× less work at every target on both rungs.**

Cycles per query, speedup over each process's own Flat scan:

| n | recall | per-probe tables (V-08 path) | per-query tables | IVF-Flat best (V-07) |
|---|---|---|---|---|
| 100K | ≥ 0.90 | 6.8× | 15.5× | 19.5× |
| 100K | ≥ 0.95 | 4.4× | 11.1× | 19.5× |
| 100K | ≥ 0.99 | 1.8× | 5.0× | 8.4× |
| 1M | ≥ 0.90 | 30.1× | 48.8× | 61.8× |
| 1M | ≥ 0.95 | 12.5× | 21.0× | 35.7× |
| 1M | ≥ 0.99 | 7.4× | 14.3× | 20.1× |

- **Same results, up to rounding.** `ids_equal` is 1.0000 in every paired cell except two at 1M (m = 32, rerank 0, nprobe 16 and 64): 0.9990, where float rounding reordered one query's top-10. Recall is equal in every pair.
- **Predictions:** at m = 16, nprobe 64, rerank 0 the per-query path costs 1.85M cycles, predicted ~1.9M (**held**). With rerank 640 it costs 2.50M (per-probe 4.81M), predicted ~2.5M (**held**). Against IVF-Flat at the same nlist 1000 and nprobe 64 (2.67M, recall 0.995) that is a **rough tie, held** (6% cheaper). The table-only cells land at 9.42 cycles per entry at m = 16, against V-15's 9.36–9.45 (**held**).
- **The table cost, now measured directly** (table-only cells, both rungs): 9.8 / 9.4 / 8.3 cycles per entry for m = 8 / 16 / 32 (V-08's l2sq tables); the per-query dot tables are 1–5% cheaper. At m = 16 one table is ~38.6K cycles, about 58% of V-08's 66K per probed list, settling V-08's open split.
- **Memory:** 16.7 / 24.7 / 40.7 MB at 1M (codes plus one 4 B term per row), 12.6–31× smaller than the floats, as refined before the runs.
- **Why IVF-Flat still leads at its best:** its best cells use nlist 4,000 (fewer rows per probe); this sweep kept V-08's nlist 1,000. Per-query tables make a per-probe cost of ~1K codes (~26 cycles each) plus the shared centroid term, so a finer IVF-PQ might close the gap: **NOT VERIFIED (not swept)**.
- **What changes in the map:** PQ's in-RAM speed penalty shrinks from ≥ 1.8× (V-08) to a tie at equal partitioning at 1M, with 12.6–31× less index memory; IVF-Flat's best configuration still does 1.3–1.8× less work. Its re-rank still needs the full vectors (V-08), so the memory saving holds only where those can live on a slower tier (M4).
- 2026-12-03 (architect, after the one-round review): FAIL on two claims fixed above (ids_equal 0.9990 in two 1M cells; tie scoped to 1M at nlist 1,000, with IVF-Flat's best still 1.3–1.8× ahead); nits applied (ratios per rung, dot-table range, the rerank-0 prediction's verdict, the provisional wording and the 1M Flat rep count).
- 2026-12-03 (architect, final): queue-5 top-ups r6 and r7 (quiet machine, both kept) bring 1M to 5 kept runs (r1, r4–r7). Numbers moved ≤ 2%; verdicts unchanged. Runs r1/r4/r5 overlapped other agents' untimed work; against r6/r7 their cycles per touched differ by −1.5% to +1.2% (median 0.0%, `results/V-17/contention_check.txt`), so cycle-based results are unaffected. **V-17 done.**
