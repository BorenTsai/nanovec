# V-19: drift into regions the index never saw (V-15 follow-up)
Status: done | Milestone: M2 | Depends on: V-15

## Question
V-15's drift moved no index's recall, but its drift was weak (a split by distance to one far point). Does IVF lose recall, or only pay in work, when new data arrives in regions its centroids never saw? And does HNSW's incremental insert handle a region with no existing nodes?

## Refined
- Partition SIFT 100K with a coarse k-means (K = 10, seed fixed). Build on 8 clusters (A); stream the other 2 (B) in random order, in 5 steps, as `fresh` does.
- Queries: SIFT's 1,000 queries, reported in two groups by where their exact top-10 lies at the end: mostly in B ("B queries") and the rest.
- Same indexes, settings rule and rebuild controls as V-15 (IVF-Flat, IVF-PQ, HNSW; pick at build; `control rebuild` with retrained centroids / shuffled insert).
- Reuse `fresh` (a third order, `holdout`) rather than a new binary; untimed run first, then gated at 100K. 1M only if 100K shows an effect.

## Predictions (architect, before any code)
- IVF-Flat recall for B queries at fixed nprobe drops ≥ 0.05 against a rebuild (B rows land in A's border lists, so a B query's neighbours spread over lists its probes don't reach); the other queries stay within 0.01. List skew grows more than in V-15's drift.
- HNSW recall for B queries stays within 0.01 of a rebuild (inserts are build steps).
- If IVF's drop holds, SPFresh-style rebalancing (V-15 index 5) becomes earned; if not, it stays unbuilt.

## Acceptance criteria
- [x] Test: with nprobe = nlist and ef ≥ n, `holdout` results equal brute force over the live set
- [x] Gated tables in `results/V-19/` (100K; 1M not earned, see Answer)
- [x] Answer: whether unseen regions cost IVF recall or only work, and whether SPFresh-style rebalancing is earned

## Answer
Evidence: 8 gated processes of `fresh sift 100000 1000 holdout` (queue 7, 2026-12-03/04; all 8 kept by the clock-marker gate; r5 ran partly on battery and was replaced by r5x; 61 of 1,680 query-cell reps dropped at p_share < 0.99). Tables `results/V-19/table_100000_holdout_cycles.txt` and `summary_100000_holdout.txt`. Per-group recall and rows are untimed counts; they are identical in every timed run and in the untimed `_r2` run.
- **Unseen regions cost IVF-Flat work, not recall.** At insert5, B queries (113 whose neighbours are mostly new rows) score 0.990 fresh against 0.973 for a rebuild, but scan 12,930 rows against 5,805 (2.23×). Over all queries, fresh IVF-Flat scores 0.956 against 0.960 and costs 305.8K cycles per query against 258.1K for the rebuild (1.18×). The rest lose 0.006 (0.952 against 0.958; predicted within 0.01: **held**). **The B-query prediction (a drop of ≥ 0.05) was wrong.**
  - List skew: the largest list is 2.40× a rebuild's (1,996 against 830), against V-15 drift's 2.25× (2,303 against 1,025); predicted to grow more: **held**.
  - Why B queries gain: the 14,086 new rows pile into a few lists (largest list 1,996 rows against a rebuild's 830; median 255 at build → 259, against a rebuild's 295), and a B query that probes one of them scans many B rows. This is an inference from skew plus per-group rows; which lists B queries probe was **NOT VERIFIED**.
- **HNSW is unaffected, as predicted.** B queries: 0.985 against 0.989 (−0.004), with 760 against 761 distances. Cycles per query: 202.7K against 202.8K.
- **IVF-PQ loses recall for B queries:** 0.882 against 0.969 (−0.087), at 1.04× the rows scored. Its cause is **NOT VERIFIED**: the rebuild retrains both centroids and codebooks. A codebook-only retrain would separate the two causes; it is filed as an open follow-up, not run.
  - Its absolute cost is 12.0M cycles per query, 3.2× brute-force Flat's 3.81M. `fresh` builds a table per probed list (V-08's design) at nprobe 256: 256 tables × 4,096 entries = 1,048,576 of 1,124,751 touched units per query, so at V-17's 9.4 cycles per entry ~9.9M of the 12.0M cycles are tables (inference; per-query tables not run here, **NOT VERIFIED**). The fresh-vs-rebuild comparison uses the same setting on both sides.
- **SPFresh-style rebalancing is not earned for IVF-Flat.** The penalty is work, and a full IVF-Flat rebuild (1.1 s, 3.7G cycles) repays it after ~78K queries (3.7G ÷ 47.7K cycles saved per query; at insert5, for this query mix, 113 of 1,000 queries B). For IVF-PQ it is untested.
- **1M is not run, an exception to the rule** ("1M only if 100K shows an effect"). 100K showed two effects: IVF-PQ's −0.087 for B queries, whose cause is NOT VERIFIED, so the next step is a codebook-only retrain at 100K (open follow-up, not run); and IVF-Flat's 2.23× rows for B queries. V-15 measured rebuild payback at 1M in random order only, so the held-out penalty at 1M is **NOT VERIFIED**.
  - **Architect sign-off (2026-12-09):** the exception stands. The IVF-Flat effect is work, which V-15's 1M payback already prices in kind; the IVF-PQ question is better answered by the 100K codebook-only retrain than by scale. M3 takes the machine time.
- **Deletes on top** (half of A tombstoned, delete50): fresh against rebuild costs 2.47× (IVF-Flat, 364.8K against 147.5K) and 2.27× (HNSW, 323.7K against 142.6K). HNSW recall rises from 0.977 (insert5) to 0.990, above a rebuild's 0.983 (as in V-15), at 1.66× its distances (1,302 against 784).

## Review
- 2026-12-09 correctness review of the Answer: FAIL with 7 required fixes (1M exception, rest-recall wording, skew prediction, median, scanned-not-scored, table-cost derivation, dropped reps, HNSW delete wording); all applied as given, figures re-checked from the saved files by the architect. Code review: PASS (2026-12-03).

## Work log
- 2026-12-03 (implementer; builds and runs under `taskpolicy -b` because a timed queue was running):
  - **Code** (b22e255; details in `src/NOTES.md`, "Write path"):
    - `ivf::holdout` runs `ivf::kmeans` on every row (10 clusters, 10 rounds, seed 23) and holds out **the 2 smallest clusters** (B). The rows are reordered with the 8 kept clusters (A) first, each part in rung order.
    - `fresh … holdout` builds on A (n0 = |A|) and streams B shuffled (seed 13) over the same 5 steps. Indexes, `pick`, cells, controls and deletes (10/30/50% of A) are unchanged.
    - In every order, each cell label adds `recall10_b` / `recall10_rest`. A B query has > 5 of its exact top-10 over all n rows (the live set after insert5) among the streamed rows. Group sizes go on the `settings` line.
  - **Choice of clusters.** I chose the two smallest on size and query counts only, before any recall was measured. A scratch check gave 14,086 rows and ~113 B queries for the two smallest, against 29,644 rows and ~363 B queries for the two largest. That comparison is **NOT VERIFIED** (scratch program, output not saved). The two-smallest figures are confirmed by the run: n0 = 85,914 and `b_queries=113`.
  - **Tests** (`results/V-19/tests.txt`: no warnings, 28 lib + 1 buffered pass). The ivf, pq and hnsw insert-plus-tombstone tests now also run on a holdout split (the tests assert 0 < n0 < n; the values 251/300, 340/400 and 346/400 come from an unsaved scratch run: **NOT VERIFIED**). They check nprobe = nlist (IVF; IVF-PQ with full re-rank) and ef ≥ n (HNSW, plus layer-0 reachability) against `topk_among`.
    - The IVF test's data changed from 7 distinct rows, where a 10-means leaves empty clusters, to random values 0..6, which still has many exact ties.
    - The IVF test also checks that `holdout` only reorders the rows.
  - **Untimed 100K run** (`results/V-19/fresh_100000_q1000_holdout.txt`, NOT REPRESENTATIVE timing: background QoS, 2,922 s wall, peak footprint 357 MB). The pivot is `results/V-19/recall_100000_holdout.txt`.
    - n0 = 85,914, so B is 14,086 rows (14%). **113 B queries, 887 rest.**
    - Settings: ivf nprobe 16, hnsw ef 40, and **ivfpq nprobe `256_target_missed`**: at rerank 40 IVF-PQ reaches only 0.940 on the 86K build set, even probing 256 of 316 lists.
  - **Recall B / rest at insert5, fresh vs rebuild, and work ratio** (rows scanned, rows scored or distances per query, over all queries):

    | index | B queries | rest | work fresh/rebuild |
    |---|---|---|---|
    | IVF-Flat | .990 / .973 (+0.018) | .952 / .958 (−0.006) | 1.18× (6,753 / 5,710) |
    | IVF-PQ | **.882 / .969 (−0.087)** | .938 / .940 (−0.002) | 1.00× |
    | HNSW | .985 / .989 (−0.004) | .976 / .975 (+0.001) | 1.02× |

    - From build to insert5, fresh B-query recall goes IVF-Flat .973 → .990, IVF-PQ .944 → .882 and HNSW .976 → .985.
    - At delete50 (half of A tombstoned) the pattern holds. B queries: IVF-PQ .882 / .962 (−0.080), IVF-Flat .991 / .954, HNSW .986 / .985. Work: IVF-Flat 2.09×, IVF-PQ 1.00×, HNSW 1.66×.
  - **List skew** (min/median/max): 32/255/912 at build and 33/259/1996 at insert5, against a rebuild's 4/295/830. The median barely moves, so the 14K B rows pile into a few lists. The largest list is 2.40× a rebuild's (V-15 drift: 2.25×), from 14K inserts rather than 50K.
  - **Reading (provisional until gated):**
    - IVF-Flat does not lose recall on unseen regions: B queries gain recall, and fresh IVF-Flat scans 1.18× a rebuild's rows over all queries. Why B queries gain is **NOT VERIFIED** (which lists hold B's rows was not measured; per-group rows come in the re-run below).
    - The recall loss is in IVF-PQ, at about equal rows scored. Its cause is **NOT VERIFIED** (see the review correction below).
    - 113 queries with recall@10 means a step of 0.0009 per neighbour. Each index is one seeded build.
  - **Gated command for the architect's queue**, from the worktree root (`target/release/fresh` built at b22e255): `scripts/gated.sh results/V-19 n100000-holdout- /usr/bin/time -l target/release/fresh sift 100000 1000 holdout`. The bench lock is per repo, so run it after the main-repo queue, not alongside it.
- **Architect decisions (2026-12-03), after the untimed 100K run:**
  1. **Keep re-rank 40 at 100K** (V-15's setting). The pick's `target_missed` label reports nprobe 256. The finding is fresh vs rebuild at the same setting, so it stands.
  2. **Split work by group.** IVF-Flat and IVF-PQ print rows scanned or scored per query, and HNSW distances per query, for B queries and the rest. These are untimed counts, added with the smallest change. The all-queries fields stay, so V-15's parsing is unchanged. Re-run the untimed 100K holdout.
  3. **Gated run:** after the review, the architect queues `gated.sh … holdout` from this worktree.
  4. **For the Answer:** say plainly that SPFresh-style list rebalancing is not earned by IVF-Flat. IVF-PQ's loss comes from codebooks trained only on A, so the fix it points to is codebook retraining, **NOT VERIFIED** here.
- **Review correction (2026-12-03, review PASS; supersedes the cause in decision 4):**
  - **The cause of IVF-PQ's −0.087 is NOT VERIFIED**, not only the fix. The rebuild retrains both the coarse centroids and the codebooks. So codebook fit can't be told apart from B rows' large residuals to distant A centroids. List rebalancing with re-encoding would also shrink those residuals.
  - "SPFresh-style rebalancing is not earned" applies to IVF-Flat only. For IVF-PQ it is untested.
- 2026-12-03 (implementer, decision 2; `taskpolicy -b`, timing NOT REPRESENTATIVE):
  - **Code** (dd83202):
    - One `means()` helper in `fresh` gives [all, B, rest], and the recall split uses it too.
    - IVF lines add `scanned_b`/`scanned_rest`, IVF-PQ lines `scored_b`/`scored_rest` and HNSW lines `dists_b`/`dists_rest`. The all-queries fields are unchanged.
    - `results/V-19/tests.txt` resaved: no warnings, 28 + 1 pass.
  - **Re-run** (`results/V-19/fresh_100000_q1000_holdout_r2.txt`, pivot `results/V-19/recall_100000_holdout_r2.txt`; 2,962 s wall at background QoS, peak footprint 361 MB):
    - All 64 label lines (recall, all-queries counts, bytes, lists) match the first run (`results/V-19/equivalence_r1_r2.txt`).
    - **Superseded:** `fresh_100000_q1000_holdout.txt` and `recall_100000_holdout.txt` (their numbers above still hold). **Current:** the `_r2` files.
  - **Work per query at insert5, fresh / rebuild:**

    | index | B queries | rest |
    |---|---|---|
    | IVF-Flat, rows scanned | **12,930 / 5,805 (2.23×)** | 5,966 / 5,698 (1.05×) |
    | IVF-PQ, rows scored | 81,156 / 78,152 (1.04×) | 75,184 / 75,702 (0.99×) |
    | HNSW, distances | 760 / 761 (1.00×) | 850 / 834 (1.02×) |

    - Fresh IVF-Flat B queries scan 5,546 rows at build, then 7,015 → 12,930 over insert1–5, while the rest go 4,969 → 5,966.
    - At delete50: IVF-Flat B 12,930 against 3,241 for a rebuild (3.99×), rest 1.85×. HNSW B 805 against 716 (1.12×), rest 1,366 against 792 (1.72×).
    - **Reading:** under held-out drift, fresh IVF-Flat's B queries scan 2.23× a rebuild's rows at insert5 and do not lose recall (+0.018). IVF-PQ's B queries lose recall (−0.087) at about equal rows scored, cause **NOT VERIFIED**. HNSW's B queries show neither a recall gap nor a distance gap.
  - The gated command above is unchanged. `target/release/fresh` in this worktree is now built at dd83202 (superseded below).
- 2026-12-03 (implementer, review fixes; `taskpolicy -b`):
  - **Code** (7e40b71): IVF-PQ lists are scanned once per query for both counts, and HNSW hops and distances come from one stats pass (no `mean_stats` plus `means`). The timed closures are unchanged.
    - Not changed: the cell's untimed pass and `mean_recall` inside `bench::measure` both search every query. Merging them needs a change to shared bench code used by every binary.
    - `results/V-19/tests.txt` resaved at 7e40b71: no warnings, 28 + 1 pass.
  - **Equivalence:** untimed 100K holdout run `results/V-19/fresh_100000_q1000_holdout_r3.txt` (NOT REPRESENTATIVE timing; 2,877 s at background QoS). All 64 label lines match `_r2`, including the per-group fields (`results/V-19/equivalence_r2_r3.txt`). `_r2` stays the cited run.
  - Wording: the IVF-PQ cause and the scratch figures are now marked NOT VERIFIED, and per-group fields are called rows scanned/scored or distances.
  - **Gated command (unchanged)**, from this worktree's root; `target/release/fresh` is built at 7e40b71: `scripts/gated.sh results/V-19 n100000-holdout- /usr/bin/time -l target/release/fresh sift 100000 1000 holdout`
