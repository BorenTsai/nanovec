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
