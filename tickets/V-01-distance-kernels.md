# V-01: distance kernels (scalar, auto-vectorized, NEON)
Status: todo | Milestone: M1 | Depends on: V-00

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
- [ ] Tests pass; assembly excerpts saved in `results/V-01/` showing scalar vs vectorized code
- [ ] Table: kernel × d × (L1-resident | streaming), median of ≥5 runs, under the bench lock
- [ ] Answer states where arithmetic stops being the bottleneck and memory bandwidth takes over (compared with T-01: ~114 ns DRAM latency, measured bandwidth)

## Work log

## Review

## Answer / Evidence
