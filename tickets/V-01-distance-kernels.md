# V-01: distance kernels (scalar, auto-vectorized, NEON)
Status: done | Milestone: M1 | Depends on: V-00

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
- 2026-11-09 (first harness, superseded): 5 runs under `scripts/bench-lock.sh` (`scripts/v01-bench.sh p 5`, now `scripts/bench.sh results/V-01 p 5 target/release/kernels`); table kept as `dad979e:results/V-01/table_earlier_harness.txt`. AC power, Low Power Mode off before and after (`dad979e:results/V-01/power_p.txt`), with QoS USER_INTERACTIVE (rc=0). For contrast, one run (`scripts/v01-bench.sh e_background 1 taskpolicy -c background`, i.e. `scripts/bench-lock.sh taskpolicy -c background target/release/kernels > results/V-01/e_background_run1.txt`, first harness) came out 3–3.5× slower on scalar (`e_background_run1.txt`), so the main runs were not on clamped E-cores. That run is qualitative only (T-01: background clamping also lowers the clock).

- 2026-11-09 (review fixes):
  - **Harness.** Each cell now doubles its passes until one rep takes ≥100 ms (this calibration doubles as warm-up), then times 5 reps in the same process. `scripts/bench.sh <dir> <tag> <runs> <cmd...>` replaces `v00-gt-ladder.sh` and `v01-bench.sh` and saves the power state before and after. `scripts/v01-table.py` reports n, median (min–max), and GB/s at the median.
  - **Sweep.** Added d = 100. Kernel tests now also cover d = 7 and 23 (the 4-wide loop plus the scalar tail).
  - **`data::l2sq` removed.** `topk`, `recall_at_k` and `gt` use `kernels::l2sq_auto`. The 10K/100K ground truth is byte-identical, and the 1M `gt check` still gives recall 1.0 with 0/100,000 differing distances (`results/V-01/gt_sha256_l2sq_auto.txt`).
  - **NEON 4-wide loop A/B at d = 100.** Temporary `*_neon16` variants without the loop (`results/V-01/neon_ab.patch`, `scripts/bench.sh results/V-01 neon_ab 5 target/release/kernels`; all 5 processes at full clock). **Kept the loop:** see the Answer.
  - **The machine was contended.** The full sweep was run 4 times: 5 processes at 15:13 (`p_noisy_*`), 5 at 15:23 (`p_noisy2_*`), 5 at 15:39 (`p_*`) and 10 at 15:45 (`p2_*`). AC power and Low Power Mode off throughout (`power_*.txt`). The latency-bound `l2sq_scalar` at d = 768 tracks the core clock only. It was ~830 ns in the first harness, but in 14 of the 15 newer `p`/`p2` processes it ran at 1000–2450 ns (`results/V-01/core_speed.txt`): the process ran at ~0.35–0.8× the full clock. That is likely E-core placement or P-cluster DVFS under other load; the cause is **NOT VERIFIED** (no `powermetrics` without sudo). Only `p_run1` ran at full clock, and its d = 768 cells (measured last) already show the drop (dot scalar 932 vs 832 ns). Separately, `scripts/bench-lock.sh` keys its lock on `$TMPDIR`, so sessions with different `TMPDIR`s don't share it. **For the architect:** concurrent agents' benchmarks may not be serialized.

- 2026-11-09 (gated re-measurement, blocked): `src/bin/kernels.rs` now prints a clock marker line (`marker start|end`: `l2sq_scalar`, d = 768, L1 block, 5 reps of ≥100 ms) at the start and end of each process. `scripts/v01-table.py` discards any run whose start or end marker median is more than 10% off 830 ns, and reports the kept/discarded counts. I started `scripts/bench.sh results/V-01 g 8 target/release/kernels` at 15:58:43 and stopped it at 16:18:48 after 20 minutes of waiting. The 1-minute load average never fell below 2.5 (it ranged 4.1–8.6, with StorageManagement at ~63% CPU), so no gated process ran and 0 were discarded. The numbers below are still the ungated ones from the review fixes, and the NEON 4-wide-loop decision has not been re-checked under the gate.

- 2026-11-09 (gated re-measurement, after a5577b6 relaxed the load gate to < 6):
  - **Commands.** `scripts/bench.sh results/V-01 g1 8 target/release/kernels`. Then the A/B: `scripts/bench.sh results/V-01 ab1 8 <kernels_ab>`, where `kernels_ab` is built from `results/V-01/neon_ab.patch` (temporary `*_neon16` variants, d = 100 only) and copied out of `target/` so the two binaries couldn't clash.
  - **Gate.** Each batch ran through a loop that is now committed as `scripts/v01-gated.sh` (`scripts/v01-gated.sh g target/release/kernels` and `scripts/v01-gated.sh ab <kernels_ab>`), which stops once ≥5 processes pass the marker, or after 40 attempts. Both stopped after the first batch of 8. Main sweep: **7 kept, 1 discarded** (`g1_run6`, end marker 1012.9 ns). A/B: **8 kept, 0 discarded** (`table_g.txt`, `table_ab.txt`). AC power, Low Power Mode off, and the load at each run start are in `power_g1.txt` and `power_ab1.txt`.
  - **Clean-up.** I deleted the superseded ungated raw files (`p_*`, `p2_*`, `p_noisy*`, `core_speed.txt`, the first `neon_ab_*`); they remain in commit dad979e.

- 2026-11-09 (during V-02): `scripts/v01-gated.sh <prefix> <cmd>` was generalized to `scripts/gated.sh results/V-01 <prefix> <cmd>`, with the same loop and gate. The bench helpers (`reps`, `kernel_cell`, `print_marker`, `request_p_cores`) moved from `src/bin/kernels.rs` into `src/bench.rs` unchanged.

- 2026-11-10 (during V-02 review): `scripts/v01-table.py` was deleted. The `results/V-01/table_*.txt` files were produced by it as of b970ea2 (`git show b970ea2:scripts/v01-table.py`). `scripts/table.py` is the one maintained table script.

## Review
- Round 1 (97f71d2): correctness FAIL (d=32 NEON rows didn't reproduce: 5–10 ms cells, one sample per process; d=7/23 tail path untested); simplicity FAIL (external T-01/T-03 numbers uncited, unexercised NEON 4-wide loop, 4th l2sq copy, clever/duplicated scripts, background command unrecorded).
- Architect: NEON 4-wide loop kept only if it helps at d=100 (GloVe); new rules (≥100 ms cells, in-process repeats, repo-local lock, load gate, clock marker). Found that 14/15 re-runs had landed on E-cores under system load (StorageManagement, mediaanalysisd); relaxed the load gate to 6 with the clock marker as the real gate.
- Round 2–3 (dad979e, b71099b, f7081b9): correctness PASS (reviewer reproduced d=32 and d=128 within 2%; order-alternated A/B gives neon/neon16 = 0.872 at d=100); simplicity FAIL on small cleanups.
- Round 4 (b970ea2): simplicity PASS. Architect applied the optional `n=8` simplification in v01-gated.sh.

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

**Table** (`results/V-01/table_g.txt`). 7 marker-gated processes × 5 in-process reps of ≥100 ms each, n = 35 per cell. Median (min–max); GB/s is at the median and counts the 4·d bytes of each base vector. QoS was USER_INTERACTIVE, and both of each process's clock markers were within 10% of 830 ns.

| metric | d | kernel | L1 ns/dist, median (min-max) | L1 GB/s | stream ns/dist, median (min-max) | stream GB/s |
|---|---|---|---|---|---|---|
| l2sq | 32 | scalar | 13.93 (13.87-14.28) | 9.2 | 14.05 (13.94-14.67) | 9.1 |
| l2sq | 32 | auto | 4.27 (4.25-4.87) | 30.0 | 4.32 (4.30-4.42) | 29.6 |
| l2sq | 32 | neon | 3.49 (3.26-3.80) | 36.7 | 3.72 (3.46-4.35) | 34.4 |
| l2sq | 100 | scalar | 69.77 (69.29-94.80) | 5.7 | 69.80 (69.55-84.48) | 5.7 |
| l2sq | 100 | auto | 8.94 (8.89-10.91) | 44.7 | 9.35 (9.29-12.06) | 42.8 |
| l2sq | 100 | neon | 6.72 (6.71-7.13) | 59.5 | 8.89 (8.81-9.22) | 45.0 |
| l2sq | 128 | scalar | 90.37 (90.17-320.74) | 5.7 | 90.61 (90.23-123.54) | 5.7 |
| l2sq | 128 | auto | 10.03 (10.01-11.31) | 51.0 | 10.81 (10.66-20.07) | 47.4 |
| l2sq | 128 | neon | 7.95 (7.92-8.85) | 64.4 | 10.01 (9.73-13.33) | 51.2 |
| l2sq | 384 | scalar | 378.28 (377.48-393.96) | 4.1 | 379.98 (378.16-400.17) | 4.0 |
| l2sq | 384 | auto | 28.60 (28.52-28.96) | 53.7 | 30.70 (30.44-43.70) | 50.0 |
| l2sq | 384 | neon | 23.53 (23.50-24.71) | 65.3 | 29.30 (28.82-43.51) | 52.4 |
| l2sq | 768 | scalar | 831.51 (829.82-1320.23) | 3.7 | 832.61 (830.76-956.04) | 3.7 |
| l2sq | 768 | auto | 53.46 (53.34-55.13) | 57.5 | 59.72 (58.98-68.09) | 51.4 |
| l2sq | 768 | neon | 47.58 (47.43-54.02) | 64.6 | 58.91 (57.69-75.10) | 52.1 |
| dot | 32 | scalar | 13.67 (13.60-27.34) | 9.4 | 13.73 (13.67-20.64) | 9.3 |
| dot | 32 | auto | 3.75 (3.73-8.27) | 34.1 | 3.82 (3.80-8.43) | 33.5 |
| dot | 32 | neon | 4.01 (3.08-12.59) | 32.0 | 4.19 (3.62-7.89) | 30.6 |
| dot | 100 | scalar | 68.95 (68.70-92.93) | 5.8 | 69.19 (68.93-87.70) | 5.8 |
| dot | 100 | auto | 7.22 (7.20-7.42) | 55.4 | 8.80 (8.66-10.81) | 45.5 |
| dot | 100 | neon | 5.81 (5.79-5.92) | 68.8 | 9.35 (9.27-13.52) | 42.8 |
| dot | 128 | scalar | 90.63 (89.87-99.87) | 5.6 | 90.26 (89.90-102.95) | 5.7 |
| dot | 128 | auto | 8.28 (8.25-8.48) | 61.8 | 9.67 (9.51-10.49) | 53.0 |
| dot | 128 | neon | 6.82 (6.80-7.00) | 75.1 | 9.87 (9.75-10.27) | 51.9 |
| dot | 384 | scalar | 375.73 (374.68-390.85) | 4.1 | 376.03 (375.08-398.41) | 4.1 |
| dot | 384 | auto | 23.23 (23.19-24.93) | 66.1 | 29.12 (28.75-34.94) | 52.7 |
| dot | 384 | neon | 20.26 (20.21-24.98) | 75.8 | 29.22 (28.82-59.06) | 52.6 |
| dot | 768 | scalar | 830.17 (826.85-1269.31) | 3.7 | 830.80 (827.51-971.91) | 3.7 |
| dot | 768 | auto | 47.68 (47.53-58.11) | 64.4 | 58.38 (57.50-66.58) | 52.6 |
| dot | 768 | neon | 43.38 (43.17-46.16) | 70.8 | 58.96 (57.57-85.43) | 52.1 |

These gated medians agree with the earlier full-clock harness (`dad979e:results/V-01/table_earlier_harness.txt`) to within 4% in every cell at d ≥ 100. At d = 32 the earlier harness was off by up to 14% (dot NEON L1 4.66 vs 4.01 ns) and by 1.9× for l2sq NEON streaming (6.95 vs 3.72 ns); those were artifacts of its single short rep per cell.

**NEON 4-wide loop: kept.** Gated A/B at d = 100: 8/8 processes kept (`table_ab.txt`). Per-process ratios of NEON with the loop to NEON without it (`neon_ab_paired.txt`):
- l2sq L1: 0.90–0.95 in 7 of 8 processes; the outlier is 1.15. Pooled medians are 6.95 vs 7.38 ns.
- l2sq streaming: 0.90–0.98 in 8 of 8; 9.57 vs 10.37 ns.
- dot L1: 0.94–0.98 in 7 of 8; 6.11 vs 6.34 ns.
- dot streaming: 0.81–0.98 in 7 of 8.

That is a 3–7% gain for 5 lines per kernel.

**Where arithmetic stops being the bottleneck.**
- **Scalar is always arithmetic-bound.** L1 and stream are equal at every d (e.g. 831.5 vs 832.6 ns at d = 768), at only 3.7–9.4 GB/s. At d ≥ 100 that is ~0.7–1.1 ns per element: one dependent `fmadd` after another.
- **Once vectorized, memory takes over from d ≈ 100.** At d = 100–768 every SIMD kernel streams at 42.8–52.7 GB/s (8.8–10.8 ns per 100- or 128-d vector). Auto and NEON converge while streaming even though NEON is 1.10–1.33× faster in L1, so the ceiling is the memory system. These numbers are the in-repo bandwidth evidence: ~50 GB/s single-threaded from a 128 MiB DRAM-resident buffer.
- **SIMD vs scalar:** 7.8–19.1× in L1 and 7.4–14.2× streaming at d = 100–768; 3.3–4.0× at d = 32.
- **At d = 32, fixed per-call costs dominate** (the indirect call and the horizontal reduction): 3.5–4.3 ns whether in L1 or streamed. NEON is not slower when streaming (l2sq 3.72 vs auto 4.32 ns), so the earlier claim was a harness artifact. For dot at d = 32, NEON and auto are within noise (4.01 vs 3.75 ns, NEON range 3.08–12.59).
- **External comparisons, measured outside nanovec and NOT VERIFIED in nanovec:**
  - T-01's ~114 ns dependent DRAM load (`/Users/user/Projects/dbs/experiments/T-01/results/latency_p.txt`, `1GiB 1073741824 114.169 …`).
  - T-03's ≈45 GB/s single-thread scan of a resident 1 GiB `Vec` (`/Users/user/Projects/dbs/experiments/T-03/results/e3_timing.txt`, `heap_sum … GBps=45.33`).
  - Together they suggest one dependent random DRAM access costs about as much as ~11 streamed 128-d distances. A random-access benchmark in nanovec (A3) has to verify that.
- QoS: USER_INTERACTIVE was requested (rc=0). It isn't a guarantee, so the clock-marker gate is what keeps only P-core-speed processes. Physical core placement is **NOT VERIFIED**.
