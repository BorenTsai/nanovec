# V-26: hardware counters for three open mechanisms (M3 follow-up)
Status: done | Milestone: M3 | Depends on: V-18, V-10, V-22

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
- [x] Trace summaries in `results/V-26/`, with the exact recording commands
- [x] Answer: for each mechanism, explained / ruled out / not testable with the available events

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
- 2026-12-22 (implementer; text and Python over the summaries only, a timed queue running):
  - **Recordings** (queue 15, binaries be7c5a2, 14:12–14:42): the six Work-log commands. `v26-record.sh` wrote every `_cells.txt` during the queue; the summaries, stamped stdout, TOC (device name and UUID scrubbed on commit) and power files are committed, the samples are not.
  - **Tables:** `results/V-26/hnsw_t1_vs_t4.txt` (`scripts/v26-hnsw.py`) and `results/V-26/find_alone_vs_prefilter.txt` (`scripts/v26-find.py`), each headed by its command. Answer drafted; status review.

## Review
- 2026-12-22, Answer (correctness): FAIL on wording only; every number reproduced. The five required fixes were applied as given: the all-misses event is not only retired, and wrong-path loads are not excluded; "2–6% with prefetch"; more page walks ruled out, but not the cost of each walk; the find gap reproduced in sign, at 1M not in size; dispatch bubbles named by their event. The optional notes were applied too: low-p_share reps and dropped intervals counted, cycle rises by ef, the 10% cell size per scale, NOTES wording.
- Status: done (architect).

## Answer / Evidence
**Runs.** Queue 15 (2026-12-22, binaries be7c5a2), the six commands in the Work log: HNSW at 1M ×2, attrindex at 100K ×2 and 1M ×2.
- All six ran on AC with Low Power Mode off, 1-minute load 1.9–3.9 (`power_rec-*.txt`, `*_power.txt`). Clock markers were 807–850 ns, all within 10% of 830. The HNSW builds took 552–560 s.
- **Gate** (equal work at T = 1 and T = 4): instructions per query at T = 4 are within −1.6% to +1.3% of T = 1 in all 8 HNSW pairs (`hnsw_t1_vs_t4.txt`). Coverage is 0.91–1.10. T = 4 p_share is ≥ 0.999 except five reps at 0.870–0.986 (r1 ef 40 without prefetch; ef 80 without prefetch in both runs). They stay in both the medians and the windows; with only reps ≥ 0.999, the r2 ef 80 rise without prefetch is +15.8%. Cross-core intervals dropped: 521 and 265 in those r1 ef 40 and r2 ef 80 cells, ≤ 11 elsewhere in HNSW and ≤ 218 in attrindex.
- **Sampling cost.** The binary's own cycles per query under recording are within −2.0% to +3.5% of the V-10 exclusive medians quoted in V-10's Answer (six HNSW cells). Find alone at 1M and 0.01% costs 16,525 / 15,298 cycles per matching row, against V-22's 15,630.
- Counts per distance or per matching row are (events / cycles) in each cell's window × the binary's cycles (`scripts/NOTES.md`).

**1. Flat above 64 GB/s at T = 4: not testable with the available events.** The M2 has no L2, SLC or DRAM event (`events.txt`), and L1D refills are per core, so they cannot show lines shared in a shared cache. Prediction 1 is untested, and the flat cell was not recorded (architect decision). A control without counters, with threads scanning from staggered start rows, could test sharing; it is a possible future ticket, not filed.

**2. HNSW with prefetch stops scaling at T = 4: more page walks ruled out; dropped prefetches not supported; queue saturation not testable.**
Per distance, T = 1 → T = 4, at ef 40 (`hnsw_t1_vs_t4.txt`; ranges over the two runs):

| | without prefetch | with prefetch |
|---|---|---|
| cycles | 322–323 → 373–374 (+16%) | 149–154 → 246–248 (+61–66%) |
| page walks | 0.874–0.875 → 0.875–0.881 | 0.872–0.878 → 0.882–0.883 |
| L1D misses, retired | 29.4 → 28.7–29.1 | 19.7–19.8 → 19.3 |
| L1D misses, all (not only retired: `a15.plist` omits 'Retired'; whether it counts wrong-path, replayed or PRFM uops is NOT VERIFIED) | 39.7 → 37.8–38.2 | 58.9–59.2 → 71.3–71.5 (+21%) |
| load-unit uops | 126.0 → 127.9–129.1 | 164.5–165.3 → 179.9–180.3 (+9%) |
| dispatch-stall cycles | 232.5–233.6 → 265.5–266.1 | 32.5–33.6 → 45.3–45.5 |
| instructions | 248 → 248–249 | 298–300 → 300–301 |

- ef 80 agrees. With prefetch: cycles +58% / +60%, page walks +0.8% / −1.1%, retired misses −3.5% / −5.5%, all misses +23% / +22%, load-unit uops +11% / +9%. Without: cycles +16% / +17%.
- The cycle rises with prefetch, +61–66% at ef 40 and +58–60% at ef 80, reproduce V-10's +65% and +63%; without prefetch they are +16–17%, against V-10's +15%.
- **Prediction 2, more page walks at T = 4: missed.** Walks per distance stay within ±3.3% in every pair, with and without prefetch, so more TLB misses do not explain the rise. Whether each walk costs more at T = 4 is **NOT VERIFIED** (no latency event; walks can be served from the shared cache, V-18).
- **Longer load latency: not testable.** No event measures latency.
- **"Not the prefetches": consistent, in part.** If prefetches were dropped at T = 4, the demand loads of those rows would miss L1D; retired misses per distance fall by 2–6% with prefetch instead. Whether a demand load that meets a line still in flight counts as a miss is **NOT VERIFIED**, so late prefetches are not excluded.
- **What changes only with prefetch:** at equal instructions, all L1D misses (not only retired) rise 21–23% and load-unit uops 9–11% per distance. So at T = 4 more load uops execute and miss without retiring. Whether these are replays of the same loads or extra wrong-path loads (0.76–0.94 mispredicts per distance, resolved later at T = 4) is **NOT VERIFIED**: no event separates them.
  - Candidate: loads or prefetches replayed while the miss-handling resources are full, which would be the memory-queue saturation the prediction names. **NOT VERIFIED:** no event says which uops replay or which queue is full.
- **Cycles not attributed.** Dispatch-stall cycles account for only 12–15 of the 94–101 extra cycles per distance with prefetch (32–37 of 51–58 without). The recorded events do not say where the rest goes.

**3. Find alone dearer than the find inside pre-filter: localized to back-end dispatch stalls; prediction 3 missed; root cause not testable.**
Branchless ts column, per matching row. The find inside pre-filter is the pre-filter minus the sorted cells' scan, as in V-22 (`find_alone_vs_prefilter.txt`).
- **Reproduced in sign; at 1M not in size.** At 1 / 0.1 / 0.01% find alone costs +10.8% to +18.7% more at 100K (V-22: 11–12%). At 1M, r1 is 12.0–13.5%, about twice V-22's range, and r2 is 5.5–10.9%. r1's find alone at 0.01% runs 5.7% above V-22's (16,525 vs 15,630).
  - The branchy column shows no gap (−1.9% to +3.3%).
  - At 10% the subtraction of two ~270-cycle (100K) or 300–320-cycle (1M) cells swamps a ~15-cycle find, so 10% is not used.
- **Same machine code.** One ts instance of `select_branchless` with two call sites (`asm_select_branchless.txt`), so code alignment and loop layout are excluded.
- **Instructions are equal** within ±1.0%. **Mispredicts are ≤ 0.11** per matching row in both cells (0.01% has 10,000 table rows per match). **Memory-order violations are ≤ 0.05.** **Dispatch bubbles (`MAP_DISPATCH_BUBBLE`, 'Bubble detected in dispatch stage') are ≤ 5** per matching row in both cells, against cycle gaps of 16–2,194.
- **Find alone misses less, not more.** At 1M and 0.01% it takes 48–51 retired L1D misses per matching row against 221–223 inside pre-filter: the scan does cool the column (V-22), yet the colder find is the faster one.
- **The extra cycles are dispatch-stall cycles.** In all 12 branchless cells at ≤ 1%, the stall difference is 0.86–1.13× the cycle difference; for example, 1M r1 at 0.01% has +1,963 cycles and +1,895 stall cycles.
- **Prediction 3** (more instructions or mispredicts, from code alignment or loop layout, not more misses): instructions, mispredicts and layout are ruled out; "not more misses" held.
- **Root cause not testable.** The same 10-instruction loop fills the back end more often when it runs back to back than when a scan runs between calls. No event splits dispatch stalls by resource (scheduler, reorder buffer, load or store queue).
  - Candidate, **NOT VERIFIED:** the per-row store's address depends on the previous row's compare (`cinc` then `str`), so unresolved stores may pile up.

**In one line:** of the three mechanisms, the counters rule out more page walks as the cause of HNSW's prefetch slowdown at T = 4, and trace V-22's find-alone surcharge to back-end dispatch stalls in identical code. The flat >64 GB/s case cannot be tested without L2 or DRAM events, and neither prefetch saturation nor the stall's root cause can be pinned to a specific queue with these events.
