# src notes

## kernels.rs (V-01)
- **All three versions use fused multiply-add** (`f32::mul_add` / `vfmaq_f32`), so they differ only in vector width and summation order, not in rounding per term.
- **Why the scalar version stays scalar.** Without fast-math, Rust/LLVM must keep the one accumulator's additions in source order, and NEON has no in-order vector reduction. So LLVM cannot vectorize the loop. That is not just assumed: `results/V-01/asm/l2sq_scalar.s` shows one `ldr s / fsub s / fmadd s` per element and zero `.4s` instructions. Each element waits on the previous `fmadd`, so the loop is latency-bound, which is what "no SIMD" costs in practice.
- **Why the auto version vectorizes.** 16 independent partial sums (`[f32; 16]`) are a reordering the source already spells out, so LLVM maps them onto 4 × `float32x4` accumulators (`fsub.4s` + `fmla.4s`). The final 16 → 1 sum stays in source order (scalar `fadd`s), a fixed per-call cost that shows at small d.
- **NEON version.** The same 4 × 4-lane accumulators, plus a 4-wide loop before the scalar tail; the horizontal sum uses `vaddq` + `vaddvq`.
- `data::l2sq` (used for ground truth in V-00) is left unchanged: it is exact on SIFT's integer data whichever kernel is used, and changing it would change nothing in V-00's output.
- **Test tolerance:** `1e-5 · max(|result| or Σ|terms|, 1) · √d`, because only the summation order differs. A second test uses small-integer inputs, where every partial sum is exact, and requires bit-for-bit equality.
