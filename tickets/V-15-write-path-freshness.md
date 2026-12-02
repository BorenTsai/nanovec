# V-15: write path and freshness across indexes (exploration)
Status: in-progress | Milestone: M2 (exploration) | Depends on: V-07, V-08, V-09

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
  - **Inserts.** `Ivf::insert` adds per-list append tails. `IvfPq::insert` encodes into `tail_codes`. Flat is `Ivf` at nlist = 1. HNSW is refactored into `new` + `insert` with `build` = `new` + insert 0..n, so incremental inserts use the build path.
  - **Tombstones.** Each index gets `search_with(.., keep)`, and `search` calls it with `|_| true`. `data::topk_among` gives the live-set ground truth.
  - **Tests.** `ivf::inserts_and_tombstones_match_brute_force_over_the_live_set`, `hnsw::inserts_after_build_and_tombstones_match_brute_force_over_the_live_set` (with a reachability check), and `pq::inserted_codes_are_found_and_tombstones_never_returned`.
  - **Binary.** `src/bin/fresh.rs`, run as `fresh sift <n> <nq> <random|drift>`:
    - Build on the first 50%: Flat, IVF (nlist = √n), IVF-PQ (m = 16, rerank 40), HNSW (M = 16, efC 200).
    - Pick the smallest nprobe / ef reaching recall 0.95 on the build-time live set.
    - Stream the second half in 5 × 10% steps, in random or drift order (sorted by distance to the point [1000]^d). Then tombstone 10/30/50% of the initial rows.
    - Each step prints `insert` lines (ns/cycles per insert and p_share, one-shot per step, not 5 reps) and `bytes` lines, then runs the 4 query cells against live ground truth (per-query ns/cycles).
  - **Note for timing.** `Ivf::search` and `IvfPq::search` now route through `search_with`, with tails and a keep filter. Rebuilding changes the code the V-07/V-08 binaries measure, so build only after V-08 timing ends.
- 2026-12-01 (implementer, on battery, untimed): phase-1 code builds. Fixes: `fresh.rs` `alive` closure returned a borrow of its argument (lifetime error), now a fn; three test closures use `is_multiple_of` for clippy. `cargo build --release` and `cargo clippy --all-targets` have no warnings, and `cargo test --release` passes 28/28, including the three V-15 tests. These cover acceptance test 1 (IVF and IVF-PQ at nprobe = nlist with full re-rank, HNSW at ef = n, all equal `topk_among` over the live set). Outputs were not saved; rerun them before the ticket closes. Paused at the architect's request for V-09's 1M timed run. Still to do: list skew output in `fresh.rs`, the rebuild check against main, and the 100K recall-only runs.
- **Architect decisions (2026-12-01, while V-09 1M timing runs):**
  - Recall-only runs keep `run_config_approx`'s timed reps: no new no-timing path in shared bench code. On battery their timing is labelled NOT REPRESENTATIVE; on AC the same runs become the gated evidence.
  - `pick` must not fall back silently. If no setting reaches recall 0.95, the label says so (e.g. `target_missed`), and the Answer reports the fixed setting actually used.
  - Rebuild check: proceed as planned (main built in a separate `--target-dir`); identical ids are the acceptance bar, including the chunked `Ivf::search`.
  - Re-run and save test and clippy output (`results/V-15/tests.txt`) before the ticket closes.
- 2026-12-02 (implementer, on AC, plain runs that are **not** gated; all timing NOT REPRESENTATIVE):
  - Merged main (2072e45). `pick` now labels a miss as `<setting>_target_missed`. `fresh` prints a `lists` line with min/median/max list lengths for IVF and IVF-PQ. `results/V-15/tests.txt`: build and clippy have no warnings, and tests pass 28/28 at 46b1caa.
  - **Rebuild check PASS.** `results/V-15/rebuild_check.txt`, from `scripts/v15-rebuild-check.sh`. That script builds `scripts/v15_rebuild_ids.rs` (the binaries print recall only, not ids) in scratch clones of main 2072e45 and v15-wip. SIFT 10K, 100 queries, 23 configs (IVF nlist 25/100/400 × 3 nprobe; IVF-PQ m 8/16 × 4 nprobe/re-rank; HNSW M 8/16 × ef 10/80/640): all 2,300 id lists are byte-identical, the chunked `Ivf::search` included.
  - **100K runs.** `results/V-15/fresh_100000_{random,drift}.txt`; recall pivot in `results/V-15/recall_100000.txt`. Peak RSS is 237 MB (random) and 206 MB (drift). The fixed settings all reached 0.95, with no `target_missed`: IVF nprobe 16, IVF-PQ nprobe 16 re-rank 40, HNSW ef 20.
    | order | build 50K | +50% (100K) | delete 50% (75K) |
    |---|---|---|---|
    | random: ivf / ivfpq / hnsw | 0.979 / 0.950 / 0.956 | 0.981 / 0.935 / 0.940 | 0.979 / 0.935 / 0.956 |
    | drift: ivf / ivfpq / hnsw | same | 0.981 / 0.935 / 0.946 | 0.979 / 0.935 / 0.958 |

    Flat is 1.000 throughout.
  - **List skew** (min/median/max): 3/153/449 at build, 7/293/1262 at 100K in both orders, since it's the same final set. Under drift the max stays 449 through +10%, then reaches 509, 636, 983 and 1262. Random goes 626, 802, 941, 1104, 1262.
  - **Bytes.** IVF goes from 26.0 MB to 51.8 MB, IVF-PQ from 1.30 MB to 2.30 MB. HNSW stays at 15.4 MB, because `new(n)` allocates every node up front. Tombstones free nothing.
  - **What the recall data already says** (100 queries, so a gap of about 0.01 is within noise):
    - IVF random: within 0.01. Consistent with the prediction.
    - IVF drift: no drop at all (0.979 → 0.981), against a predicted drop of ≥ 0.05. This matches the listed failure mode: this drift stream doesn't move IVF recall, though the lists do skew mid-stream.
    - HNSW +50%: −0.016 (random) and −0.010 (drift) at a fixed ef = 20, at or just past the 0.01 bound. The confound is that n doubled at a fixed ef. For comparison, V-09's full 100K build reaches 0.926 at M = 16, ef = 20 (`results/V-09/n100000-1_run1.txt`, but with 1,000 queries).
    - HNSW 50% tombstoned: recall at fixed ef doesn't drop (0.940 → 0.956), so the recall half of that prediction missed at 100K. The query-cycles half needs gated runs.
    - IVF-PQ drifts −0.015 under inserts in both orders.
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
    - IVF and IVF-PQ lines print `scanned_per_query`. It includes tombstoned rows, which are still scored.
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
    - So the drift skew (max list 2303 against 1025) costs about 10% more rows scanned. Tombstones cost more (37–46%), because dead rows are still scored.
  - **HNSW bytes:** 6.9 MB used at build and 13.9 MB at 100K, against 15.4 MB preallocated. A shuffled rebuild at 75K uses 10.4 MB, so the 13.9 MB held after deletes is the tombstone overhead.
- **Architect decisions (2026-12-02, round 3):**
  - **No purge path.** The `control rebuild` lines already measure what a perfect purge buys (1.27–1.46× less work at 50% deleted). A purge or compaction is earned only if the gated runs show the rebuild itself is too expensive to run periodically; the Answer states the trade as rebuild time vs per-query tax.
  - **Superseded result files stay** (the Work log cites them); each is listed as superseded in the log, and the Answer cites only the `_r3` files and later gated runs.
