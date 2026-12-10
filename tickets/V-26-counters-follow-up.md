# V-26: hardware counters for three open mechanisms (M3 follow-up)
Status: todo | Milestone: M3 | Depends on: V-18, V-10, V-22

## Question
Three results are measured but unexplained. Can V-18's counter package (Instruments, no sudo) explain them?
1. **V-10:** flat scans on 4 threads read 88–102 GB/s of rows, above V-05's ~64 GB/s ceiling. Shared lines in the system-level cache, or something else?
2. **V-10:** HNSW with neighbour prefetch stops scaling at 4 threads (cycles per query +63–65%). Memory-level parallelism exhausted, or prefetches dropped?
3. **V-22:** finding matches alone costs 5–12% more than the same find inside a full pre-filter, at equal clock and p_share.

## Refined
- Re-run only the cells involved (V-10's throughput binary at T = 1 / 4; V-22's find and pre-filter cells), recorded with V-18's package; save the trace summaries.
- Use only events V-18 found available (the M2 exposes no L2 or DRAM miss event); say which mechanism each event can and cannot test.

## Predictions (architect, before any code)
1. Flat at T = 4 shows fewer L1/L2 refills per row than T = 1 if threads share lines in a shared cache; if refills per row are unchanged, the excess is a GB/s accounting artifact.
2. HNSW + prefetch at T = 4 shows more page walks and longer load latency per distance than at T = 1: the TLB and memory queues, not the prefetches, saturate.
3. Find-alone shows more instructions or branch mispredictions per row than the find inside pre-filter (code alignment or loop layout), not more misses.

## Acceptance criteria
- [ ] Trace summaries in `results/V-26/`, with the exact recording commands
- [ ] Answer: for each mechanism, explained / ruled out / not testable with the available events
