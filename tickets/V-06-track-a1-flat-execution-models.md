# V-06: Track A1. Flat scan across all four execution models (M1 checkpoint report)
Status: in-review | Milestone: M1 | Depends on: V-02..V-05

## Question
For an exact vector scan, where does per-row overhead dominate, where does SIMD dominate, and where does memory bandwidth cap everything? Which execution model should a vector database use for scans, and why?

## Refined
- One consolidated sweep: models {volcano, vectorized, push, morsel×8} × kernels {scalar, NEON} × d {32, 128, 384, 768} (synthetic vectors for d ≠ 128) × rungs 10K → 100K → 1M, k = 10.
- Report ns/row, GB/s (compared with the streaming bandwidth measured in V-01), and QPS.
- This ticket is the **M1 checkpoint**: its Answer is written for the user review.

## Acceptance criteria
- [x] Full table plus 2–3 plots' worth of data (CSV) in `results/V-06/`
- [x] Answer with a short "properties" section: what a scan engine *must* have, given the measurements
- [x] Every number reproducible with `scripts/` + the binaries in `src/bin/`

## Work log
- 2026-11-10 (sweep prep, untimed; the machine is on battery with Low Power Mode on):
  - **Synthetic data.** `data::synthetic(n, dim, seed)` produces splitmix64 values (originally floats uniform in [0, 1); since the review, integers 0..127, `data.rs` `>> 57`); no new dependency. It is generated in memory at run time, so it needs no disk. `bench::synthetic_rung` builds base (seed 1) and queries (seed 2) and computes exact top-10 ground truth with the existing brute force (`data::ground_truth`). `bench::start` takes an optional `dim`: 128 means SIFT, anything else synthetic.
  - **Test.** `synthetic_is_deterministic_and_ground_truth_is_exact`: the same seed gives identical data, a different seed gives different data, values are in [0, 1) (now: integers 0..127), and the ground truth equals a full sort by a plain sum of squares. 14/14 tests pass.
  - **Ladder and memory.** 10K → 100K → 1M. At 1M, d = 384 and 768 are skipped: 1.5 GB and 3 GB of base would have to sit in RAM on a 16 GB machine that is already swapping. Disk is not the constraint (29 GiB free per `df -h`; nothing is written).
  - **Sweep.** `engines v06 <n> <nq> <d>` runs {volcano, vectorized (batch 1024), push (chunk 1024), morsel with 8 threads (morsel 16384)} × {scalar, NEON} for one (rung, d) in one process, with 100 queries per rung. Batch, chunk and morsel sizes are placeholders until the V-03/V-05 sweeps pick better ones.
  - **Tables.** `scripts/table.py --csv` emits `key,metric,n,median,min,max` with a derived `gb_per_s = 4·d / ns_per_row` when the key has `d=`, and a `# runs= kept= discarded=` header. (The `--csv` flag was removed in the final M1 fixes; `scripts/v06-summary.py` now builds `results/V-06/summary.csv`.)
  - **Runner.** `scripts/m1.sh` runs, in order: the V-02/V-03/V-04/V-05 gated batches at 10K (1,000 queries), 100K (1,000) and 1M (100); then one ungated, qualitative V-05 E-core set (`taskpolicy -c background`, 5 runs, 100K); then the V-06 sweep. It checks `pmset` (AC power, Low Power Mode off) before starting and before each rung, and stops if the power state changes.
  - **Estimated m1.sh runtime:** about 6 h if every batch keeps ≥5 of its first 8 runs: V-02 ~75 min, V-03 ~95, V-04 ~35, V-05 ~40 (with the E set), V-06 ~105. Load waits and discarded batches add to that.

## Review
- Prep (39e1b22 + c45313e), read-only while stage 1 timed:
  - Simplicity: PASS. Optional: m1.sh stage guard; gb_per_s in both table modes; name kernels instead of KERNELS[0]/[2]; pass k into synthetic_rung; label d=128 as SIFT; reuse data::synthetic in the kernels test.
  - Correctness: FAIL. (1) uniform float synthetic data lets scalar/NEON round differently from l2sq_auto, so a near-tie trips run_config's recall==1.0 assert and set -e aborts m1.sh; (2) dim==128 silently means SIFT; (3) gated.sh counts stale batch files after a restart; (4) unknown m1.sh stage runs everything; (5) gated.sh exits 0 when <5 of 40 runs are kept.
- Architect: fix all five before stage 2. Synthetic coordinates become integers 0..127 (sums < 2^24, every kernel exact). An explicit dataset argument (sift|syn), so a synthetic d=128 control exists. gated.sh refuses to start over existing files with its prefix. m1.sh rejects unknown stages. gated.sh prints UNDERKEPT to stderr and the log but continues, so one starved cell can't kill an overnight run. Scripts are edited only after stage 1 ends, because they are in use.
- Re-review (correctness) of b27467a: PASS. Note acted on: stage-1 V-02 files moved to `results/V-02/stage1-thermal/` so the prefix guard doesn't block the restart; they stay as V-12 evidence (kept 8/8, 10/32, 3/40).
- **Final M1 fixes (2026-11-14):** the re-review bullet moved here. The duplicate "which model" Answer bullet was dropped in favour of the Properties list. Single-thread GB/s and ns are labelled as burst figures, with V-12's sustained ones beside them. "~4 threads reach the ceiling" is corrected (V-05: 2 threads reach 63 GB/s at 1M). The synthetic data is described as integers 0..127.

## Answer / Evidence
### Draft answer (implementer, 2026-11-14), for the M1 checkpoint review
**Runs.** `scripts/m1.sh v06` runs `scripts/gated.sh results/V-06 n<N>-<set>[-d<D>]- /usr/bin/time -l target/release/engines v06 <sift|syn> <N> <nq> [D]` with nq = 100 at 10K and 100K and 20 at 1M.
- Models: volcano, vectorized (batch 1024), push (chunk 1024), morsel4 and morsel8 (1024-row morsels), each × {scalar, NEON}.
- Cells: SIFT d = 128 and synthetic integer data at d ∈ {32, 128, 384, 768}. At 1M only d ≤ 128 (RAM).
- All 13 cells ran on AC with `lowpowermode 0` (`power_*.txt`), after ff2fc27, so the gate is consistent. Kept: 8/8 everywhere except 1M SIFT, 7/8.
- recall@10 = 1.000000 on every line.

**Table / CSV.** `python3 -I scripts/v06-summary.py results/V-06` → `results/V-06/summary.csv`: one row per rung × set × d × model × kernel, ready for plots of ns/row and cycles/row vs d, GB/s vs model, and morsel scaling. It applies the M1 reporting policy:
- **Single-thread cells** (volcano, vectorized, push) are compared in **cycles/row** (`--min-pshare 0.99`). Their ns/row and GB/s come from reps that passed `--min-pshare 0.99 --min-ghz 3.3`, with the rep count in `ns_n`. **100K d = 768 NEON had no rep at ≥ 3.3 GHz, so it is "clock-dependent" and quoted in cycles only.**
- **Morsel cells** are unfiltered: ns/row plus p_share. Their cycles/row is total CPU cost over all threads, including E-cores, so it is never compared with single-thread cycles. Summed ghz is not used.

Single-thread cycles/row at 100K (synthetic; SIFT d = 128 in brackets):

| d | volcano scalar | vectorized scalar | volcano NEON | vectorized NEON | push NEON | volcano / vectorized (NEON) | scalar / NEON (vectorized) |
|---|---|---|---|---|---|---|---|
| 32 | 70.7 | 51.0 | 21.0 | 14.4 | 14.3 | 1.46× | 3.5× |
| 128 | 333.1 [330.5] | 313.6 [313.6] | 47.6 [47.4] | 35.8 [35.8] | 35.8 [35.8] | 1.33× | 8.8× |
| 384 | 1,340.5 | 1,292.9 | 112.7 | 100.9 | 100.0 | 1.12× | 12.8× |
| 768 | 2,886.1 | 2,834.2 | 208.6 † | 192.4 † | 192.3 † | 1.08× | 14.7× |

† Clock-dependent (no rep at ≥ 3.3 GHz); cycles only.

Throughput at 100K, d = 128 (SIFT; ns/row and GB/s):
- Single thread, ≥ 3.3 GHz reps: volcano NEON 13.94 ns (36.7 GB/s); vectorized NEON 10.51 (48.7); push NEON 10.51 (48.7).
- Unfiltered morsel: morsel4 NEON 8.36 ns (61.3 GB/s, p_share 1.00); morsel8 NEON 8.79 ns (58.3, p_share 0.60).
- At 1M the morsel4 NEON ceiling is 64.6 (SIFT) / 64.3 (synthetic) GB/s, and at 100K d = 384 it is 63.3.

**Answers.**
- **Where per-row overhead dominates: small d with SIMD kernels.**
  - Volcano costs 1.46× vectorized at d = 32 and 1.33× at d = 128, falling to 1.08× at d = 768 (NEON cycles/row).
  - With the scalar kernel the model barely matters: 1.39× at d = 32, then 1.06×, 1.04× and 1.02× (70.7/51.0, 333.1/313.6, 1,340.5/1,292.9, 2,886.1/2,834.2).
  - Push and vectorized are identical in cycles at batch 1024 (all d).
- **Where SIMD dominates: everywhere above tiny d.** Scalar → NEON under the vectorized model is 3.5× at d = 32, 8.8× at d = 128, 12.8× at d = 384 and 14.7× at d = 768. That gain is larger than any model effect.
- **Where memory bandwidth caps everything: once SIMD, batching and parallelism are in.**
  - **Burst** (reps at ≥ 3.3 GHz): one vectorized NEON thread streams at 48–52 GB/s for d ≥ 128 (100K: 48.7 at d = 128, 51.8 at d = 384), matching V-01's single-thread ~50 GB/s (cross-process).
  - **Sustained:** V-12's 300 s single-thread NEON stream over 512 MB settles at 37–39 GB/s after ~20–40 s (2.3–2.4 GHz). Expect ns/row about +38% over the burst figures for long single-thread scans, and the volcano/vectorized ns in `summary.csv` are burst too.
  - Morsel threads reach 60–65 GB/s and stop. V-05 shows 2 threads already reach ~63 GB/s at 1M; V-06 ran only 4 and 8.
  - Eight threads add nothing for NEON: p_share falls to 0.4–0.6 and ns/row is flat or worse (d = 128 100K: 8.36 → 8.79). Synthetic 1M d = 128 morsel8 NEON fell to p_share 0.13 and 10.44 ns.
  - Eight threads **do** help the compute-bound scalar kernel (100K d = 128: morsel4 25.7 → morsel8 18.5 ns/row), because E-cores add arithmetic, not bandwidth.
  - Exception: 100K d = 32 morsel4 NEON reaches 81.8 GB/s, because its 12.8 MB base is near the 16 MiB L2. That it was served from cache is **NOT VERIFIED**.
- **Data distribution doesn't matter for Flat:** SIFT and synthetic d = 128 agree within 1% in cycles/row in every single-thread cell at 100K (e.g. volcano NEON 47.4 vs 47.6, vectorized NEON 35.8 vs 35.8).

**Properties a scan engine must have** (from these measurements):
1. **SIMD distance kernels:** 3.5–14.7× at d = 32–768. This is the largest single factor.
2. **Batch-at-a-time execution** (vectorized pull or push; equivalent here): it removes 25–32% of per-row cost at d ≤ 128 with SIMD (volcano 1.33–1.46×). Batches of a few hundred rows are enough (V-03); larger ones gain nothing. Volcano is acceptable only when per-row work is large (d ≥ 384) or the kernel is scalar.
3. **Parallel scans sized to bandwidth, not cores:** 2 P-core threads already reach ~63 GB/s at 1M (V-05) and 4 reach the ~60–65 GB/s ceiling. More threads, or E-cores, add only for compute-bound kernels.
4. **Clock-aware measurement:** per-rep P-core share and cycles. Effective clock on this fanless machine varies with the workload's own SIMD/DRAM intensity (V-12), so wall time alone misattributes clock effects to engines.
