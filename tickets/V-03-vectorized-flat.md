# V-03: vectorized (pull, batch at a time) engine + Flat search
Status: todo | Milestone: M1 | Depends on: V-02

## Question
How much faster is batch-at-a-time pull execution than volcano on the same plan, and why?

## Refined
- `src/exec/vectorized.rs`: `fn next_batch(&mut self) -> Option<Batch>`. A `Batch` is a contiguous block of vectors plus ids, and distances are computed as a column. Batch size is a runtime parameter.
- The same plan and kernels as V-02. Batch size 1 should behave close to volcano; show this as a sanity check.
- Batch-size sweep: 1, 16, 256, 1024, 4096, 16384, 65536. Compare against cache sizes: P-core L1d 128 KiB, L2 ~6 MiB effective (T-01). One SIFT vector is 512 B.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Batch-size sweep at 100K and 1M, with the optimum explained using cache sizes
- [ ] Speedup over V-02 per rung, split into kernel effect vs execution-model effect

## Work log

## Review

## Answer / Evidence
