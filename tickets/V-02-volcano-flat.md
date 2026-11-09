# V-02: volcano (pull, one row at a time) engine + Flat search
Status: todo | Milestone: M1 | Depends on: V-01

## Question
What does the classic iterator model cost per row on a vector scan?

## Refined
- `src/exec/volcano.rs`: `trait Operator { fn next(&mut self) -> Option<Row> }`, with Scan, Distance(query, kernel) and TopK(k). Each row is one vector (an id plus a slice). Operators are boxed (`Box<dyn Operator>`), as in the classic model; that dynamic dispatch per row is part of what we measure.
- A Flat search plan: `TopK(Distance(Scan))`.
- Timing harness in `src/bench.rs`: QPS, per-query latency p50/p99, recall@10 (must be 1.0 for Flat).
- Run 10K → 100K → 1M (SIFT), with 1,000 queries. If 1M takes too long, the ticket states the sample size used.

## Acceptance criteria
- [ ] recall@10 = 1.0 at every rung (Flat search is exact)
- [ ] ns per row and QPS per rung saved in `results/V-02/`
- [ ] The NEON and scalar kernels both run under volcano, so the kernel effect can be separated from the model effect

## Work log

## Review

## Answer / Evidence
