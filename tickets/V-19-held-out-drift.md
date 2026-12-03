# V-19: drift into regions the index never saw (V-15 follow-up)
Status: todo | Milestone: M2 | Depends on: V-15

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
- [ ] Test: with nprobe = nlist and ef ≥ n, `holdout` results equal brute force over the live set
- [ ] Gated tables in `results/V-19/` (100K; 1M only if earned)
- [ ] Answer: whether unseen regions cost IVF recall or only work, and whether SPFresh-style rebalancing is earned
