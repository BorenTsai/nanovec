# V-11: fairness and generality: reference HNSW, the IVF sweep edge, GloVe and high dimension
Status: done | Milestone: M2 | Depends on: V-07, V-08, V-09

## Question
Before "HNSW does 1.7–1.8× less work than IVF-Flat" (V-09) goes further: are our implementations fair rather than strawmen, did V-07's sweep cut IVF short, and does the ranking hold on a harder distribution and at modern embedding dimensions?

## Refined
- **Reference check.** One established HNSW library (candidates: `hnsw_rs`, `usearch`) in a throwaway crate under `refcheck/`, so nanovec stays dependency-free. Same SIFT1M data, M and efConstruction matched; compare recall against distances per query and against QPS. Curve shape and rough position only; never a building block.
- **IVF sweep edge.** V-07's best 1M cells sat at nlist 4000 and the nprobe cap of 128. Extend at 1M to nlist 8000 and 16000, nprobe up to 512, reported as V-07 does.
- **Datasets.** GloVe-100 (angular: the `dot` kernels on normalized vectors; download through `scripts/`, sha256 recorded) at 100K and 1.18M, and one high-dimensional set at 100K (candidate: GIST-960 from ANN-benchmarks; download size recorded before use; the user manages disk). Ground truth through `gt` with the tie-aware check.
- Pareto curves come from the existing V-07/V-08/V-09 sweeps plus these runs; no separate sweep (plan revision, 2026-12-02).

## Hypotheses (architect, before any code)
- Our HNSW needs at most ~1.5× the reference's distances at equal recall (no basis for a tighter bound; the keepPruned deviation can move it either way).
- A larger nlist narrows HNSW's lead at 1M: centroid distances are 10–30% of IVF's work at nlist 4000.
- At d = 960 a random row costs relatively less against a streamed one (V-14: 17× at d = 128, 6× at d = 768), so HNSW's lead grows.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [ ] Reference library within a stated factor of our HNSW at equal recall, or the gap explained
- [ ] IVF extension table, and curves for both new datasets, in `results/V-11/`; disk use recorded
- [ ] Answer: the "data fits in RAM" rows of the map for the new datasets, and whether V-09's ranking survives

## Work log
- 2026-12-03 (implementer; worktree `nanovec-v11`, branch `v11-wip` from 25fb15a; round 1 = reference check, IVF edge code + estimate, GloVe-100 at 10K/100K; GIST-960 held by the user). A V-15 gated run held the queue from 12:56, so every build, download and run used `taskpolicy -b`. **Nothing here is timed or gated:** every ns, cycles, QPS and build_s in these files is NOT REPRESENTATIVE (E-cores, contended); recall, distance counts, scanned rows, list sizes and bytes are the evidence.
  - **New dependency (refcheck/ only):** `usearch = "=2.26.6"`, default features off: the reference HNSW for the fairness check. nanovec's own `Cargo.toml` and `Cargo.lock` are unchanged; `refcheck/` is its own workspace and depends on nanovec by path (loader, tie-aware recall, `EF_SWEEP`, `l2sq_neon`).
  - **Why usearch, not hnsw_rs.** Both build cleanly with no warnings (`results/V-11/refcheck_build.txt`: usearch 21 crates, 65 MB target; hnsw_rs 0.3.5 72 crates, 164 MB). The choice is algorithm fidelity, read from the sources (design guidance, not evidence):
    - usearch (`include/usearch/index.hpp`) is hnswlib's algorithm. A new node keeps M neighbours by the heuristic (`refine_(…, config_.connectivity, …)`). An overflowing neighbour list is re-refined to 2M on layer 0 and M above. Upper layers are walked greedily to a local minimum, and the beam is max(ef, k). So keepPruned is the only difference from ours.
    - hnsw_rs differs in three more ways: a new node links 2M neighbours on layer 0, overflowing lists are truncated by distance (`reverse_update_neighborhood_simple`), and search takes one step per upper layer (`search_filter`). It also asserts non-negative distances, which rules out −dot for GloVe.
  - **Reference check** (`refcheck/src/main.rs`, run from nanovec's root as `refcheck/target/release/refcheck <n> 1000`):
    - Method: rows 0..n inserted in order on one thread; M ∈ {16, 32}, efConstruction 200, f32 storage. The distance is a custom usearch metric, `l2sq_neon` plus an atomic call counter. ef follows V-09's `EF_SWEEP`; recall@10 is nanovec's tie-aware `mean_recall` on the same `gt_<n>` files. dists_per_query = metric calls during the recall pass / nq. No QPS: nothing is timed this round, and the counting callback slows usearch anyway.
    - Counter check, 10K: ef = n gives recall 1.0 with 10,051 / 10,055 distances (M 16 / 32; V-09's own control 10,059–10,098), so every distance usearch computes is counted.
    - Result (`refcheck_compare.txt`, log-interpolated between adjacent ef cells): **ours/usearch distances at equal recall = 1.00–1.11×** wherever both curves bracket the threshold:

      | n, M | recall 0.90 | 0.95 | 0.99 |
      |---|---|---|---|
      | 10K, 16 | ours ≤ 289 (ef 10 already 0.919), usearch 256 | 1.09 | 1.09 |
      | 10K, 32 | bound (ours ef 10 = 0.966) | bound | 1.04 |
      | 100K, 16 | 1.07 | 1.03 | 1.02 |
      | 100K, 32 | bound (ours ef 10 = 0.911) | 1.11 | 1.00 |

    - **Shape:** the same curve, with usearch slightly to the left. Per ef, usearch gives lower recall at small ef (100K M 32, ef 10: 0.840 vs our 0.911) for fewer distances (391 vs 607). Its graph is sparser: 2.06M of 3.31M edge slots at M 16 and 2.59M of 6.51M at M 32 (`build` lines; all layers), where our keepPruned fill tops every new node up to M. Our edge count wasn't measured, so **NOT VERIFIED** that the fill explains the per-ef gap.
    - The hypothesis (at most ~1.5×) holds at 10K and 100K. Peak RSS: 21 MB at 10K, 143 MB at 100K.
  - **IVF sweep edge** (`ivf sift|glove <n> <nq> edge`): the same two controls, then nlist 8√n and 16√n with nprobe 1, 2, …, 512 (capped at nlist). At 1M that is nlist 8000 and 16000.
    - The default grid and output are unchanged. The new binary and a 25fb15a build give identical labels, recall, scanned, list sizes and bytes on all 28 lines of `ivf sift 10000 1000`, timing fields stripped (`ivf_default_unchanged.txt`).
    - **Smoke runs, 10K and 100K** (`smoke_ivf_edge_sift_{10000,100000}.txt`): 2 builds and 20 cells each, and recall rises monotonically with nprobe in both nlists. At 100K, nlist 2530 / 5060 have lists of 1–175 / 1–87 rows (median 37 / 18). Peak RSS at 100K is 246 MB.
    - **Clock-free comparison** (`edge_touched.txt`): the fewest vectors touched per query (scanned + nlist) per recall threshold, from V-07's grid plus the edge.
      - At 100K the edge improves IVF's ≥ 0.99 cell: 8,326 touched (nlist 2530, nprobe 128, recall 0.9948) against V-07's 11,292 (nlist 316, nprobe 32). It also improves ≥ 0.90 slightly (4,056 vs 4,207). ≥ 0.95 stays at V-07's 4,207.
      - HNSW's lead in touched vectors at 100K therefore goes from 8.5 / 5.2 / 8.6× to 8.2 / 5.2 / 6.3× (V-09's run 1, the same method).
      - That fits the "larger nlist narrows the lead" hypothesis, but only in touched vectors and only at 100K. V-07 found small lists cost up to ~27% more cycles per touched vector, and nothing here is timed, so **NOT VERIFIED** in cycles or at 1M.
      - At 10K the edge helps slightly at ≥ 0.95 (1,335 touched at nlist 800, nprobe 32, vs V-07's 1,355; IVF/HNSW 3.4× → 3.3×) and at ≥ 0.99 (1,823 vs 1,895; 3.1× → 3.0×). ≥ 0.90 stays at V-07's 894.
    - **1M estimate, NOT VERIFIED** (`estimate_1M_edge.txt`): one `ivf sift 1000000 1000 edge` process takes **49–64 min**. The builds take 45–60 min, k-means at nlist 16000 alone 35–47 min (sample = n, 1.76·10¹¹ distances at V-07's 12.0–16.0 ns per build distance). The cells take ~1 min and the controls ~2.6 min. Five gated processes ≈ 4.1–5.3 h.
    - Peak RSS ≈ 2.1 GB, NOT VERIFIED: base + V-07's nlist = 1 control copy (alive all run) + a 512 MB sample + the reordered copy. The same sum gives 1.68 GB for V-07's nlist 4000, where 1.20–1.57 GB was measured. Fine for 16 GB.
  - **GloVe-100** (`results/V-11/glove_download.txt`, `gt_glove.txt`):
    - Download: `scripts/get-glove.sh`, from http://ann-benchmarks.com/glove-100-angular.hdf5. 485,413,888 bytes, sha256 544af1d5e84e112cd4749571dcfd8ca109818a572f850af75a3a09e093a953c4, converted by the generalized `scripts/hdf5-to-vecs.py` (now takes the set name; `get-sift.sh` passes `sift`). The script ran end to end on the downloaded file, and the HDF5 is deleted. 1,183,514 × 100 base, 10,000 queries, no zero rows.
    - **Disk: `data/glove` = 482 MB** (+1.2 MB of ground truth). Free space went from 19 to 18 GiB.
    - Metric (`src/NOTES.md`, "Datasets and metrics"): rows are normalized on load (`data::normalize`, f64 norm). The kernel is `neg_dot_neon` = −dot. One kernel per set (`Rung::kernel`) serves search, `gt` and tie-aware recall, so a flat scan reproduces the ground truth bit for bit on float data.
    - SIFT moved from `l2sq_auto` to `l2sq_neon` for ground truth and recall. Both are exact on its integers, and the rebuilt `gt_10000`/`gt_100000` are byte-identical (`gt_sift_unchanged.txt`).
    - **Ground truth:** `gt glove 10000 / 100000 / 1183514`, checked by `gt glove check` against ann-benchmarks' neighbours over the full set (see the review-fix entry below). Peak RSS 492 MB for the full set.
    - Tests: 30/30 pass, including `normalized_rows_rank_by_angle_under_the_negated_dot`. Build and clippy (all targets) are clean, and refcheck's clippy is clean (`tests.txt`).
    - **Smoke runs**, one at a time (`smoke_{ivf,hnsw}_glove_{10000,100000}.txt`; `ivf glove <n> 1000` and `hnsw glove <n> 1000`):
      - Every exact control holds on float data. The flat and nlist = 1 cells give recall 1.000000 (`run_config` asserts it), and HNSW at ef = n (10K) gives 1.000000 for M 8 / 16 / 32 with 10,052–10,102 distances.
      - Peak RSS at 100K: IVF 128 MB, HNSW 71 MB.
    - **GloVe is much harder than SIFT for both indexes.** At 100K and recall 0.99, IVF touches 56,961 vectors (nlist 316, nprobe 128: 57% of the base) and HNSW 17,529 (M 32, ef 640). On SIFT the same figures are 11,292 and 1,317.
    - **The ranking holds in touched vectors, by a smaller margin** (`glove_touched.txt`: fewest touched per query reaching each recall, against V-07/V-09 run 1 by the same method). HNSW touches 1.8 / 1.8 / 1.9× fewer than IVF at recall 0.90 / 0.95 / 0.99 at 10K (SIFT 3.4 / 3.4 / 3.1×), and 6.3 / 6.0 / 3.2× fewer at 100K (SIFT 8.5 / 5.2 / 8.6×). Cycles per touched vector were not measured (nothing timed), so **NOT VERIFIED** in cycles.
    - **Both sweeps hit their edges on GloVe at 100K.**
      - IVF nlist 1265 tops out at 0.9416 at the nprobe cap of 128, and its build left one empty list (`list_min=0`).
      - HNSW reaches 0.99 only at ef 640, the top of `EF_SWEEP` (M 32: 0.9899 at ef 320, 0.9981 at 640). M 8 never gets past 0.934.
    - **IVF partition on GloVe** (`glove_kmeans_partition.txt`, a one-off scratch program embedded in the file). k-means by −dot (what `ivf glove` does) gives skewed lists: 18–4,478 rows at 100K nlist 316, against 12–915 for plain L2 Lloyd's on the same unit rows. Per scanned row, recall is about the same:
      - At 100K, −dot gives 0.8646 at 10,955 scanned; L2 gives 0.7938 at 5,609 and 0.9363 at 20,810, which log-interpolates to ~0.866 at 10,955.
      - At 10K, −dot gives 0.8919 at 2,722 against an interpolated ~0.878 for L2.
      - So the −dot partition doesn't handicap IVF in work, but its skew may hurt p99. Spherical k-means wasn't tried.
  - **For the architect:**
    - **1M edge plan.** One gated process takes ~49–64 min, ~4.1–5.3 h for five (NOT VERIFIED), almost all of it k-means at nlist 16000. A smaller sample at 16000 (say 32·nlist) would roughly halve that, but it breaks V-07's 64·nlist rule. Freeing the nlist = 1 control copy after its cell would save 0.5 GB of RSS. Both are untouched here.
    - **GloVe sweep edges.** At 100K, IVF nlist 1265 is cut off by the nprobe cap (0.9416 at 128), and HNSW needs the last ef (640) for 0.99. Bracketing 0.99 needs nprobe to 512 on the default nlists and ef 1280 on GloVe. Neither is in this round's code.
    - **Spherical k-means** for angular IVF: not implemented. The −dot partition matches L2 Lloyd's in recall per scanned row but is ~5× more skewed.
    - **Shared-code change.** `Rung` gains `kernel`, and `recall_at_k` / `ground_truth` take a kernel. SIFT output is unchanged: the default `ivf` diff and the rebuilt gt files are identical. V-10/V-17/V-19 branches that call these functions need a one-argument merge fix.
    - Not done this round: the GloVe 1.18M rung (peak RSS ~1.5 GB for `ivf glove` by the V-07 sum: base, control copy and reordered copy at 473 MB each plus a 111 MB sample at nlist 4352; NOT VERIFIED), a usearch QPS comparison (it needs a gated run without the counting metric), and `tickets/LOG.md` lines (left to the architect, to avoid merge conflicts).
- **Architect decisions (2026-12-03):**
  1. **1M edge:** nlist 8000 only, with nprobe up to 512. nlist 16000 runs only if 8000 beats 4000 at recall ≥ 0.95 by a clear margin; that is a later decision. `ivf … edge` at n ≥ 1M skips 16√n (one rule in `bin/ivf.rs`).
  2. **GloVe sweeps:** IVF uses `edge` (nprobe up to 512), and `hnsw … edge` adds ef 1280, so V-09's default output stays byte-identical.
  3. **Spherical k-means: not now.** Recorded observation: the −dot partition gives about the same recall per scanned row as L2 Lloyd's, but its lists are ~5× more skewed (max 4,478 vs 915 rows at 100K, nlist 316; `glove_kmeans_partition.txt`).
  4. **Merge order:** V-11 merges last and adapts to V-10/V-16/V-17/V-19.
  5. **GloVe 1.18M** comes after the 100K gated runs.
- 2026-12-03 (implementer, after the decisions; `taskpolicy -b` throughout, smoke runs one at a time):
  - **Code:** `ivf … edge` runs nlist 8√n alone at n ≥ 1M. `hnsw sift|glove <n> <nq> edge` appends ef 1280 to `EF_SWEEP` before the 10K ef = n control. NOTES are updated.
  - **V-09 default unchanged:** the untimed `hnsw sift 10000 1000` from this code and from a 25fb15a build are compared with timing fields stripped (`hnsw_default_unchanged.txt`). The `edge` run adds exactly the ef 1280 lines (`smoke_hnsw_edge_sift_10000.txt`).
  - **1M edge estimate, nlist 8000 only, NOT VERIFIED** (from the per-nlist lines of `estimate_1M_edge.txt`):
    - Build 587–784 s, plus ~0.5 min of cells, 2.6 min of controls and 0.5 min fixed, so ~13–17 min per process and ~1.1–1.4 h for five.
    - Peak RSS ≈ 1.8 GB by the V-07 sum (base, nlist = 1 control copy and reordered copy at 512 MB each, plus a 262 MB sample). At 100K the edge run measured 246 MB against a ~205 MB sum.
  - **Not covered by `edge`:** GloVe IVF's default nlists keep the nprobe cap of 128. nlist 1265 stopped at 0.9416, and only nlist 316 / 79 reach 0.99. So the GloVe IVF gated set includes the default grid as well as `edge`.
  - **Gated commands** (from the worktree root, after `cargo build --release` at aa4ba38 or later; refcheck needs no timing):
    - `scripts/bench.sh results/V-11 sift-ivf-edge-n100000 8 /usr/bin/time -l target/release/ivf sift 100000 1000 edge`
    - `scripts/bench.sh results/V-11 sift-ivf-edge-n1000000 5 /usr/bin/time -l target/release/ivf sift 1000000 1000 edge`
    - `scripts/bench.sh results/V-11 glove-ivf-edge-n100000 8 /usr/bin/time -l target/release/ivf glove 100000 1000 edge`
    - `scripts/bench.sh results/V-11 glove-ivf-n100000 8 /usr/bin/time -l target/release/ivf glove 100000 1000` (default nlists 79/316/1265; approved by the architect 2026-12-03 as the fifth timed run)
    - `scripts/bench.sh results/V-11 glove-hnsw-edge-n100000 8 /usr/bin/time -l target/release/hnsw glove 100000 1000 edge`
- 2026-12-03 (implementer, review fixes; `taskpolicy -b`):
  - **10K edge sentence** corrected above: the edge also helps slightly at ≥ 0.95.
  - **GloVe ground truth.** The evidence is `positions_with_different_distance=2/100000`: our full-set top-100 has the same −dot distance as ann-benchmarks' list at 99,998 of the 100,000 (query, rank) positions.
    - `gt … check` now also reports the reverse direction (found = ann-benchmarks' list, truth = ours). Tie-aware recall@1/10/100 is 1.000000 / 0.999900 / 1.000000; forward it is 1.0 at all three (`gt_glove_reverse.txt`).
    - The 0.9999 is one id in 10,000: an ann-benchmarks top-10 entry whose f32 −dot is just above our 10th distance, a near-tie rounded apart.
  - **`glove` scope.** `bench::start` now rejects `glove` with "glove (angular, -dot) runs only in ivf and hnsw; this binary searches with L2". Only `ivf` and `hnsw` call `bench::start_any`, which accepts it.
    - `pq`, `fresh`, `buffered`, `engines` and `access` each exit with that message, and `ivf`/`hnsw glove 10000 10` still run (exact controls at recall 1.0; `glove_scope.txt`).
  - **Logs.** `tests.txt` is resaved at the new HEAD, and `smoke_ivf_default_sift_10000_25fb15a.txt` now starts with its command and a NOT REPRESENTATIVE header. The identity diff in `ivf_default_unchanged.txt` still holds.
- 2026-12-03 (architect; timing queue 6, AC throughout, quiet machine, one `bench.sh` run per call from this worktree's build at 2d9992a): SIFT `ivf … edge` 100K ×8 and 1M ×5; GloVe `ivf … edge`, `ivf` (default grid) and `hnsw … edge` at 100K ×8 each. All kept. Tables: `results/V-11/table_<set>_cycles.txt`; speedups: `results/V-11/speedup.txt` (main's `v07-speedup.py`).

## Answer (2026-12-03, revised after review; GloVe at 100K only; high-dimensional set on hold by user decision)
**Our implementations are fair, V-07's IVF configuration was not cut short, and on GloVe-100 at 100K HNSW's SIFT lead disappears: IVF-Flat matches or slightly beats it at every recall target (by 7%, 1% and 17% at 0.90 / 0.95 / 0.99).**

- **Reference check (fairness):** our HNSW computes 1.00–1.11× usearch's distances at equal recall, at 10K and 100K, M 16 and 32 (`refcheck_compare.txt`; usearch follows hnswlib; QPS not compared). Hypothesis (≤ 1.5×): **held**.
- **IVF sweep edge (SIFT):** no gain at either rung (best cell per threshold, speedup over Flat):

  | n | recall | V-07 best | edge best |
  |---|---|---|---|
  | 100K | ≥ 0.99 | 8.4× (nlist 316) | 8.2× (nlist 2,530) |
  | 1M | ≥ 0.90 / 0.95 / 0.99 | 61.8 / 35.7 / 20.1× (nlist 4,000) | 43.6 / 27.0 / 15.6× (nlist 8,000) |

  At 100K the extra lists touch fewer vectors but cost more per touched vector (short lists). At 1M nlist 8,000 touches *more* vectors (8,000 centroid distances per query: 17,345 / 26,254 / 43,537 against 13,368 / 22,314 / 39,630) and costs more per vector (47.6 against 43.8 cycles at ≥ 0.90). Hypothesis ("a larger nlist narrows HNSW's lead"): **missed**; nlist 16,000 is not earned.
- **GloVe-100 at 100K** (angular: both sides use −dot on normalized rows; the same Flat scan, 2.84M cycles per query). Cheapest cycles per query at each threshold, log-interpolated within each sweep (`glove_interpolated.txt`; the doubling grid alone overstates gaps):

  | recall | IVF-Flat | HNSW (M 32) |
  |---|---|---|
  | 0.90 | 0.464M | 0.500M |
  | 0.95 | 0.869M | 0.881M |
  | 0.99 | 1.764M (upper bound: nlist 1,265 stops at its nprobe cap) | 2.119M |

  - **Why, in the model's terms (it explains, not predicts):** near recall 0.99 (HNSW ef 320, recall 0.9899) the graph computes 10,113 distances at 208 cycles each against IVF-Flat's 56,961 touched vectors at 31.6 cycles: 5.6× fewer distances at 6.6× the price. On SIFT at 100K the graph computed 4.9–8.6× fewer at 4.0–5.7× the price (V-09), and at 1M 12–14× fewer at 6.9–7.6×.
  - Post-hoc observation (not a pre-run hypothesis): recall 0.99 needs ef 320–640 on GloVe against ef 40 on SIFT at 100K.
  - Only 100K is measured; on SIFT the graph's lead grew with n, so GloVe at 1.18M may differ: **NOT VERIFIED** until that run.
- **For the map (at 100K):** whether a graph beats a partitioned scan depends on the data, through both its distance-count advantage and its per-distance price (GloVe's price ratio, 6.6–7.0×, is above SIFT 100K's 4.0–5.7×; d = 100 vs 128). Measure both on a sample of the real data before choosing.
- 2026-12-03 (architect, after the one-round review): FAIL on two claims fixed above: "HNSW costs more than a Flat scan at ≥ 0.99" was a grid artifact (ef 320 reaches 0.9899 at 2.10M, 1.35× cheaper than Flat; interpolation in `glove_interpolated.txt`), and the 1M edge explanation (nlist 8,000 touches more vectors, not fewer). Nits applied: "explains" not "predicts", map line scoped to 100K, the price-ratio reason, the post-hoc label, SIFT 100K as the comparison, IVF ≥ 0.99 as an upper bound. **V-11 done** for this scope; merge waits for an idle machine.
