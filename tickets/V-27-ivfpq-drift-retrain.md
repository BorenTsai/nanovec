# V-27: why IVF-PQ loses recall under held-out drift (V-19 follow-up)
Status: todo | Milestone: M2 follow-up | Depends on: V-19

## Question
In V-19, queries near data from unseen regions lost 0.087 recall on IVF-PQ (0.882 against 0.969 for a rebuild) at equal work. A rebuild retrains both the coarse centroids and the PQ codebooks. Which one matters?

## Refined
- V-19's `fresh … holdout` at 100K, untimed (recall only). After insert5, add two controls: (a) retrain only the PQ codebooks on all rows and re-encode, keeping the coarse centroids; (b) keep the codebooks and retrain only the coarse centroids (re-assigning rows, re-encoding residuals with the old codebooks).
- Report recall for B queries and the rest, and residual norms of B rows before and after.

## Predictions (architect, before any code)
- Codebook-only retraining recovers most of the loss (≥ 0.06 of the 0.087): B rows' residuals to distant A centroids fall outside the codebooks' training distribution.
- Centroid-only retraining recovers less, because B rows then get small residuals that the old codebooks still encode poorly.

## Acceptance criteria
- [ ] Untimed 100K run in `results/V-27/`
- [ ] Answer: which retraining recovers the loss, and what that means for keeping IVF-PQ fresh
