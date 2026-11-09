# V-06: Track A1. Flat scan across all four execution models (M1 checkpoint report)
Status: todo | Milestone: M1 | Depends on: V-02..V-05

## Question
For an exact vector scan, where does per-row overhead dominate, where does SIMD dominate, and where does memory bandwidth cap everything? Which execution model should a vector database use for scans, and why?

## Refined
- One consolidated sweep: models {volcano, vectorized, push, morsel×8} × kernels {scalar, NEON} × d {32, 128, 384, 768} (synthetic vectors for d ≠ 128) × rungs 10K → 100K → 1M, k = 10.
- Report ns/row, GB/s (compared with the streaming bandwidth measured in V-01), and QPS.
- This ticket is the **M1 checkpoint**: its Answer is written for the user review.

## Acceptance criteria
- [ ] Full table plus 2–3 plots' worth of data (CSV) in `results/V-06/`
- [ ] Answer with a short "properties" section: what a scan engine *must* have, given the measurements
- [ ] Every number reproducible with `scripts/` + the binaries in `src/bin/`

## Work log

## Review

## Answer / Evidence
