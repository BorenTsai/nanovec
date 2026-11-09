# V-00: SIFT1M dataset, scale-ladder subsets, exact ground truth
Status: todo | Milestone: M0 | Depends on: none

## Question
Get real vectors onto disk in a format our code can read directly, and get the exact answers that every recall measurement depends on.

## Refined
- Download SIFT1M: 1M base vectors and 10K queries, 128-d f32, plus the provided top-100 ground truth. Record the source URL and sha256 in `data/NOTES.md`; it's git-ignored, so mirror the same text in `results/V-00/`.
- Store vectors in the simplest format we can mmap or read in one call (fvecs as provided, or raw little-endian f32 with a tiny header). Downloaded files are untrusted: put them in `data/`, and parse defensively, checking dimensions and lengths.
- Build the scale ladder: prefixes of 10K, 100K and 1M base vectors. Use the first 1,000 queries.
- Compute exact top-100 ground truth for each rung with a plain brute-force scan. Run the 10K rung first, then 100K, then 1M.
- **Correctness gate:** our 1M ground truth must match the provided ground truth (report any mismatches; ties may differ).
- `src/data.rs` + `src/bin/gt.rs`. Don't touch GloVe-100 yet.

## Acceptance criteria
- [ ] sha256 of the downloads recorded
- [ ] Ground truth for 10K / 100K / 1M saved under `data/`; peak RSS and wall time per rung saved in `results/V-00/`
- [ ] 1M ground truth vs provided: match rate reported in the ticket (expect ~100%, with differences explained by ties)
- [ ] Unit test: brute-force top-k on a tiny hand-made set
- [ ] A recall@k function in `src/bench.rs`, with a test

## Work log

## Review

## Answer / Evidence
