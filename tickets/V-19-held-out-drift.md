# V-19: drift into regions the index never saw (V-15 follow-up)
Status: in-progress | Milestone: M2 | Depends on: V-15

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
- [ ] Gated tables in `results/V-19/` (100K; 1M only if earned)
- [ ] Answer: whether unseen regions cost IVF recall or only work, and whether SPFresh-style rebalancing is earned

## Work log
- 2026-12-03 (implementer; builds and runs under `taskpolicy -b` because a timed queue was running):
  - **Code** (b22e255; details in `src/NOTES.md`, "Write path"):
    - `ivf::holdout` runs `ivf::kmeans` on every row (10 clusters, 10 rounds, seed 23) and holds out **the 2 smallest clusters** (B). The rows are reordered with the 8 kept clusters (A) first, each part in rung order.
    - `fresh … holdout` builds on A (n0 = |A|) and streams B shuffled (seed 13) over the same 5 steps. Indexes, `pick`, cells, controls and deletes (10/30/50% of A) are unchanged.
    - In every order, each cell label adds `recall10_b` / `recall10_rest`. A B query has > 5 of its exact top-10 over all n rows (the live set after insert5) among the streamed rows. Group sizes go on the `settings` line.
  - **Choice of clusters.** I chose the two smallest on size and query counts only, before any recall was measured. A scratch check (unsaved) gave 14,086 rows and ~113 B queries for the two smallest, against 29,644 rows and ~363 B queries for the two largest.
  - **Tests** (`results/V-19/tests.txt`: no warnings, 28 lib + 1 buffered pass). The ivf, pq and hnsw insert-plus-tombstone tests now also run on a holdout split (n0 = 251/300, 340/400, 346/400). They check nprobe = nlist (IVF; IVF-PQ with full re-rank) and ef ≥ n (HNSW, plus layer-0 reachability) against `topk_among`.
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
    - IVF-Flat does not lose recall on unseen regions. B queries gain recall because they probe the swollen border lists that hold B's rows, which costs work (1.18× rows overall). Per-group work is not measured.
    - The recall loss is in IVF-PQ, at equal work. Its codebooks were trained on A's residuals, and B's residuals relative to far centroids encode badly. Rebalancing lists would not retrain codebooks.
    - 113 queries with recall@10 means a step of 0.0009 per neighbour. Each index is one seeded build.
  - **Gated command for the architect's queue**, from the worktree root (`target/release/fresh` built at b22e255): `scripts/gated.sh results/V-19 n100000-holdout- /usr/bin/time -l target/release/fresh sift 100000 1000 holdout`. The bench lock is per repo, so run it after the main-repo queue, not alongside it.
- **Architect decisions (2026-12-03), after the untimed 100K run:**
  1. **Keep re-rank 40 at 100K** (V-15's setting). The pick's `target_missed` label reports nprobe 256. The finding is fresh vs rebuild at the same setting, so it stands.
  2. **Split work by group.** IVF-Flat and IVF-PQ print rows scanned or scored per query, and HNSW distances per query, for B queries and the rest. These are untimed counts, added with the smallest change. The all-queries fields stay, so V-15's parsing is unchanged. Re-run the untimed 100K holdout.
  3. **Gated run:** after the review, the architect queues `gated.sh … holdout` from this worktree.
  4. **For the Answer:** say plainly that SPFresh-style list rebalancing is not earned by IVF-Flat. IVF-PQ's loss comes from codebooks trained only on A, so the fix it points to is codebook retraining, **NOT VERIFIED** here.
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
    - **Reading:** under held-out drift, IVF-Flat's cost lands on the B queries as rows scanned (2.23× a rebuild at insert5), not as recall (+0.018). IVF-PQ loses recall for B queries (−0.087) at about equal work. HNSW pays neither.
  - The gated command above is unchanged. `target/release/fresh` in this worktree is now built at dd83202.
