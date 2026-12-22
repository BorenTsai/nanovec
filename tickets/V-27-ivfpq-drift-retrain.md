# V-27: why IVF-PQ loses recall under held-out drift (V-19 follow-up)
Status: done | Milestone: M2 follow-up | Depends on: V-19

## Question
In V-19, queries near data from unseen regions lost 0.087 recall on IVF-PQ (0.882 against 0.969 for a rebuild) at equal work. A rebuild retrains both the coarse centroids and the PQ codebooks. Which one matters?

## Refined
- V-19's `fresh … holdout` at 100K, untimed (recall only). After insert5, add two controls: (a) retrain only the PQ codebooks on all rows and re-encode, keeping the coarse centroids; (b) keep the codebooks and retrain only the coarse centroids (re-assigning rows, re-encoding residuals with the old codebooks).
- Report recall for B queries and the rest, and residual norms of B rows before and after.

## Predictions (architect, before any code)
- Codebook-only retraining recovers most of the loss (≥ 0.06 of the 0.087): B rows' residuals to distant A centroids fall outside the codebooks' training distribution.
- Centroid-only retraining recovers less, because B rows then get small residuals that the old codebooks still encode poorly.

## Acceptance criteria
- [x] Untimed 100K run in `results/V-27/`
- [x] Answer: which retraining recovers the loss, and what that means for keeping IVF-PQ fresh

## Work log
- 2026-12-10 (implementer; untimed, recall and counts only, timing **NOT REPRESENTATIVE**):
  - **Code** (0778142; notes in `src/NOTES.md`, "pq.rs (V-08)" and "Write path"):
    - `Ivf::build` = sample + `kmeans` + new `Ivf::with_centroids` (assign and lay out rows for given centroids).
    - `IvfPq::build` = `Ivf::build` + new `IvfPq::train` (PQ on sampled residuals, same sample and seeds as before) + new `IvfPq::encode` (codes and V-17 terms, then free the float copy). `Vecs` and `Pq` derive `Clone`.
    - `fresh … holdout` prints four untimed `retrain index=ivfpq` lines after the insert5 rebuild, all over the 100K rows at the build-time settings (nprobe 256, re-rank 40): `retrained=none` (the fresh index itself, B rows in its list tails), `codebooks` (fresh centroids, PQ retrained on all rows' residuals), `centroids` (centroids retrained as `Ivf::build` does, rows re-assigned, re-encoded with the fresh codebooks) and `both` (`IvfPq::build`, the rebuild control's index).
    - Each line gives recall for all / B / rest, rows scored for B / rest, list skew, and the mean residual norm ‖v − c‖ and mean PQ error ‖v − c − r̂‖ of A rows (id < n0) and B rows. Other orders are unchanged.
  - **Tests** (`results/V-27/tests.txt`: no warnings, clippy clean, 51 pass). New: `re_encoding_with_nothing_retrained_equals_the_fresh_index`. On `holdout()` of synthetic data (400 rows × 16 dims, 10 clusters, the 2 smallest held out), the fresh index (built on the kept rows, the held-out ones inserted) and `encode(with_centroids(all rows, fresh centroids), fresh codebooks)` have equal (id, code, term) per list and equal results at nprobe 1/3/5 with re-rank 0/20/400. The two one-part-retrained controls at exhaustive settings equal brute force.
  - **Run** `/usr/bin/time -l ./target/release/fresh sift 100000 1000 holdout` (`results/V-27/fresh_100000_q1000_holdout.txt`, `_time`). Normal QoS, on battery, no queue. **587 s wall, peak RSS 313 MB** (footprint 382 MB), against ~2,900 s at background QoS in V-19.
  - **Equivalence** (`results/V-27/equivalence_v19_r2.txt`): all 64 label lines (recall, per-group fields, rows, lists) match V-19's `_r2`, except the IVF-PQ field of the 10 `bytes` lines. Each of those is exactly 4 bytes × stored rows more (tombstoned rows keep their terms at delete10/30/50): V-17's per-row term, added to `IvfPq::bytes()` in 10d454a, which V-19's branch build predates. With that field masked, all 64 lines are identical.
  - `both` gives the insert5 rebuild cell's IVF-PQ recall and rows (0.969027 / 0.940023, 78,152.3 / 75,701.8), a check of the `retrain` path against `cells`. (`none` is the fresh index itself, so its match with the fresh cell is not a check.)
- 2026-12-11 (implementer, review fixes, text only; no cargo while a timed queue ran): `none` described as the fresh index itself (NOTES and the Code entry) and dropped as a check; "stored rows" in the bytes equivalence; the test's data described as synthetic; prediction 1's cause and the freshness bullet reworded as the review gave them.

## Review
- 2026-12-11 review: **FAIL on wording only**; the code was verified correct, including the unchanged default build path. Five text fixes, all applied (Work log, 2026-12-11).
- Optional, accepted, done 2026-12-22 at a build window: the test now also checks that the codebooks variant's per-list ids equal the fresh index's, that the centroids variant's equal `IvfPq::build(all)`'s, and that the two differ. `results/V-27/tests.txt` resaved: no warnings, clippy clean, 51 pass.

## Answer
Evidence: the four `retrain` lines of `results/V-27/fresh_100000_q1000_holdout.txt` (untimed; recall and counts are deterministic for the seeded build). SIFT 100K, held-out drift as V-19 (113 B queries, 887 rest; B rows are the 14,086 streamed rows), IVF-PQ at nprobe 256 and re-rank 40.

| retrained | recall B | recall rest | B rows scored | resid A / B | PQ error A / B |
|---|---|---|---|---|---|
| none (fresh) | 0.882 | 0.938 | 81,156 | 233.9 / 291.9 | 103.8 / 130.0 |
| codebooks only | 0.935 | 0.933 | 81,156 | 233.9 / 291.9 | 104.6 / 109.7 |
| centroids only | 0.958 | 0.942 | 78,152 | 235.3 / 227.7 | 105.4 / 105.6 |
| both (rebuild) | 0.969 | 0.940 | 78,152 | 235.3 / 227.7 | 104.7 / 99.3 |

- **Retraining the coarse centroids recovers most of the loss:** 0.076 of the 0.087 (88%; 86 of the 98 missing neighbours over 113 queries). Codebooks alone recover 0.052 (60%), and both together recover it all by construction. The codebook variant scores the fresh index's rows and the centroid variant the rebuild's (81,156 against 78,152 per B query, 1.04×), so the gains are not bought with work.
- **Prediction 1** ("codebook-only retraining recovers ≥ 0.06"): **missed**, at 0.052. On its stated cause ("B rows' residuals fall outside the codebooks' training distribution"): retraining codebooks alone cut B's PQ error from 130.0 to 109.7 while A's barely moved (103.8 to 104.6), so the old codebooks were partly a poor fit for B. The larger factor is the residuals (fresh B residuals are 1.25× longer than A's, 291.9 against 233.9): after re-clustering, B's PQ error matches A's (105.6 against 105.4). Mechanism **NOT VERIFIED**.
- **Prediction 2** ("centroid-only retraining recovers less"): **wrong**. After the centroid retrain, B residuals shrink to A's size (227.7 against 235.3), and the old codebooks encode them as well as A's (PQ error 105.6 against 105.4).
- **Reading:** B-query recall falls as B rows' mean PQ error rises: 99.3 → 0.969, 105.6 → 0.958, 109.7 → 0.935, 130.0 → 0.882. That fits the residual-length explanation above, but four points from one build each show association, not cause. **NOT VERIFIED:** the mechanism. Residual norms and PQ errors are measured; that they cause the recall loss is inferred.
- **NOT VERIFIED: seed-to-seed noise.** Each variant is one seeded build. One B-query neighbour is 0.0009, so the 0.024 between centroid-only and codebook-only is 27 neighbours, but the spread across k-means seeds was not measured.
- Rest queries move by at most 0.005 in any variant (codebooks only: 0.933 against 0.938).
- **For keeping IVF-PQ fresh:** of the two parts, re-clustering recovered more here (one split, one seed): new data from unseen regions needs coarse centroids near it, so its residuals stay short. Retraining all centroids re-encodes every row. The codebooks still matter: alone they recover 60%, and on top of re-clustering they add 0.011 (12 neighbours; 0.958 to 0.969).
  - **NOT VERIFIED: cost.** Here both partial retrains re-encode all 100K rows, and centroid-only saves just the PQ training, so it costs close to a full rebuild. Neither variant was timed.
  - **NOT VERIFIED: a local fix.** An SPFresh-style split of only the lists the new rows piled into (largest list 1,996 against a rebuild's 830), re-encoding only their rows, might recover the loss more cheaply. It was not built, and V-19's "not earned" verdict on rebalancing covers IVF-Flat only.
  - A cheap drift signal is the mean residual norm of inserted rows against the build rows' (291.9 against 233.9 here). Whether it predicts the loss beyond this one split is **NOT VERIFIED**.

