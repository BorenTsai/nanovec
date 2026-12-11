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

## Work log
- 2026-12-10 (implementer; design, scripts and untimed trial recordings on battery with other agents' work running, so every trial number is **NOT REPRESENTATIVE**; no Rust source changed):
  - **Events.** `results/V-26/events.txt` dumps the M2's event database with each event's counter mask. Two fixed counters and eight configurable ones; most retired (`_NONSPEC`) events fit only counters 5–7, so one package holds at most three of them. No L2, SLC or DRAM event exists, no load-latency event and no prefetch event.
  - **Package** `scripts/v26-pmc10.instrpkg` (V-18's, ten events): cycles, instructions, retired L1D load misses, retired branch mispredicts, retired store memory-order violations, all L1D load misses, load-unit uops, dispatch-stall cycles, dispatch bubbles and data page walks.
    - 1 ms samples as in V-18. At 10 ms, 1,053 of 1,593 T = 4 intervals changed core and were dropped (`results/V-26/pretrial/rate10ms-flat-n100000_cells.txt`).
    - No user call stacks (nothing reads them; it records without them).
    - A first package with `INST_SIMD_LD` in place of the memory-order event was swapped after one pass: instructions per row already show whether every thread does the whole scan.
  - **Scripts.** `scripts/v26-record.sh <dir> <tag> <binary> <args…>` is `v18-record.sh` for any binary. `scripts/v18-cells.py` now reads `throughput` and `attrindex` lines and pairs samples per thread; for `threads=` lines it counts worker threads only. Details in `scripts/NOTES.md`.
    - V-18's four `_cells.txt` were regenerated: every number is identical, only the label column now holds the whole label (checked with `diff` on columns 2 onward).
    - The TOC regex no longer depends on attribute order.
    - Samples are `.gitignore`d: the 1M HNSW trial's are 101 MB gzipped (747K samples, build included).
  - **No narrow mode needed.** `throughput` already takes `1,4`. `attrindex` at 1M runs 163 s, most of it (~104 s by arithmetic, not measured) in the 0.01% column cells, which are the cells needed. HNSW's build cannot be skipped without a saved graph.
  - **Code identity for mechanism 3** (`results/V-26/asm_select_branchless.txt`): `attrindex` has one ts instance of `select_branchless`, a 10-instruction loop with exactly two call sites, one in each of two `row_cell` closures. So find alone and find inside pre-filter run the same machine code at the same address, and loop layout or alignment cannot differ.
  - **Testability:**
    1. **Flat above 64 GB/s: not testable.** Sharing would happen in the shared L2 or SLC, and no event sees either. L1D is per core, so L1 refills per row cannot show sharing, and unchanged refills would not mean an accounting artifact (prediction 1's dichotomy does not hold). The recording can only show that each thread does the whole scan (equal instructions per row) and how L1 misses and stalls change.
    2. **HNSW prefetch at T = 4: partly testable.** Page walks per distance: yes. Load latency: no event; dispatch-stall cycles are a proxy, not a latency. Dropped and late prefetches cannot be told apart. Retired L1D demand misses per distance show whether prefetched lines still arrive before use.
    3. **Find alone vs in pre-filter: testable.** Instructions, mispredicts, L1D misses, front-end bubbles, dispatch stalls and memory-order violations; layout is excluded above.
  - **Trials** (`results/V-26/trial-*`; summaries, stamped stdout, TOC and power committed):
    - **Flat 100K, T = 1 / 4** (`trial-flat-n100000_*`): T = 4 read 96–101 GB/s at p_share 0.83–0.84, so the effect shows at 100K. Per row: instructions 200.8 / 199.2 (equal), retired L1D misses 2.04 / 7.38, dispatch stalls 4.9 / 9.8; coverage 0.978 / 0.935.
    - **HNSW 1M, T = 1 / 4** (`trial-hnsw-n1000000_*`; build 751 s, load ~6, T = 4 p_share 0.80–0.92):
      - Cycles per query with prefetch rose +50% at T = 4 (242.6K → 363.9K), against +20% without (505.7K → 606.0K). So the effect shows in the trial. The 100K pass (`pretrial/callstack-hnsw-n100000_*`, earlier package) showed only +29% against +17% at ef 40, so the final runs stay at 1M.
      - At T = 1 (clean), prefetch cut retired L1D misses per distance from 29.5 to 19.2 and dispatch stalls from 210 to 28 cycles; page walks stayed at 0.85–0.88 per distance.
      - **T = 4 is contaminated:** instructions per query were 2.2× their T = 1 value (938K against 423K), and threads changed core at most ticks (coverage 0.26–0.28). Per-core counters include other work that ran between samples, so T = 4 counts in this trial are not used. On an exclusive machine the same check (T = 4 instructions per query within ~2% of T = 1) is the gate.
    - **attrindex 100K** (`trial-attrindex-n100000_*`; p_share ≥ 0.995 in the cells used):
      - At 0.01%, per matching row: find alone 16,883 cycles, the pre-filter 14,873.
      - Instructions are equal (100,042 against 100,324, the scan adding ~300). Mispredicts are 0.1 against 1.1, memory-order violations 0.00 against 0.25 and L1D misses 4.8 against 42.2; the scan adds all of these, find alone less.
      - Dispatch-stall cycles differ by 2,148 (4,323 against 2,175), about the whole 2,011-cycle gap.
      - At 1% the same holds: find alone costs 21 cycles more than the find inside pre-filter (163.8 against 428.0 − 285.2 = 142.8 by V-22's subtraction), and stalls differ by 20. The 0.1% window had low coverage (0.58) and is not used.
      - So prediction 3 (instructions or mispredicts) misses in the trial; the gap is back-end dispatch back-pressure, cause beyond that **NOT VERIFIED**.
      - The Mac slept for 975 s during the end rest, after the last cell (`pmset -g log`: DarkWake on battery). Queued runs need `caffeinate`, which `bench.sh` provides.
  - **Final recordings** (exclusive machine, AC, after V-28; build `cargo build --release` at this branch's head first; each `bench.sh` call checks AC and load, takes the bench lock and keeps the Mac awake):
    ```
    scripts/bench.sh results/V-26 rec-hnsw-n1000000-r1 1 scripts/v26-record.sh results/V-26 hnsw-n1000000-r1 target/release/throughput sift 1000000 1000 hnsw 1,4
    scripts/bench.sh results/V-26 rec-hnsw-n1000000-r2 1 scripts/v26-record.sh results/V-26 hnsw-n1000000-r2 target/release/throughput sift 1000000 1000 hnsw 1,4
    scripts/bench.sh results/V-26 rec-attrindex-n100000-r1 1 scripts/v26-record.sh results/V-26 attrindex-n100000-r1 target/release/attrindex sift 100000
    scripts/bench.sh results/V-26 rec-attrindex-n100000-r2 1 scripts/v26-record.sh results/V-26 attrindex-n100000-r2 target/release/attrindex sift 100000
    scripts/bench.sh results/V-26 rec-attrindex-n1000000-r1 1 scripts/v26-record.sh results/V-26 attrindex-n1000000-r1 target/release/attrindex sift 1000000
    scripts/bench.sh results/V-26 rec-attrindex-n1000000-r2 1 scripts/v26-record.sh results/V-26 attrindex-n1000000-r2 target/release/attrindex sift 1000000
    ```
    - **Estimate, NOT VERIFIED** (V-10/V-22 exclusive wall times plus ~1 min of export and parsing per run, as in the trials): HNSW ~11 min each (555 s build), attrindex ~2 min at 100K and ~4 min at 1M. About 35 min plus `bench.sh` load waits. Disk: ~100 MB of ignored samples per HNSW run.
    - Analysis gates: markers within 10% of 830 ns; T = 4 instructions per query within ~2% of T = 1; coverage near 1.
  - **For the architect:**
    1. Mechanism 1: keep the optional flat recording (descriptive), or drop it. Testing sharing needs a no-counter control (threads scanning from staggered start rows, or one copy of the base per thread) in a follow-up ticket.
    2. Samples stay out of git (101 MB per 1M HNSW run); only summaries are committed.
    3. Accept the regenerated V-18 `_cells.txt` (label column only).
    4. Mechanism 3 is recorded at 100K and 1M (the V-22 gap is 11–12% at 100K, 5–7% at 1M).
- **Architect decisions (2026-12-11):**
  1. **Mechanism 1 is not testable with the available events; the flat recording is dropped** (removed from the command list above). A no-counter control, with threads scanning from staggered start rows, is a possible future ticket; not filed.
  2. **Samples stay out of git;** only summaries are committed.
  3. **V-18's regenerated `_cells.txt` are accepted** (same numbers, full labels).
  - Next: the six recordings above run in the queue after V-28, once its build gate opens for `cargo build --release` on this branch.
