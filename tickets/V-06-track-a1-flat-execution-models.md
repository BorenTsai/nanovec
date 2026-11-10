# V-06: Track A1. Flat scan across all four execution models (M1 checkpoint report)
Status: in-progress | Milestone: M1 | Depends on: V-02..V-05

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
- 2026-11-10 (sweep prep, untimed; the machine is on battery with Low Power Mode on):
  - **Synthetic data.** `data::synthetic(n, dim, seed)` produces splitmix64 floats uniform in [0, 1); no new dependency. It is generated in memory at run time, so it needs no disk. `bench::synthetic_rung` builds base (seed 1) and queries (seed 2) and computes exact top-10 ground truth with the existing brute force (`data::ground_truth`). `bench::start` takes an optional `dim`: 128 means SIFT, anything else synthetic.
  - **Test.** `synthetic_is_deterministic_and_ground_truth_is_exact`: the same seed gives identical data, a different seed gives different data, values are in [0, 1), and the ground truth equals a full sort by a plain sum of squares. 14/14 tests pass.
  - **Ladder and memory.** 10K → 100K → 1M. At 1M, d = 384 and 768 are skipped: 1.5 GB and 3 GB of base would have to sit in RAM on a 16 GB machine that is already swapping. Disk is not the constraint (29 GiB free per `df -h`; nothing is written).
  - **Sweep.** `engines v06 <n> <nq> <d>` runs {volcano, vectorized (batch 1024), push (chunk 1024), morsel with 8 threads (morsel 16384)} × {scalar, NEON} for one (rung, d) in one process, with 100 queries per rung. Batch, chunk and morsel sizes are placeholders until the V-03/V-05 sweeps pick better ones.
  - **Tables.** `scripts/table.py --csv` emits `key,metric,n,median,min,max` with a derived `gb_per_s = 4·d / ns_per_row` when the key has `d=`, and a `# runs= kept= discarded=` header.
  - **Runner.** `scripts/m1.sh` runs, in order: the V-02/V-03/V-04/V-05 gated batches at 10K (1,000 queries), 100K (1,000) and 1M (100); then one ungated, qualitative V-05 E-core set (`taskpolicy -c background`, 5 runs, 100K); then the V-06 sweep. It checks `pmset` (AC power, Low Power Mode off) before starting and before each rung, and stops if the power state changes.
  - **Estimated m1.sh runtime:** about 6 h if every batch keeps ≥5 of its first 8 runs: V-02 ~75 min, V-03 ~95, V-04 ~35, V-05 ~40 (with the E set), V-06 ~105. Load waits and discarded batches add to that.

## Review

## Answer / Evidence
