# V-18: hardware counters without sudo (spike)
Status: todo | Milestone: M2 | Depends on: V-14

## Question
Can we read cache, TLB and branch counters for our own processes without sudo? Several mechanisms are NOT VERIFIED only because we can't see misses:
- V-14's extra 42% over the pointer-chase latency (TLB misses vs line streaming);
- V-09's distances that cost less than V-14's random reads (cache hits vs overlapping reads);
- V-03's batch-1 overhead;
- V-15's dearer tail rows.

## Refined
- Time box: one hour, no sudo. Try Instruments' CPU Counters recorded with `xctrace`, or the counter APIs it uses, on one V-14 binary.
- If it works: L1D and L2 misses and DTLB misses for V-14's contiguous, random and dependent cells at 1M, saved under `results/V-18/`.
- If it doesn't: record the exact commands and errors, and close.

## Acceptance criteria
- [ ] Counters for V-14's cells, or a documented negative result
- [ ] Answer: which of the open mechanisms the counters can now settle
