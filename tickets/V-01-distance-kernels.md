# V-01: distance kernels (scalar, auto-vectorized, NEON)
Status: in-review | Milestone: M1 | Depends on: V-00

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
- 2026-11-09: Conditions. **L1:** a 32 KiB block of SIFT rows (8192/d rows) plus the query, repeated until 64 Mi floats are processed. That fits the 128 KiB P-core L1d with room to spare (also the 64 KiB E-core L1d). **Stream:** the first 262,144 SIFT base rows = **128 MiB** of contiguous f32, re-cut into rows of d. That is 8× the 16 MiB P-cluster L2 and beyond the ~6–8 MiB where T-01 saw the L2 plateau end, so it is DRAM-resident (pre-touched, one untimed warm-up pass, then 2 timed passes). For d ≠ 128 the rows aren't real SIFT vectors, but the arithmetic doesn't care.
- 2026-11-09: 5 runs under `scripts/bench-lock.sh` (`scripts/v01-bench.sh p 5`). AC power, Low Power Mode off before and after (`results/V-01/power_p.txt`), with QoS USER_INTERACTIVE (rc=0). For contrast, one run under `taskpolicy -c background` came out 3–3.5× slower on scalar (`e_background_run1.txt`), so the main runs were not on clamped E-cores. That run is qualitative only (T-01: background clamping also lowers the clock).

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

**Tests** (`results/V-01/tests.txt`): `all_versions_agree` checks d ∈ {1, 3, 8, 32, 100, 128, 384, 768} × 20 random pairs, within a summation-order tolerance. `exact_on_small_integers` requires bit-for-bit equality on the same d's. 7/7 tests pass.

**Table**: median (min–max in `results/V-01/table_p.txt`) of 5 runs, P-core QoS, AC power, Low Power Mode off. GB/s counts the 4·d bytes of each base vector.

| metric | d | kernel | L1 ns/dist | L1 GB/s | stream ns/dist | stream GB/s |
|---|---|---|---|---|---|---|
| l2sq | 32 | scalar | 14.11 | 9.1 | 14.79 | 8.7 |
| l2sq | 32 | auto | 4.32 | 29.7 | 4.47 | 28.6 |
| l2sq | 32 | neon | 3.36 | 38.1 | 6.95 | 18.4 |
| l2sq | 128 | scalar | 90.57 | 5.7 | 90.63 | 5.7 |
| l2sq | 128 | auto | 10.03 | 51.0 | 10.91 | 46.9 |
| l2sq | 128 | neon | 7.93 | 64.6 | 10.33 | 49.5 |
| l2sq | 384 | scalar | 378.91 | 4.0 | 379.18 | 4.0 |
| l2sq | 384 | auto | 28.53 | 53.8 | 30.88 | 49.8 |
| l2sq | 384 | neon | 23.54 | 65.2 | 30.17 | 50.9 |
| l2sq | 768 | scalar | 831.85 | 3.7 | 839.50 | 3.7 |
| l2sq | 768 | auto | 53.40 | 57.5 | 60.23 | 51.0 |
| l2sq | 768 | neon | 47.53 | 64.6 | 60.60 | 50.7 |
| dot | 32 | scalar | 13.71 | 9.3 | 13.91 | 9.2 |
| dot | 32 | auto | 3.75 | 34.1 | 4.10 | 31.2 |
| dot | 32 | neon | 4.66 | 27.5 | 4.81 | 26.6 |
| dot | 128 | scalar | 89.97 | 5.7 | 90.12 | 5.7 |
| dot | 128 | auto | 8.31 | 61.6 | 9.99 | 51.2 |
| dot | 128 | neon | 6.81 | 75.2 | 10.05 | 50.9 |
| dot | 384 | scalar | 374.63 | 4.1 | 375.86 | 4.1 |
| dot | 384 | auto | 23.25 | 66.0 | 29.89 | 51.4 |
| dot | 384 | neon | 20.22 | 76.0 | 29.73 | 51.7 |
| dot | 768 | scalar | 831.63 | 3.7 | 831.93 | 3.7 |
| dot | 768 | auto | 47.58 | 64.6 | 58.69 | 52.4 |
| dot | 768 | neon | 43.17 | 71.2 | 59.94 | 51.2 |

**Where arithmetic stops being the bottleneck.**
- **Scalar is always arithmetic-bound.** L1 and stream are identical at every d (e.g. 831.9 vs 839.5 ns at d = 768), at only 3.7–9 GB/s. At large d it costs ~1.08 ns per element, one dependent `fmadd` after another. More memory bandwidth would not help it at all.
- **Once vectorized (auto or NEON), memory takes over from d ≥ 128 when streaming.** Every SIMD kernel lands at 47–52 GB/s and 10–11 ns per 128-d vector. Auto and NEON stop differing even though they differ by 1.1–1.3× in L1, so the ceiling is the memory system, not the arithmetic. That ceiling matches T-03's single-thread scan of a resident 1 GiB `Vec` (≈45 GB/s). In L1 the same kernels consume 51–76 GB/s, so they could process data 1.1–1.5× faster than DRAM delivers it.
- **SIMD vs scalar:** 13–19× in L1 and 13–14× streaming at d = 384–768; 3–4× at d = 32.
- **At d = 32, fixed per-call costs dominate, not arithmetic or memory.** The indirect call and the 16 → 1 reduction keep auto at ~4 ns whether the data is in L1 or streamed. NEON l2sq streaming at d = 32 is slower and noisier than auto (6.95 ns, 6.59–7.26, vs 4.47) even though NEON is faster in L1. Cause **NOT VERIFIED** (no hardware counters without sudo).
- **Against T-01's ~114 ns DRAM latency:** a sequential scan reads a 128-d vector every ~10 ns because the prefetcher overlaps the misses. One dependent random DRAM access costs about 11 distance computations' worth of time. This is the gap the HNSW pointer-chasing hypothesis (PLAN §3) depends on. In this ticket it is inferred from two separate measurements: **NOT VERIFIED as a random-access distance benchmark**, which belongs to A3.
- QoS: the P-core placement is inferred from QoS USER_INTERACTIVE (rc=0) and the 3× gap to the background-clamped run. The actual core per run is **NOT VERIFIED** (macOS doesn't expose it without counters).
