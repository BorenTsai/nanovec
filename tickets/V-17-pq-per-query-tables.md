# V-17: PQ with per-query tables (V-08 follow-up)
Status: in-progress | Milestone: M2 | Depends on: V-08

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
