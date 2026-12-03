# V-15: write path and freshness across indexes (exploration)
Status: done | Milestone: M2 (exploration) | Depends on: V-07, V-08, V-09

## Question
What does each index charge for keeping up with writes (inserts, deletes, data drift), and where does that cost land: insert latency, query latency, recall, or a background rebuild? Is any index fundamentally write-bottlenecked, or is it a throughput tax that buffering hides?

## Refined
Indexes, all existing nanovec code unless noted:
1. **Flat.** Append, and delete through a tombstone bitmap. This is the baseline: it never loses recall.
2. **IVF-Flat (V-07).** Insert = nearest of nlist centroids + append to that list. Centroids stay fixed (no retrain). Delete = tombstone.
3. **IVF-PQ (V-08).** Same as IVF-Flat, plus encoding the residual with fixed codebooks.
4. **HNSW (V-09).** Incremental insert into a built graph (efConstruction 200), the same code path as build. Delete = tombstone: deleted nodes stay traversable but are excluded from results.
5. **SPFresh-style IVF (new, only once 1–4 are measured).** IVF-Flat plus local rebalancing in RAM:
   - a list that grows past a threshold is split in two by 2-means;
   - vectors near the old boundary are reassigned to whichever nearby centroid is now nearest.

   The design comes from the SPFresh paper (SOSP 2023, LIRE protocol). The paper is design guidance, not evidence. SPANN's disk layout is out of scope here (that's M4).
6. **Buffered segment** (the LSM-style design), on top of HNSW or IVF. New vectors go to a flat buffer that is searched by brute force and merged by a full rebuild once it reaches B rows.

Workload (SIFT; 100K first, then 1M):
- Build on the first 50% of the base. Then stream in the remaining 50% in arrival order, in steps of 10%.
- **Drift variant:** sort the stream by distance to one far-away point, so later inserts come from a region the initial centroids never saw. The random-order stream is the control.
- **Deletes:** delete 10%, 30% and 50% of the initial rows at random.

Measure at each step:
- insert ns and cycles per vector (single thread, burst);
- recall@10 and query cycles at a fixed setting (IVF nprobe and HNSW ef chosen for recall 0.95 at build time), against exact ground truth recomputed for the live set;
- index bytes;
- for SPFresh-style IVF: splits and reassigned vectors per 1,000 inserts;
- for the buffered segment: query cycles vs B, and the time of one rebuild.

Out of scope: concurrent writers. All our indexes are single-thread (V-09's `RefCell` scratch). Contention under concurrent inserts is **NOT VERIFIED** here; say so in the Answer.

## Predictions (architect, 2026-11-30, before any code; may be refined before any run, never after)
Basis: V-07 build and query results, V-14 access costs, and V-09's untimed 10K check (~80 µs per insert at M = 16, unsaved, so a weak basis).

| cell | prediction | basis |
|---|---|---|
| Flat insert | <100 ns per vector (one 512 B append) | V-14 contiguous |
| IVF-Flat insert, 1M nlist 1000 | ~11 µs (1,000 centroid distances × 36 cycles ≈ 36K cycles at 3.4 GHz) | V-07 |
| HNSW insert, 1M M=16 | 0.5–2 ms (efC 200 search ≈ 3K distances at 90–180 ns, plus up to M re-prunes) | V-14, V-09 (weak) |
| HNSW / IVF insert cost ratio | **~50–200×** | the two rows above |
| IVF recall after +50% inserts, random order | within 0.01 of build-time recall | the data distribution doesn't change |
| IVF recall after +50% inserts, drift order | drops ≥ 0.05 at fixed nprobe; lists skew; p99 rises | V-07 skew → p99 |
| HNSW recall after +50% inserts | within 0.01 (inserts are a full build step) | algorithm |
| HNSW, 50% tombstoned | recall at fixed ef drops, and query cycles rise ≥ 1.5×, because dead nodes are still expanded | weak |
| SPFresh-style vs fixed IVF, drift order | recovers most of the drop, at < 2× the fixed-IVF insert cost | weak: paper claims, not our data |
| Buffered segment | query cost grows linearly in B at V-14's contiguous ~36 cycles per row; B ≈ 1–5% of n stays within 2× of the unbuffered query | V-14, V-07 |

Ways it could be wrong, each worth a finding:
- HNSW inserts may be cheaper than predicted, if the upper layers and hub nodes stay in cache (the same caveat as V-14's implication for V-09).
- The drift stream may not move IVF recall if SIFT's sorted order still covers every centroid's region.

## Acceptance criteria
- [ ] Test: after inserts, a search with nprobe = nlist (IVF) or ef ≥ n (HNSW) equals brute force over the live set. Tombstoned ids never appear.
- [ ] Test (SPFresh-style): after a split, every vector sits in exactly one list, and the id map is a bijection onto the live set.
- [ ] Gated tables in `results/V-15/`, at 100K then 1M, for both stream orders and the delete sweep
- [ ] Answer: each prediction held or missed. Which index is write-bottlenecked, and on which axis (insert cost, recall drift or delete decay). Whether buffering hides the cost and at what B. Concurrency marked **NOT VERIFIED**.

## Work log
- 2026-11-30: filed by the architect after a user question on HNSW write cost. Index 5 is built only once 1–4 are measured; complexity is earned.
- 2026-11-30 (phase 1 code, edits only, **not yet built or tested**; V-08 timing was running):
  - **Inserts.** Per-list tails for `Ivf`/`IvfPq` (Flat = `Ivf` at nlist 1); HNSW split into `new` + `insert`, `build` = both.
  - **Tombstones.** `search_with(.., keep)` on each index; `data::topk_among` gives live-set ground truth.
  - **Tests.** One insert-plus-tombstone vs brute-force test each in ivf.rs, pq.rs and hnsw.rs.
  - **Binary.** `src/bin/fresh.rs` (current behaviour in `src/NOTES.md`, "Write path").
  - **Note for timing.** `Ivf::search` and `IvfPq::search` now route through `search_with`, so build only after V-08 timing ends.
- 2026-12-01 (implementer, on battery): phase-1 code builds after two small fixes (a lifetime error in `fresh.rs`, clippy `is_multiple_of`); tests 28/28. Paused for V-09's 1M run.
- **Architect decisions (2026-12-01, while V-09 1M timing runs):**
  - Recall-only runs keep `run_config_approx`'s timed reps: no new no-timing path in shared bench code. On battery their timing is labelled NOT REPRESENTATIVE; on AC the same runs become the gated evidence.
  - `pick` must not fall back silently. If no setting reaches recall 0.95, the label says so (e.g. `target_missed`), and the Answer reports the fixed setting actually used.
  - Rebuild check: proceed as planned (main built in a separate `--target-dir`); identical ids are the acceptance bar, including the chunked `Ivf::search`.
  - Re-run and save test and clippy output (`results/V-15/tests.txt`) before the ticket closes.
- 2026-12-02 (implementer, on AC, plain runs that are **not** gated; all timing NOT REPRESENTATIVE):
  - Merged main (2072e45); `pick` labels misses `_target_missed`; `fresh` prints list skew; `tests.txt` saved (no warnings, 28/28).
  - **Rebuild check PASS** (`results/V-15/rebuild_check.txt`): 23 configs (2,300 id lists) of the V-07/08/09 search paths on SIFT 10K are byte-identical. It was a one-off run, main 2072e45 vs v15 7d29f3b, and `scripts/v15-rebuild-check.sh` hard-codes the branch names `main` and `v15-wip`.
  - **100K, 100 queries, reorder-only drift** (`results/V-15/fresh_100000_{random,drift}.txt`, `recall_100000.txt`; RSS 237 MB): IVF 0.979 → 0.981 and HNSW 0.956 → 0.940–0.946 at ef 20 after +50%; recall doesn't drop with 50% tombstones.
  - **List skew and bytes:** max list 449 → 1262 in both orders (same final set); IVF 26.0 → 51.8 MB, IVF-PQ 1.30 → 2.30 MB, HNSW 15.4 MB preallocated.
  - **Reading:** at 100 queries ±0.01 is noise, and this drift only reordered the stream, so it couldn't move IVF recall (superseded by the redefinition below).
- **Architect decisions (2026-12-02, after the 100K recall-only runs):**
  1. **Drift is redefined; predictions unchanged.** The first drift stream only reordered the second half; the build half was still a random 50% of SIFT, so the centroids covered every region and recall could not move. That is the workload's fault, not a finding. New `drift`: sort all n rows by distance to the far point, build on the nearest 50%, stream the rest in increasing distance. The reorder-only result (no drop) stays in this log as measured. `random` remains the control.
  2. **1,000 queries** in all further runs (as V-07 to V-09); 100 queries can't resolve the ±0.01 predictions.
  3. **Fresh-build controls**, only where they separate "insert penalty" from "n grew": after the last insert step, and after the 50% delete, rebuild each index (IVF and IVF-PQ with retrained centroids, HNSW) on the live set and report the same recall/cost line labelled `control rebuild`.
  4. **HNSW hops and distances per query** on every HNSW line (as in V-09). They test "dead nodes are still expanded" without a clock.
- 2026-12-02 (implementer, after decisions 1–4; plain runs, **not gated**, all timing NOT REPRESENTATIVE):
  - **Code** (dd0ed14):
    - `drift` reorders the rung by distance to [1000]^d, builds on the nearest half, and streams the rest outward.
    - `control rebuild` bytes, lists and recall lines appear after insert5 and after delete50. Each rebuilds IVF, IVF-PQ (centroids retrained) and HNSW on the live set; result ids are mapped back to rung ids.
    - Every HNSW line carries `hops_per_query` and `dists_per_query`.
    - `results/V-15/tests.txt` resaved: no warnings, 28/28 pass.
  - **Runs.** `results/V-15/fresh_100000_q1000_{random,drift}.txt` (1,000 queries), pivoted in `results/V-15/recall_100000_q1000.txt`. Peak RSS is 396 MB (random) and 386 MB (drift). No `target_missed`.
    - Random settings: ivf nprobe 16, ivfpq nprobe 64, hnsw ef 40.
    - Drift settings: ivf nprobe 32, ivfpq nprobe 128, hnsw ef 40. 128 is the largest option, and it reached exactly 0.950.
    - The 100-query files above stay as the measured reorder-only result.
  - **Recall at fixed settings** (build → insert5 [control] → delete50 [control]):
    - random: ivf .951 → .961 [.957] → .958 [.957]; ivfpq .953 → .940 [.943] → .946 [.948]; hnsw .984 → .977 [.976] → .984 [.978]
    - drift: ivf .989 → .991 [.992] → .989 [.993]; ivfpq .950 → .934 [.938] → .943 [.949]; hnsw .983 → .980 [.980] → .988 [.983]
  - **List skew** (min/median/max):
    - Drift: the max list grows 348 → 542 → 775 → 1096 → 1279 → **2303**, and a retrained rebuild gives 29/291/1025.
    - Random: 449 → 1262, and a rebuild gives 35/302/971.
  - **HNSW distances per query** with tombstones (fresh vs control rebuild):
    - random: 838 → 868 / 935 / **1019** at 10/30/50% deleted, against 815 for the control. That is 1.22× the insert5 count and 1.25× the control.
    - drift: 857 → 1092, against 831 for the control (1.27× and 1.31×).
    - Recall at fixed ef rises slightly at the same time.
  - **What this speaks to:**
    - **IVF, drift:** even with a true distribution shift, recall at fixed nprobe does not drop (+0.002). The skew is real: the max list is 2.2× a rebuild's. So under this drift the IVF cost lands in rows scanned (latency), not recall. The prediction of a ≥ 0.05 drop missed. The cost side needs scanned-per-query counts and the gated p99.
    - **Insert penalty against rebuild:** every gap is ≤ 0.006 in both orders. The +50% recall changes match the controls, so they come from n growing at fixed settings, not from the write path.
    - **HNSW, 50% tombstoned:** recall does not drop. Distances per query rise 1.22–1.31×, under the 1.5× predicted for cycles. Cycles are NOT VERIFIED until the gated runs.
    - **HNSW drift insert5 control is identical by construction:** the drift stream inserts rows in rung order, so incremental build = `Hnsw::build` with the same seed. Only the random order tests the HNSW insert path.
- **Architect decisions (2026-12-02, after the 1,000-query 100K runs):**
  1. **HNSW control order.** Incremental insert is the same code path as build, so an insert-order rebuild is identical by construction (drift matched exactly). The HNSW `control rebuild` therefore inserts the live set in a fixed random shuffle: that isolates the cost of *arrival order* (drift) from the cost of *inserting*, which is zero by design. Say so in the Answer.
  2. IVF-PQ nprobe sweep extends to 256 so the pick isn't at the sweep's edge.
  3. IVF and IVF-PQ lines print `scanned_per_query` (as V-07), so list skew is costed without a clock.
  4. HNSW reports bytes for inserted nodes (`bytes_used`) next to the preallocated total.
- 2026-12-02 (implementer, round 3 after decisions 1–4; plain runs, **not gated**, timing NOT REPRESENTATIVE):
  - **Code:**
    - The HNSW control inserts the live set in a seeded shuffle (`sample_ids(.., 19)`).
    - The IVF-PQ sweep goes to nprobe 256.
    - IVF and IVF-PQ lines print `scanned_per_query`, which includes tombstoned rows. Only IVF-Flat scores dead rows; IVF-PQ skips them before ADC, so its touched count was overstated (fixed in r4 with `scored_per_query`).
    - `Hnsw::bytes_used(inserted)` is printed as `hnsw_bytes_used`.
    - `results/V-15/tests.txt` resaved: no warnings, 28/28 pass.
  - **Runs.** `results/V-15/fresh_100000_q1000_r3_{random,drift}.txt`, pivoted in `results/V-15/recall_100000_q1000_r3.txt`. Peak RSS is 382 / 373 MB.
    - The settings are unchanged; drift IVF-PQ still picks nprobe 128, now inside the sweep.
    - Fresh-index rows are unchanged from the previous run, as expected. Only the controls and the new counters differ.
  - **HNSW, insert order against a shuffled rebuild**, at insert5 (recall, dists per query):
    - drift: 0.980 / 857, against a control of 0.974 / 822 (+0.006, +4%)
    - random: 0.977 / 838, against 0.975 / 826 (+0.002, +1%)
    - Arrival order costs nothing measurable in recall, and drift order is, if anything, slightly better.
  - **HNSW at delete50 against a rebuild:**
    - drift: 0.988 / 1092, against 0.977 / 792 (dists 1.38×)
    - random: 0.984 / 1019, against 0.979 / 802 (1.27×)
  - **IVF scanned per query** (fresh against control):
    - Random, nprobe 16: 5856 against 5625 at insert5 (+4%); 5856 against 4270 at delete50 (1.37×).
    - Drift, nprobe 32: 11982 against 10847 at insert5 (+10%); 11982 against 8181 at delete50 (1.46×). Per probe, drift scans 374 rows and random 366.
    - IVF-PQ under drift: 39898 against a control of 40212 at insert5.
    - So the drift skew (max list 2303 against 1025) costs about 10% more rows scanned. Tombstones cost IVF-Flat more (37–46%), because it still scores dead rows; IVF-PQ only iterates them.
  - **HNSW bytes:** 6.9 MB used at build and 13.9 MB at 100K, against 15.4 MB preallocated. A shuffled rebuild at 75K uses 10.4 MB, so the 13.9 MB held after deletes is the tombstone overhead.
- **Architect decisions (2026-12-02, round 3):**
  - **No purge path.** The `control rebuild` lines already measure what a perfect purge buys (1.27–1.46× less work at 50% deleted). A purge or compaction is earned only if the gated runs show the rebuild itself is too expensive to run periodically; the Answer states the trade as rebuild time vs per-query tax.
  - **Superseded result files stay** (the Work log cites them); each is listed as superseded in the log, and the Answer cites only the current files (now `_r4`, see below) and later gated runs.
- 2026-12-02 (implementer, review fixes, r4; plain runs, **not gated**, timing NOT REPRESENTATIVE):
  - **Superseded:** `fresh_100000_{random,drift}.txt` with `recall_100000.txt`; `fresh_100000_q1000_{random,drift}.txt` with `recall_100000_q1000.txt`; `fresh_100000_q1000_r3_*` with `recall_100000_q1000_r3.txt`. **Current:** `results/V-15/fresh_100000_q1000_r4_{random,drift}.txt` and `results/V-15/recall_100000_q1000_r4.txt`.
  - **Code** (d8a1bee):
    - IVF-PQ lines add `scored_per_query` (live rows ADC-scored); touched = scored + nlist + table entries.
    - Each cell asserts, untimed, that no tombstoned id is returned.
    - PQ insert test covers 5 queries × k ∈ {1, 10, live}.
    - The drift sort is an index sort on cached keys.
    - One `cells()` serves fresh and control. `topk` = `topk_among` over all ids. `Ivf::insert` returns `()`. Details are in `src/NOTES.md`.
    - `tests.txt` resaved: no warnings, 28/28 pass.
  - **r4 against r3:** every recall, scanned and dists value is identical in both orders, so the index sort reproduces the drift order. Peak RSS is 385 MB (random) and 403 MB (drift).
  - **Correction to round 3:**
    - At delete50, IVF-PQ scores 16379 rows (random) and 29539 (drift), against rebuild controls of 16084 and 30072 (1.02× and 0.98×).
    - So IVF-PQ pays almost no scoring tax for tombstones: it only iterates and filters 21663 / 39898 ids.
    - The 1.37–1.46× tombstone tax in rows scored is IVF-Flat's alone.
  - **1M peak RSS estimate: NOT VERIFIED (not run).** The 100K peak, 403 MB, comes from the base, Flat and IVF (≈ 51 MB each), HNSW at 15 MB, and the control's live copy, IVF and HNSW (≈ 120 MB). All of these scale linearly in n, so expect about 4 GB at 1M, plus Vec growth slack in the tails. The drift index sort and its reorder copy add a transient 0.5 GB.
- 2026-12-02 (100K gated, AC, `lowpowermode 0`; `scripts/gated.sh results/V-15 n100000-<order>- /usr/bin/time -l target/release/fresh sift 100000 1000 <order>`):
  - **Random:** 7/8 kept (run5 start marker 1,086 ns).
  - **Drift:** 8/8 passed the marker; the architect excluded 2, so 6 used:
    - run4: AC cut 01:58:06–01:58:19 mid-run (`n100000-drift-power-cut.txt`);
    - run8: the Mac idle-slept at 02:18:08 even though run8's `caffeinate -i` assertion was already held (it started at 02:18:03), and run8 ran in DarkWake windows: 2,614 s wall for 345 s CPU (`n100000-drift-sleep.txt`).
    - With runs 4 and 8 included, query cycles move by at most 1.1%, the drift HNSW step-5 insert by +2.1% (428K → 437K, so the ratio's low end 39× → 40×), Flat step 5 by −11% (NOT REPRESENTATIVE anyway) and the drift IVF-Flat insert5 ratio 1.13× → 1.15× (correctness reviewer). No conclusion changes.
  - `caffeinate -i` did not stop this sleep. `bench.sh` and `gated.sh` now hold `caffeinate -is -w $$` (`-s` prevents system sleep on AC) for the whole script. **NOT VERIFIED** until a batch shows no "Entering Sleep" in `pmset -g log`; check before the 1M run. `bench.sh`'s load wait now reads the 1-minute load (`$1`); it read the 5-minute one before.
  - Max RSS 253–417 MB; peak footprint 383–414 MB.
  - Reps dropped: p_share < 0.99: 322 of 1,470 (random), 150 of 1,260 (drift); below 3.3 GHz (burst tables): 381 and 660, and 10 drift cells have no burst rep. Cycles are used throughout.
  - Tables `table_100000_<order>{,_cycles}.txt`; summaries `summary_100000_<order>.txt` (`scripts/v15-summary.py`: insert medians over runs with p_share ≥ 0.99; cycles per query = cycles/touched × touched).
  - **Insert cells and the ≥ 100 ms rule:** each step is timed once per process. Flat steps take ~2 ms: **NOT REPRESENTATIVE**. IVF-Flat steps take ~33 ms: **architect override**, because 29–35 measurements per order (5 steps × 6–7 processes) fall within −3% to +9% of the median and match the nlist × centroid-distance model, and at 1M a step is about 30× longer (10× the rows, nlist 1000 vs 316). IVF-PQ (~146 ms) and HNSW (≥ 1.2 s) meet the rule.
  - **Cross-check for V-08 (not part of this Answer):** IVF-PQ insert − IVF insert = 38.3–38.7K cycles for encoding one residual, which computes the same 4,096 sub-distances (16 subspaces × 256 codewords, 8 floats each) as one ADC table: 9.36–9.45 cycles each. V-08's m = 16 free fit gave 9.15 (1M) and 8.71 (100K). The difference also holds the residual and code allocation, minus IVF's 512 B append, and encoding keeps the argmin where a table stores all 4,096.
- 2026-12-02 (implementer, phase 2 code; plain runs, **not gated**, timing NOT REPRESENTATIVE):
  - **Code** (eaa6f52; main merged after it, as d020859, with no src changes):
    - `src/bin/buffered.rs`, run as `buffered sift <n> <nq>`. HNSW (M 16, efC 200, ef 40) is built on the first half and takes fresh's random stream (seed 13), at B = 1/2/5/10% of n, nested.
      - `buffered` = the half graph plus a Flat buffer (`Ivf` at nlist 1, as fresh's Flat; its scan breaks ties by id). The two top-k lists are merged exactly with `topk_among`; touched = graph distances + B.
      - `reference` = `g.clone()` with the B rows inserted, timed per step (`insert index=reference`). Clone (`derive(Clone)` on `Hnsw` and `Layer`) is identical by construction and cheaper than a second seeded build. Details are in `src/NOTES.md`.
    - Test `buffered_search_with_full_ef_equals_brute_force_over_the_live_set` (in the binary): ef ≥ n, 5 queries × k ∈ {1, 10, live}.
    - `fresh` prints one `control rebuild build_s` line per control (IVF, IVF-PQ and HNSW wall seconds). It skips Flat when n > 100K (user decision) and prints `flat=-`.
    - `results/V-15/tests.txt`: no warnings; 28 lib tests and 1 buffered test pass.
  - **Buffered smoke run, 100K** (`results/V-15/buffered_100000_q1000_smoke.txt`): 31.6 s wall (21.0 s user), peak RSS 95 MB.
    - recall@10, buffered / reference: B 1K .985 / .984, 2K .986 / .984, 5K .987 / .984, 10K .990 / .983. Buffered is ≥ reference with a gap ≤ 0.007, so "within 0.01" holds at 100K.
    - Cross-checks, the same graphs by construction: the buffered graph's 782.4 distances per query equal fresh's build-phase HNSW cell. The reference at B = 10% (800.1 distances, .9832) equals fresh's random insert1 HNSW cell (`n100000-random-1_run1.txt`).
  - **1M estimates: NOT VERIFIED** (arithmetic, not run; revised in the review round below):
    - `fresh sift 1000000 1000 random` (no Flat, re-rank 160): ≈ 28 min per process, up to ~42 min. Peak RSS ≈ 2.7–3.0 GB.
    - `buffered sift 1000000 1000`: ≈ 5 min per process. Peak RSS ≈ 0.9 GB.
- 2026-12-02 (implementer, rung rules and phase-2 review fixes; untimed checks only):
  - **e333fa5 / e75fae7:** IVF-PQ re-rank 40/160 and buffered ef 40/80 by rung (architect decisions); `tests.txt` resaved.
  - **Review round** (commit "V-15: phase-2 review fixes"):
    - **S1, shared helpers:**
      - `Hnsw::mean_stats` (used by buffered, fresh and `bin/hnsw.rs`);
      - `bench::time_inserts` (fresh and buffered; the same `insert …` format);
      - `data::ground_truth_among` (fresh and buffered);
      - `bench::once` times one-shot costs.
    - **S2:** buffered measures its graph's counters once, before the B loop.
    - **S3:** `bench::mean_recall` and `bench::pick` moved out of fresh, and `measure` now uses `mean_recall`.
      - Buffered picks ef with the same rule on its build half, over `hnsw::EF_SWEEP`. This is the architect's decision, replacing the ef 40/80 rule: one selection rule keeps the B = 10% cross-check against fresh's insert1 cell valid at 1M.
      - fresh writes `let small = n <= 100_000;` once, for the Flat skip and re-rank 40/160.
    - **C1:** the fresh 1M estimate is redone with re-rank 160 (totals above). IVF-PQ reaches 0.9865 at nprobe 64 at 1M (V-08), so its cells take ≈ 120 s instead of ≈ 505 s. V-08's median 1M build, 35.1 s, replaces run1's 41.8 s.
    - **C2:** `control rebuild build_s` lines add `cycles_*` and `p_share_*`.
    - **C3:** `scripts/v15-recall-table.sh` prints `-` for an absent index. It still reproduces `recall_100000_q1000_r4.txt` exactly.
  - **Equivalence check** (untimed; `results/V-15/equivalence_phase2.txt`, from `scripts/v15-equiv-check.sh`):
    - `hnsw sift 10000 100`: hops, dists and recall are identical on all 28 label lines before and after (`equiv_hnsw_10000_{before,after}.txt`).
    - `buffered sift 100000 1000`: picks ef 40 and matches the saved smoke run on all 8 label lines (`buffered_100000_q1000_smoke_r2.txt`; 32.7 s wall, 101 MB peak RSS).
  - `results/V-15/tests.txt` resaved: no warnings; 28 lib tests and 1 buffered test pass.

- 2026-12-03 (top-up and close): `n1000000-random-3_run1` (queue 4, AC throughout, markers 832.7/831.9) is the fifth fresh 1M run; `n1000000-random-2_run1` was excluded (AC lost at 13:00 mid-run). With 5 runs, quoted numbers move ≤ ~1% (HNSW step-1 insert 1.34M → 1.33M; HNSW +50% inserts ratio 1.02× → 1.01×); verdicts unchanged. Held-out drift moved to V-19; SPFresh-style stays unbuilt unless V-19 earns it. **V-15 done.**

## Answer, part 1: 100K (2026-12-02; 1M random and the buffered segment pending; SPFresh-style not built)
**HNSW is the only write-bottlenecked index, and the bottleneck is insert CPU: 39–75× IVF-Flat's cost, ~4–8K inserts/s per core. Inserts and this drift cost no measurable recall. Deletes are the main freshness cost, paid in query cycles until a rebuild: IVF-Flat 1.62–1.71×, HNSW 1.45–1.59×, IVF-PQ 1.06× against a rebuild on the live set.**

Cycles unless marked burst. "Rebuild" = the `control rebuild` line on the same live set (IVF/IVF-PQ retrained, HNSW inserted in a seeded shuffle). Settings were picked for recall ≥ 0.95 at build (IVF nprobe 16 random / 32 drift; IVF-PQ nprobe 64 / 128 + rerank 40; HNSW ef 40), so each index is compared with its own rebuild, not with the others. Each index is one seeded build, so recall is identical across runs: the recall gaps below are single builds, not intervals. Concurrency (several writers or readers) is **NOT VERIFIED** throughout.

**1. Insert cost per vector** (median over runs, steps 1–5):

| index | cycles | burst | prediction (made for 1M) |
|---|---|---|---|
| Flat (NOT REPRESENTATIVE: ~2 ms cells) | 500–1,000 (2,367 in random step 1) | 150–300 ns | < 100 ns: untested (cells too short; Flat is skipped at 1M) |
| IVF-Flat | 10,850–11,330 | 3.2–3.3 µs | model held at 100K: 316 lists × ~35 cycles ≈ 11.1K; 1M pending |
| IVF-PQ | 49,500–49,900 | 14.6–14.7 µs | — |
| HNSW (M 16, efC 200) | random 623K → 839K; drift 659K → 428K | 126–246 µs | 0.5–2 ms at 1M; pending |

- HNSW / IVF-Flat: **55–75× (random), 39–62× (drift)**, at or below the low end of the predicted ~50–200× (1M pending).
- Random-order HNSW inserts get dearer as the graph grows (+35% from 50K to 100K live). Drift-order inserts get cheaper near the end (428K at step 5); consecutive drift rows are similar, so their search paths may stay cached: **NOT VERIFIED** (no per-insert distance count or cache counters).

**2. Inserts and drift: no recall cost, a small query tax** (fresh vs rebuild: cycles ratio · recall fresh/rebuild):

| order, +50% inserts (100K live) | IVF-Flat | IVF-PQ | HNSW |
|---|---|---|---|
| random | 1.12× · .961/.957 | 1.01× · .941/.943 | 1.00× · .978/.976 |
| drift | 1.13× · .992/.992 | 1.01× · .935/.939 | 1.04× · .981/.975 |

- Against build-time recall (the predictions' reference): IVF-Flat random +0.009 (**held**, within 0.01); HNSW −0.006 random, −0.002 drift (**held**). IVF-PQ ends 0.009–0.015 below its 0.95 target at fixed settings, and so does its rebuild.
- **Drift: predicted IVF-Flat recall drop ≥ 0.05, measured +0.002 → missed.** Stale centroids make lists lopsided (largest 2,303 rows vs 1,025 after a rebuild), and that lands as work, not recall. A stronger drift (held-out clusters) is untested.
- **The IVF-Flat tax has a different cause in each order.** Random: +12% cycles for +4% rows, so mostly per-row cost (45.6 vs 42.4 cycles per touched row; inserted rows sit in tails apart from the contiguous lists). Drift: +13% cycles for +10% rows (skew), +3% per row. Why tail rows cost more is **NOT VERIFIED**.

**3. Deletes: the main cost** (half of the first 50K tombstoned, 75K live; fresh vs rebuild):

| order | IVF-Flat | IVF-PQ | HNSW |
|---|---|---|---|
| random | 1.62× · .959/.958 | 1.06× · .946/.948 | 1.45× · .984/.980 |
| drift | 1.71× · .989/.993 | 1.06× · .943/.949 | 1.59× · .989/.978 |

- **IVF-Flat** still scores dead rows: rows touched explain 1.35–1.45×, and cycles per touched row rise from 41–42 to 49–51 (cause **NOT VERIFIED**).
- **IVF-PQ's** tax is small because most of its work, the per-probe tables (94–95% of touched units; about 76–78% of cycles at V-08's fitted unit costs), doesn't shrink in a rebuild; its cost is flat from before to after the deletes (3.13 → 3.14M random, 6.12 → 6.16M drift).
- **HNSW prediction (recall drops; cycles rise ≥ 1.5×): missed.** Recall rises instead (dead nodes still route; whether fewer live competitors also help is **NOT VERIFIED**), and cycles rise 1.27–1.29× over the same index before the deletes. The gap to a rebuild (table; 1.27–1.38× in distances) is what a purge would buy; it also includes the shrink to 75K live rows and the control's shuffled insert order.
- **When a rebuild pays** (arithmetic: 100K single-thread build seconds from `results/V-07/build_100000.txt` (1.49 s, nlist 316) and `results/V-09/n100000-1_run*.txt` (15.4 s median, M 16) at an assumed 3.4 GHz, against the taxes above): IVF-Flat ~5.1G cycles, repaid after ~42K queries (random, 120K tax) or ~20K (drift, 250K); HNSW ~52G, after ~0.66M (random, 79K) or ~0.51M (drift, 102K). **NOT VERIFIED** end to end: no rebuild was timed inside V-15 (added for the 1M run).

## Phase 2 (architect, 2026-12-02, after the 100K Answer; user decision: buffered segment first, then 1M random order only)
- **Buffered segment, HNSW only.** IVF-Flat inserts cost ~3 µs, so there is nothing to hide there. New binary `src/bin/buffered.rs` (`buffered sift <n> <nq>`):
  - build HNSW (M 16, efC 200) on the first half;
  - take the random-order stream; at B = 1, 2, 5 and 10% of n, measure two variants in the same process:
    - **buffered:** HNSW over the first half (ef 40) plus a brute-force scan of the B buffered rows, top-k merged;
    - **reference:** the same B rows inserted into a second copy of the graph, unbuffered;
  - report recall vs exact ground truth on the live set, cycles per query (touched = HNSW distances + B), and the time to insert the B rows (the deferred merge cost per row).
- **`fresh` changes for 1M:**
  - time each control rebuild per index, so the payback claim is measured rather than assumed;
  - skip the Flat index above 100K (user decision: a known linear control; saves ~0.5 GB and minutes per 1M process).
- **1M runs:** `fresh sift 1000000 1000 random` and `buffered sift 1000000 1000`, gated. Drift order is not run at 1M.
- **Prediction refined before any buffered run (arithmetic from part 1, not measured):** HNSW at 100K costs ~199K cycles per query at ef 40. A buffer of B rows at ~36 cycles each adds ~36K (B = 1K, 1.18×), ~72K (2K, 1.36×), ~180K (5K, 1.9×) and ~360K (10K, 2.8×). So B ≈ 1–5% of n stays within 2×, as predicted. Recall should match the reference within 0.01, because the buffer scan is exact.
- **Drift and SPFresh (plan revision 2026-12-02):** after phase 2, a held-out-cluster drift test at 100K replaces the one-point drift: k-means the base, build on clusters A, stream clusters B, and query near B. SPFresh-style rebalancing is built only if that test shows a real recall or cost problem (complexity not yet earned).

- **Architect decisions (2026-12-02, after the phase-2 build):**
  - IVF-PQ re-rank: 40 at n ≤ 100K (as measured) and 160 at 1M, where 40 caps recall at 0.882 (V-08's 1M table) and the pick would miss its target.
  - `buffered` ef: 40 at n ≤ 100K and 80 at 1M, the smallest ef reaching recall ≥ 0.95 with M 16 at each rung (V-09), matching fresh's 100K pick.
  - Run order: `buffered` 100K gated → `buffered` 1M gated → `fresh … random` 1M with `bench.sh … 5` (plus a top-up for marker failures, as V-09 did), ~3–4.5 h. The power log is checked after the first batch to verify `caffeinate -is`.
- 2026-12-02 (timing queue 16:41–19:59, AC, `lowpowermode 0`; `results/V-15/queue-power-sleep.txt`):
  - **Buffered 100K** (`scripts/gated.sh results/V-15 buffered100000- …`): 8/8 kept. **Buffered 1M**: 6/8 kept (run3 start marker 947 ns, run4 end marker 935 ns).
  - **Fresh 1M random** (`scripts/bench.sh results/V-15 n1000000-random-1 5 …`): runs 1–4 kept; run5 excluded (AC lost at 19:39:28 mid-run; end marker 1,464 ns). **One top-up run is due on AC** before the 1M numbers are final.
  - No "Entering Sleep" in the power log for the whole queue, so `caffeinate -is` held (the earlier NOT VERIFIED is resolved for this batch).
  - Fresh 1M: max RSS 1.3–2.2 GB, peak footprint 3.00–3.05 GB (max RSS undercounts under memory pressure; the estimate was 2.7–3.0 GB). Tables: `table_1000000_random{,_cycles}.txt`, `summary_1000000_random.txt` (now with rebuild medians), `table_buffered_{100000,1000000}_cycles.txt`.

## Answer, part 2: 1M (random order) and the buffered segment (2026-12-02; fresh 1M final on 5 runs, 2026-12-03)
**At 1M the 100K picture holds, sharper on deletes and rebuild cost: HNSW inserts cost 0.40–0.43 ms (39–43× IVF-Flat), inserts still cost no recall, and with half the original rows deleted the tax against a rebuild is IVF-Flat 1.65×, HNSW 1.35×, IVF-PQ 1.16×. A rebuild repays itself after ~67K queries for IVF-Flat but ~4.6M for HNSW. A flat buffer hides HNSW's insert latency at ~35 cycles per buffered row per query, which doubles the query at ~16K buffered rows.**

Cycles; settings picked at build for recall ≥ 0.95 (IVF nprobe 32; IVF-PQ nprobe 32 + rerank 160; HNSW ef 80). Recall is one seeded build per index.

**Inserts (1M, steps 1–5, median over runs):** IVF-Flat 33.2–34.5K cycles (9.8–10.2 µs burst): **prediction ~11 µs held**. IVF-PQ 76K (22.4–22.5 µs). HNSW 1.33M → 1.44M (397–425 µs): **prediction 0.5–2 ms missed low**, and HNSW / IVF-Flat is **39–43×, against ~50–200× predicted (missed)**. From 100K to 1M, HNSW's insert cost grew 1.7–2.1× step by step (~1.9× at the middle step) while IVF-Flat's grew 3× with nlist (316 → 1,000).

**Fresh vs rebuild (cycles ratio · recall fresh/rebuild):**

| phase | IVF-Flat | IVF-PQ | HNSW |
|---|---|---|---|
| +50% inserts (1M live) | 1.12× · .977/.974 | 1.01× · .971/.967 | 1.01× · .976/.973 |
| half of the first 500K deleted (750K live) | 1.65× · .973/.974 | 1.16× · .967/.970 | 1.35× · .981/.979 |

- Against build-time recall: IVF-Flat +0.007 and HNSW −0.008 after the inserts (**both held**, within 0.01).
- **HNSW tombstone prediction missed again:** recall rises (.976 → .981), and cycles rise 1.29× over the index before the deletes (against a rebuild: table).
- **Rebuild cost, measured in cycles** (median of 5; `summary_1000000_random.txt`): at 750K live, IVF-Flat 51G, IVF-PQ 86G, HNSW 928G. Against the delete-phase taxes (760K, 344K, 202K cycles per query), a rebuild repays itself after **~67K queries (IVF-Flat), ~250K (IVF-PQ) and ~4.6M (HNSW)**. HNSW is the index that should live with tombstones longest.

**Buffered segment (HNSW, random order; buffered vs the same rows inserted into a graph copy):**

| rung | B (share of n) | cycles ratio | recall buffered/reference |
|---|---|---|---|
| 100K (ef 40) | 1K / 2K / 5K / 10K (1–10%) | 1.31 / 1.55 / 2.26 / 3.22× | .985–.990 / .983–.984 |
| 1M (ef 80) | 10K / 20K / 50K / 100K (1–10%) | 1.57 / 2.24 / 4.15 / 7.45× | .985–.989 / .981–.983 |

- Each buffered row costs **31–44 cycles per query** (streamed-row price, as predicted at ~36). Recall never drops: the buffer scan is exact.
- **Prediction "B ≈ 1–5% of n stays within 2×": held at 1% on both rungs and at 2% at 100K; missed at 5% on both rungs and at 2% at 1M.** The budget is set by the graph's query cost (~150K cycles at 100K, ~546K at 1M), not by n: a buffer doubles the query at ~4K rows at 100K (~4% of n) and ~16K at 1M (~1.6% of n).
- **What buffering buys:** an insert is acknowledged after a flat append instead of a 0.40–0.43 ms graph insert at 1M (1.34–1.44M cycles, `fresh`); the graph insert still happens at merge time, so total write work is unchanged. It hides latency, not throughput. (The buffered binary's reference inserts agree: per-B medians 1.36–1.41M cycles over its 6 kept runs.)

