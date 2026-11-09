# V-01: distance kernels (scalar, auto-vectorized, NEON)
Status: blocked | Milestone: M1 | Depends on: V-00

## Question
How much of query cost is the distance arithmetic itself, and how much does SIMD buy, *separately* from the execution model?

## Refined
- `src/kernels.rs`: squared L2 and dot product in three versions:
  - scalar: a plain loop that the compiler must not vectorize; show how that's ensured;
  - auto-vectorized: written so LLVM vectorizes it; confirm from the assembly;
  - explicit NEON: `core::arch::aarch64`.
- Tests: all three agree within a float tolerance on random vectors, for every dimension in {1, 3, 8, 32, 100, 128, 384, 768}, including dimensions that aren't a multiple of the SIMD width.
- Microbenchmark: ns per distance and GB/s for d ∈ {32, 128, 384, 768}, under two conditions: (a) vectors resident in L1 (the same small block, repeated), and (b) streaming over the 1M SIFT base (from DRAM).

## Acceptance criteria
- [x] Tests pass; assembly excerpts saved in `results/V-01/` showing scalar vs vectorized code
- [x] Table: kernel × d × (L1-resident | streaming), median of ≥5 runs, under the bench lock
- [x] Answer states where arithmetic stops being the bottleneck and memory bandwidth takes over (compared with T-01: ~114 ns DRAM latency, measured bandwidth)

## Work log
- 2026-11-09: `src/kernels.rs`: `l2sq_*` and `dot_*` in `scalar`, `auto` and `neon` versions, all using FMA (design notes in `src/NOTES.md`). No new dependencies: test vectors come from an inline LCG, and the P-core QoS request is a one-line `extern "C"` for `pthread_set_qos_class_self_np`. `src/bin/kernels.rs` calls every kernel through a `black_box`ed fn pointer, so none is inlined or specialised for a known d; the measured cost includes one indirect call per distance.
- 2026-11-09: Conditions (rep lengths below are from the first harness; see review fixes). **L1:** a 32 KiB block of SIFT rows (8192/d rows) plus the query, repeated until 64 Mi floats are processed. That fits the 128 KiB P-core L1d with room to spare (also the 64 KiB E-core L1d). **Stream:** the first 262,144 SIFT base rows = **128 MiB** of contiguous f32, re-cut into rows of d. That is 8× the 16 MiB P-cluster L2 and beyond the ~6–8 MiB where T-01 saw the L2 plateau end, so it is DRAM-resident (pre-touched, one untimed warm-up pass, then 2 timed passes). For d ≠ 128 the rows aren't real SIFT vectors, but the arithmetic doesn't care.
- 2026-11-09 (first harness, superseded): 5 runs under `scripts/bench-lock.sh` (`scripts/v01-bench.sh p 5`, now `scripts/bench.sh results/V-01 p 5 target/release/kernels`); table kept as `results/V-01/table_earlier_harness.txt`. AC power, Low Power Mode off before and after (`results/V-01/power_p.txt`), with QoS USER_INTERACTIVE (rc=0). For contrast, one run (`scripts/v01-bench.sh e_background 1 taskpolicy -c background`, i.e. `scripts/bench-lock.sh taskpolicy -c background target/release/kernels > results/V-01/e_background_run1.txt`, first harness) came out 3–3.5× slower on scalar (`e_background_run1.txt`), so the main runs were not on clamped E-cores. That run is qualitative only (T-01: background clamping also lowers the clock).

- 2026-11-09 (review fixes):
  - **Harness.** Each cell now doubles its passes until one rep takes ≥100 ms (this calibration doubles as warm-up), then times 5 reps in the same process. `scripts/bench.sh <dir> <tag> <runs> <cmd...>` replaces `v00-gt-ladder.sh` and `v01-bench.sh` and saves the power state before and after. `scripts/v01-table.py` reports median (min–max), the range of per-run medians, and how many reps fall within 1.1× of the fastest.
  - **Sweep.** Added d = 100. Kernel tests now also cover d = 7 and 23 (the 4-wide loop plus the scalar tail).
  - **`data::l2sq` removed.** `topk`, `recall_at_k` and `gt` use `kernels::l2sq_auto`. The 10K/100K ground truth is byte-identical, and the 1M `gt check` still gives recall 1.0 with 0/100,000 differing distances (`results/V-01/gt_sha256_l2sq_auto.txt`).
  - **NEON 4-wide loop A/B at d = 100.** Temporary `*_neon16` variants without the loop (`results/V-01/neon_ab.patch`, `scripts/bench.sh results/V-01 neon_ab 5 target/release/kernels`; all 5 processes at full clock). **Kept the loop:** see the Answer.
  - **The machine was contended.** The full sweep was run 4 times: 5 processes at 15:13 (`p_noisy_*`), 5 at 15:23 (`p_noisy2_*`), 5 at 15:39 (`p_*`) and 10 at 15:45 (`p2_*`). AC power and Low Power Mode off throughout (`power_*.txt`). The latency-bound `l2sq_scalar` at d = 768 tracks the core clock only. It was ~830 ns in the first harness, but in 14 of the 15 newer `p`/`p2` processes it ran at 1000–2450 ns (`results/V-01/core_speed.txt`): the process ran at ~0.35–0.8× the full clock. That is likely E-core placement or P-cluster DVFS under other load; the cause is **NOT VERIFIED** (no `powermetrics` without sudo). Only `p_run1` ran at full clock, and its d = 768 cells (measured last) already show the drop (dot scalar 932 vs 832 ns). Separately, `scripts/bench-lock.sh` keys its lock on `$TMPDIR`, so sessions with different `TMPDIR`s don't share it. **For the architect:** concurrent agents' benchmarks may not be serialized.

- 2026-11-09 (gated re-measurement, blocked): `src/bin/kernels.rs` now prints a clock marker line (`marker start|end`: `l2sq_scalar`, d = 768, L1 block, 5 reps of ≥100 ms) at the start and end of each process. `scripts/v01-table.py` discards any run whose start or end marker median is more than 10% off 830 ns, and reports the kept/discarded counts. I started `scripts/bench.sh results/V-01 g 8 target/release/kernels` at 15:58:43 and stopped it at 16:18:48 after 20 minutes of waiting. The 1-minute load average never fell below 2.5 (it ranged 4.1–8.6, with StorageManagement at ~63% CPU), so no gated process ran and 0 were discarded. The numbers below are still the ungated ones from the review fixes, and the NEON 4-wide-loop decision has not been re-checked under the gate.

## Review

## Answer / Evidence
**Assembly** (disassembled from the benchmark binary itself; `scripts/v01-asm.sh` → `results/V-01/asm_summary.txt`, full listings in `results/V-01/asm/*.s`):
```
l2sq_scalar  instrs=25   vector_fp(.4s)=0   scalar_fp(s-reg fadd/fsub/fmadd)=2
dot_scalar   instrs=24   vector_fp(.4s)=0   scalar_fp(s-reg fadd/fsub/fmadd)=1
l2sq_auto    instrs=85   vector_fp(.4s)=8   scalar_fp(s-reg fadd/fsub/fmadd)=17
l2sq_neon    instrs=91   vector_fp(.4s)=13  scalar_fp(s-reg fadd/fsub/fmadd)=3
```
The scalar loop body is `ldr s1 / ldr s2 / fsub s1 / fmadd s0, s1, s1, s0 / subs / b.ne` (`asm/l2sq_scalar.s`). There is one element per iteration and no vector instruction anywhere, because LLVM may not reorder a strict f32 sum. The auto loop body is 4× `fsub.4s` + 4× `fmla.4s` over 64 B per iteration (`asm/l2sq_auto.s`). Its scalar `fadd`s are the 16 → 1 horizontal sum and the tail.

**Tests** (`results/V-01/tests.txt`): `all_versions_agree` checks d ∈ {1, 3, 7, 8, 23, 32, 100, 128, 384, 768} × 20 random pairs, within a summation-order tolerance. `exact_on_small_integers` requires bit-for-bit equality on the same d's. 7/7 tests pass.

**Table** (`results/V-01/table_p_run1.txt`). Each cell is the median (min–max) of 5 in-process reps of ≥100 ms each, from `p_run1`, the one new process that ran at full clock. The last column is the earlier harness (5 processes, full clock, `table_earlier_harness.txt`), included as the cross-process check. GB/s is at the median and counts the 4·d bytes of each base vector. **d = 768 rows: NOT REPRESENTATIVE** (the clock dropped during them; compare with the earlier-harness column). All other contended runs are kept but labelled **NOT REPRESENTATIVE** (`table_p.txt`, `table_p2.txt`, `table_p_noisy*.txt`).

| metric | d | kernel | L1 ns/dist | L1 GB/s | stream ns/dist | stream GB/s | earlier harness L1 / stream |
|---|---|---|---|---|---|---|---|
| l2sq | 32 | scalar | 14.02 (13.92-14.75) | 9.1 | 14.03 (14.02-14.09) | 9.1 | 14.11 / 14.79 |
| l2sq | 32 | auto | 4.25 (4.25-4.30) | 30.1 | 4.44 (4.36-4.50) | 28.8 | 4.32 / 4.47 |
| l2sq | 32 | neon | 3.31 (3.25-4.10) | 38.7 | 3.61 (3.52-4.29) | 35.5 | 3.36 / 6.95 |
| l2sq | 100 | scalar | 69.59 (69.31-70.12) | 5.7 | 70.02 (69.44-76.52) | 5.7 | – / – |
| l2sq | 100 | auto | 9.02 (8.95-9.35) | 44.4 | 9.37 (9.35-9.81) | 42.7 | – / – |
| l2sq | 100 | neon | 6.72 (6.71-6.73) | 59.5 | 9.05 (9.04-9.36) | 44.2 | – / – |
| l2sq | 128 | scalar | 91.00 (90.62-92.02) | 5.6 | 90.72 (90.47-90.81) | 5.6 | 90.57 / 90.63 |
| l2sq | 128 | auto | 10.02 (10.01-10.07) | 51.1 | 10.94 (10.84-11.10) | 46.8 | 10.03 / 10.91 |
| l2sq | 128 | neon | 7.94 (7.93-7.99) | 64.5 | 10.03 (9.98-10.06) | 51.0 | 7.93 / 10.33 |
| l2sq | 384 | scalar | 379.31 (378.33-380.45) | 4.0 | 381.07 (380.78-395.10) | 4.0 | 378.91 / 379.18 |
| l2sq | 384 | auto | 28.78 (28.77-28.87) | 53.4 | 31.22 (31.00-31.61) | 49.2 | 28.53 / 30.88 |
| l2sq | 384 | neon | 23.95 (23.91-24.29) | 64.1 | 29.94 (29.40-31.00) | 51.3 | 23.54 / 30.17 |
| l2sq | 768 | scalar | 836.12 (834.22-878.70) | 3.7 | 833.73 (831.98-844.36) | 3.7 | 831.85 / 839.50 |
| l2sq | 768 | auto | 55.49 (55.01-58.19) | 55.4 | 74.09 (69.67-77.14) | 41.5 | 53.40 / 60.23 |
| l2sq | 768 | neon | 62.68 (62.32-63.59) | 49.0 | 79.21 (74.39-80.16) | 38.8 | 47.53 / 60.60 |
| dot | 32 | scalar | 13.60 (13.59-13.62) | 9.4 | 13.68 (13.67-13.72) | 9.4 | 13.71 / 13.91 |
| dot | 32 | auto | 3.74 (3.73-3.85) | 34.2 | 3.82 (3.81-3.84) | 33.5 | 3.75 / 4.10 |
| dot | 32 | neon | 3.45 (3.38-3.70) | 37.1 | 4.02 (3.76-4.04) | 31.8 | 4.66 / 4.81 |
| dot | 100 | scalar | 69.29 (69.17-69.44) | 5.8 | 69.53 (69.34-71.55) | 5.8 | – / – |
| dot | 100 | auto | 7.22 (7.21-7.23) | 55.4 | 8.88 (8.81-9.25) | 45.0 | – / – |
| dot | 100 | neon | 5.80 (5.80-5.81) | 68.9 | 9.37 (9.32-9.52) | 42.7 | – / – |
| dot | 128 | scalar | 90.22 (89.91-90.39) | 5.7 | 90.15 (90.05-91.31) | 5.7 | 89.97 / 90.12 |
| dot | 128 | auto | 8.31 (8.26-8.40) | 61.6 | 9.79 (9.77-9.92) | 52.3 | 8.31 / 9.99 |
| dot | 128 | neon | 6.83 (6.80-6.83) | 75.0 | 10.04 (9.91-10.22) | 51.0 | 6.81 / 10.05 |
| dot | 384 | scalar | 375.42 (374.70-376.32) | 4.1 | 374.24 (373.90-375.07) | 4.1 | 374.63 / 375.86 |
| dot | 384 | auto | 23.72 (23.69-23.90) | 64.8 | 29.77 (29.54-31.07) | 51.6 | 23.25 / 29.89 |
| dot | 384 | neon | 22.67 (22.50-22.85) | 67.8 | 32.61 (32.35-33.81) | 47.1 | 20.22 / 29.73 |
| dot | 768 | scalar | 932.50 (893.63-989.54) | 3.3 | 878.04 (877.32-884.67) | 3.5 | 831.63 / 831.93 |
| dot | 768 | auto | 58.36 (56.06-59.10) | 52.6 | 78.62 (74.11-78.92) | 39.1 | 47.58 / 58.69 |
| dot | 768 | neon | 63.49 (61.04-64.20) | 48.4 | 85.91 (82.62-93.23) | 35.8 | 43.17 / 59.94 |

d = 100 has a second, cross-process measurement in `neon_ab_table.txt` (5 processes, all at full clock). There, l2sq auto/neon L1 is 8.93/6.82 ns and streaming 9.68/9.20 ns; dot auto/neon L1 is 7.44/5.98 ns and streaming 9.06/9.55 ns. Both measurements agree to within ~3%.

**NEON 4-wide loop: kept** (`results/V-01/neon_ab_table.txt`, d = 100, 25 reps each). With the loop vs without (`neon16`), in L1: l2sq 6.82 (per-run medians 6.72–6.99) vs 7.27 (6.95–7.55) ns, and dot 5.98 (5.79–6.07) vs 6.42 (6.26–6.63) ns. That is 6–7% faster, and the dot per-run ranges don't overlap. Streaming, the difference is within the noise (l2sq 9.20 vs 10.49, dot 9.55 vs 10.14, with overlapping per-run ranges).

**Where arithmetic stops being the bottleneck** (rows d ≤ 384 above, plus the earlier-harness column for d = 768).
- **Scalar is always arithmetic-bound.** L1 and stream are equal at every d (e.g. 379.3 vs 381.1 ns at d = 384), at only 3.7–9.4 GB/s. At d ≥ 100 that is ~0.7–1.1 ns per element: one dependent `fmadd` after another.
- **Once vectorized, memory takes over from d ≈ 100.** At d = 100–384 every SIMD kernel streams at 42–52 GB/s (9–10 ns per 100/128-d vector), and auto and NEON converge while streaming even though NEON is 1.05–1.34× faster in L1. So the ceiling is the memory system, not the arithmetic. These streaming kernels are the in-repo bandwidth evidence: ~50 GB/s single-threaded from a 128 MiB DRAM-resident buffer.
- **SIMD vs scalar:** 7.7–16.6× in L1 at d = 100–384 (e.g. 379.3 / 23.95 = 15.8×); 7.4–12.7× streaming; 3.3–4.2× at d = 32.
- **At d = 32, fixed per-call costs dominate** (the indirect call and the horizontal reduction): ~3.3–4.4 ns whether in L1 or streamed. The earlier "NEON is slower when streaming at d = 32" (6.95 ns) **did not survive re-measurement.** In `p_run1` NEON streams at 3.61 ns vs auto's 4.44, and in 13 of the 15 newer processes NEON/auto ≤ 1.0 for l2sq streaming at d = 32 even at reduced clock. It was an artifact of the earlier harness (a single short rep per cell), so I dropped the claim.
- **External comparisons, measured outside nanovec and NOT VERIFIED in nanovec:**
  - T-01's ~114 ns dependent DRAM load (`/Users/user/Projects/dbs/experiments/T-01/results/latency_p.txt`, `1GiB 1073741824 114.169 …`).
  - T-03's ≈45 GB/s single-thread scan of a resident 1 GiB `Vec` (`/Users/user/Projects/dbs/experiments/T-03/results/e3_timing.txt`, `heap_sum … GBps=45.33`).
  - Taken together, they suggest one dependent random DRAM access costs about as much as ~11 streamed 128-d distances. That gap matters to the HNSW hypothesis and needs a random-access benchmark in nanovec (A3).
- QoS: USER_INTERACTIVE was requested (rc=0) but did not keep the process at full clock on this loaded machine (`core_speed.txt`). Core placement per run is **NOT VERIFIED**.
