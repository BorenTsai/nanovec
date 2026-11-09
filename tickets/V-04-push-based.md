# V-04: push-based engine
Status: todo | Milestone: M1 | Depends on: V-03

## Question
Does reversing control flow (the source pushes into the consumers, instead of the root pulling) change anything for vector scans, at row and at batch granularity?

## Refined
- `src/exec/push.rs`: operators implement `fn push(&mut self, rows: &[Row])` (or the batch equivalent), and the scan drives the pipeline. A chunk of 1 = push one row at a time; a chunk of N = push batches. Reuse the Batch type from V-03 rather than inventing a new one.
- Compare against volcano (pull, rows) and vectorized (pull, batches) at matched granularity, so pull vs push is the only difference.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Matched-granularity comparison table (pull/push × row/batch) at 100K and 1M
- [ ] Answer: when, if ever, push vs pull matters for this plan, and what would make it matter, e.g. pipelines that branch out (that last part is reasoning, labelled as such)

## Work log

## Review

## Answer / Evidence
