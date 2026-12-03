# V-18: hardware counters without sudo (spike)
Status: done | Milestone: M2 | Depends on: V-14

## Question
Can we read cache, TLB and branch counters for our own processes without sudo? Several mechanisms are NOT VERIFIED only because we can't see misses:
- V-14's dependent row costing 42% more than its 125 ns prediction (+56% over T-01's 114 ns chase): TLB misses vs line streaming;
- V-09's distances that cost less than V-14's random reads (cache hits vs overlapping reads);
- V-03's batch-1 overhead;
- V-15's dearer tail rows.

## Refined
- Time box: one hour, no sudo. Try Instruments' CPU Counters recorded with `xctrace`, or the counter APIs it uses, on one V-14 binary.
- If it works: L1D and L2 misses and DTLB misses for V-14's contiguous, random and dependent cells at 1M, saved under `results/V-18/`.
- If it doesn't: record the exact commands and errors, and close.

## Acceptance criteria
- [x] Counters for V-14's cells, or a documented negative result
- [x] Answer: which of the open mechanisms the counters can now settle

## Work log
- 2026-12-02/03 (implementer; spike, inside the 1 h box; no sudo):
  - **What failed** (`results/V-18/attempts.txt`, with the exact commands and errors):
    - The stock `CPU Counters` template records without sudo but configures no events (`pmc-events=""`).
    - Edits to the template's archived `pmcEvents` and `pmc-events-with-formulas` lists are ignored.
  - **What works.** A custom Instruments package, `scripts/v18-pmc6.instrpkg`, built with `instrumentbuilder` linked against `ktrace` and recorded with `xctrace record --package`. It sets `pmc-events` on the `kdebug-counters-with-time-sample` table.
    - Two builder errors and one `xctrace` crash had to be fixed on the way: multi-valued attributes need `<array>`, the package must link `ktrace`, and the sample rate must be an `<integer>` (the crash, `attempts.txt:31`).
    - Samples every 1 ms carry cumulative **per-core** counters (same-core deltas never negative, cross-core ones jump).
    - `scripts/v18-cells.py` attributes same-core deltas to cells by time windows taken from `access`'s stamped stdout. It reports events per row = (events / cycles) × the binary's own cycles per row.
    - Its `coverage` check (window cycles vs the binary's cycles × rows) is 0.95–1.01 in every cell except two 1M contiguous scalar cells at 0.90 and 0.92, which ran in a busier period (178 / 116 cross-core intervals, load average 5.66; cause **NOT VERIFIED**). Coverage checks the window size, not the attribution itself. Method and caveats: `scripts/NOTES.md`.
  - **Runs.** Command: `scripts/v18-record.sh results/V-18 <tag> sift <n>`, at 100K and 1M, two processes per rung.
    - `-run0` was recorded by the same pipeline from the scratchpad before the script existed, and re-analysed with the committed `v18-cells.py`.
    - On battery with Low Power Mode off (`results/V-18/power.txt`), so the counts per row are the result; the ns are NOT REPRESENTATIVE.
  - **Sampling cost.** Cycles per row under recording vs V-14's gated 1M medians (`results/V-14/table_n1000000_cycles.txt`): contiguous NEON 36.1–37.4 vs 35.3; random NEON 320–339 vs 309–323; dependent NEON 624–637 vs 616; dependent_l2 108.8–109.4 vs 109.3. All are inside V-14's ranges except random NEON, which sits 4–6% above V-14's medians and up to 0.5% above its maxima (337.0 / 325.6).
  - **Stop rule.** After the 100K run, `pgrep -f bench-lock` matched another agent's shell, whose command text contains `pgrep -f "scripts/bench-lock.sh"`. No `bench-lock.sh`, `bench.sh` or `gated.sh` process existed, and the Mac was on battery, where `bench.sh` refuses to run. The 1M run went ahead behind a stricter guard (no real bench process and not on AC).

## Answer / Evidence
**Counters work without sudo.** The events recorded here are cycles, retired L1D load misses, L1D TLB misses, L2 TLB misses and data page-table walks (six counters; the CPU's event database lists about 60). There is **no L2-cache-miss or DRAM event** in the CPU's event database (`/usr/share/kpep/a15.plist`, `attempts.txt` §6).

Per row at 1M (`results/V-18/n1000000{-run0,}_cells.txt`; each pair is two processes):

| cell | cycles/row | L1D load-miss uops | L1D TLB-miss uops | L2 TLB misses (= page walks) |
|---|---|---|---|---|
| contiguous NEON b1024 | 36.1 / 37.4 | 1.59 / 1.74 | 0.018 / 0.019 | 0.001 / 0.001 |
| random NEON b1 | 338.5 / 336.6 | 32.1 / 32.0 | 5.3 / 5.4 | 0.913 / 0.908 |
| random NEON b1024 | 319.9 / 327.3 | 32.0 / 31.9 | 5.5 / 5.5 | 0.906 / 0.904 |
| dependent NEON | 624.4 / 637.0 | 31.9 / 32.0 | 30.3 / 30.4 | 0.904 / 0.906 |
| dependent_l2 NEON (cache-resident control) | 109.4 / 108.8 | 28.1 / 28.0 | 0.001 / 0.001 | 0.000 / 0.000 |
| dependent scalar | 952.4 / 972.4 | 93.0 / 95.3 | 27.6 / 27.5 | 0.907 / 0.916 |

At 100K (`n100000{-run0,}_cells.txt`), random and dependent rows take only 0.030–0.048 page walks per row. Dependent NEON costs 425.6 / 430.5 cycles there.

**What each count means.** The L1D and L1D-TLB events count missing load *uops* (retired, `_NONSPEC`), not lines: a NEON row is 16 `ldp q,q` instructions (otool), and a random or dependent row shows ~32 misses against only 4 cache lines. So they show *that* the row misses, not *how many lines* missed.

**Which open mechanisms this settles:**
- **V-14's dependent-row gap: page walks counted; their share NOT VERIFIED; line streaming not measurable.**
  - At 1M every random or dependent row takes ~0.91 page walks, against 0.03–0.05 at 100K, while dependent NEON rises from ~428 to ~630 cycles.
  - That does not price the walks. The event counts table-walk memory requests, which can be served from cache (by arithmetic, 1M rows' leaf page-table entries are ~256 KB; not measured). The step from 100K to 1M also loses L2 hits (16 MB L2 against a 512 MB base). T-01's 114 ns chase over 1 GiB likely walks too, so walks may already be inside that baseline (T-01's walks per load were not measured).
  - Whether a row's other three lines stream behind the first cannot be read from uop-counting events, and there is no L2 or DRAM event.
- **V-09 (HNSW distances cheaper than random reads): partly.** The same recorder can give page walks and L1D-miss uops per distance for `hnsw` cells, separating TLB-resident from TLB-missing work. L2 hits cannot be told apart from DRAM reads.
- **V-03's batch-1 overhead and V-15's dearer tail rows: measurable, not measured here.** The PMU database lists instruction-mix and branch-mispredict events, and the recorder works for any binary that prints one line per cell.
- 2026-12-03 (architect, after review; one round): reviewer FAIL on one claim ("TLB part, yes") fixed above; nits applied (event wording, uop count, coverage caveat, the 0.90/0.92 cause, the +42%/+56% reference). `v18-cells.py` dead code removed: all four `_cells.txt` files reproduce byte-identically. `v18-record.sh` now saves the power state per run. Known limits, not fixed: the instrpkg records user call stacks nothing reads (whether `instrumentbuilder` needs them is NOT VERIFIED), and the TOC is parsed by regex.

