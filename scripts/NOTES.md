# scripts notes

## table.py
- **Process gate.** A run file counts only if both `marker` lines (start, end) have a median within 10% of `REF_NS` = 830 ns, the l2sq_scalar d=768 marker on a full-clock P-core. `--no-marker-gate` keeps every file. It exists for qualitative runs that are off P-cores by design, such as `taskpolicy -c background`, and such output is never a gated result.
- **Rows.** Lines starting with `marker ` or `build ` are skipped; V-07 build lines are summarized by `scripts/v07-build.py`. Each data line's tokens of the form `name=v1,v2,…` are per-rep lists. The remaining tokens, except `passes=`, form the row key. Output is the median (min–max) per key and metric, over all reps of all kept runs.
- **Derived metrics.** `gb_per_s` = 4·d / ns_per_row when the key has `d=`. `ghz` = cycles/ns per rep (`cycles_per_row / ns_per_row` or `cycles_per_dist / ns_per_dist`) when a line has cycles.
- **Rep filters.** `--min-pshare X` and `--min-ghz X` drop single reps below the threshold, using one keep-mask so every list on the line stays aligned. The dropped reps are counted per filter, and the script exits nonzero if a line lacks the needed field. The policy for single-threaded cells is in CLAUDE.md Evidence.

## v06-summary.py
- Runs `table.py` three ways per V-06 cell prefix: unfiltered (morsel cells: ns, p_share), `--min-pshare 0.99` (single-thread cycles/row), and `--min-pshare 0.99 --min-ghz 3.3` (single-thread ns and GB/s, with the surviving rep count `ns_n`; `nan` with a "clock-dependent" note when no rep survives). One CSV row per rung × set × d × model × kernel.

## v18-record.sh, v18-cells.py: PMC events without sudo (V-18)
- **How.** `xctrace`'s stock CPU Counters template records no events, and edits to its archived event lists are ignored (`results/V-18/attempts.txt`).
  - Instead, `scripts/v18-pmc6.instrpkg` is a custom Instruments package. Its one instrument creates the ktrace package's `kdebug-counters-with-time-sample` table with `pmc-events` set explicitly.
  - Those events are cycles, L1D load misses (retired and all), L1D TLB misses, L2 TLB misses and data page-table walks.
  - `instrumentbuilder` builds the package, linked against `ktrace`; `xctrace record --package … --instrument 'nanovec PMC6'` records it.
  - `sample-rate-micro-seconds` must be an `<integer>`; a string crashes `xctrace`.
- **What a sample holds.** Every 1 ms the target thread is sampled with the **cumulative per-core** counter values: same-core deltas are never negative, cross-core ones jump.
  - A thread's counts are the deltas between its consecutive samples on one core; intervals that change core are dropped.
  - Other threads that ran on that core in between are counted too (no way to separate them here).
- **Per-cell attribution.** `v18-stamp.py` stamps each stdout line of `access` with wall time. The TOC's `start-date` (ms precision) maps those stamps to trace time, so cell k's window runs from the previous line to its own.
  - Windows are trimmed by 30 ms at each end.
  - **Per row:** (events / `FIXED_CYCLES` in the window) × the binary's own median `cycles_per_row`.
  - **`coverage`** = untrimmed window cycles / (cycles_per_row × (7·passes − 1) × n), the rows `bench::reps` runs. About 1 means the window size matches; it cannot detect a shifted window and mixes dropped cross-core intervals with other threads' cycles (up to ~7% in 1M contiguous scalar b1; ≤ 1% for NEON cells).
- **Reading the events.** On this core the L1D miss and L1D TLB events count load **uops** that miss, not lines. A NEON row is 16 `ldp q,q` (32 load uops) and a random row shows about 32, so they cannot show how many lines missed.
  - `L2_TLB_MISS_DATA` equals `MMU_TABLE_WALK_DATA` (one walk per L2 TLB miss).
  - The CPU's event database (`/usr/share/kpep/a15.plist`) has no L2-cache-miss or DRAM event.

## v26-record.sh, v26-pmc10.instrpkg; v18-cells.py for any binary (V-26)
- **Package.** V-18's, with ten events: cycles, instructions, retired L1D load misses, retired branch mispredicts, retired stores that caused a memory-order violation, all L1D load misses, load-unit uops, map stalls from dispatch back-pressure, dispatch bubbles and data page-table walks.
  - **Counter limits** (`a15.plist`): 2 fixed and 8 configurable counters. Events with `counters_mask` 224 (most `_NONSPEC` events, `INST_BRANCH*`, `INST_SIMD_LD`) fit only counters 5–7, so a package holds at most three; mask 128 (`INST_ALL`, `RETIRE_UOP`) only counter 7.
  - **No user call stacks:** nothing reads them, and the package builds and records without them.
  - **1 ms samples, as in V-18.** At 10 ms most T = 4 intervals changed core and were dropped (`results/V-26/pretrial/rate10ms-*`).
- **`v26-record.sh <dir> <tag> <binary> <args…>`** records any binary and writes V-18's five outputs; `_power.txt` also holds the load average at start and end.
- **`v18-cells.py`, generalized.** V-18's numbers reproduce exactly; only the label column changed, from three tokens to the whole label.
  - A cell is any line with `passes=` and `cycles_per_row=` or `cycles_per_query=`. Every line after the start marker starts the next window, so a `build` or `memory` line is not inside a cell.
  - Per row, a pass is `n` rows (`inserts_per_clone` for the sorted insert); per query, it is `nq` from the header line.
  - Samples pair per thread: a thread's consecutive samples on one core. With several threads on one core, two threads' intervals can overlap and count that core twice (not measured).
  - **`threads=` lines (`throughput`) count worker threads only.** The main thread (the first sample's tid) runs the recall and stats passes inside the window and waits in `join` during reps.
- **Samples are not committed** (`.gitignore`): a 1M HNSW run samples its whole build too (747K samples, 101 MB gzipped in `results/V-26/trial-hnsw-n1000000`). `xctrace --window` was tried once and dropped: its sample times did not match the stamped stdout (scratch test, trace not kept). The TOC on disk carries the device name and UUID; the scrub filter rewrites them on commit.
- **Contamination gate for threaded cells.** Per-core counters also count whatever else ran on the core between two samples. A cell's instructions per query do not depend on T, so a T = 4 value off its T = 1 value marks the T = 4 counts as contaminated (2.2× in the loaded 1M HNSW trial; −0.8% in the flat trial).

## v21-cheapest.py (V-21)
- Reads a `table.py` output of `filtered` runs. For each (filter, selectivity), recall target 0.90/0.95/0.99 and strategy (`pre layout=…`, `in|post index=ivf|hnsw`), it prints the cheapest cell reaching the target in cycles per query (median `cycles_per_touched` × `touched_per_query`), ranked cheapest first, with its setting, recall, attempts, gave-up share and speedup over the same-process flat control.

## v22-perquery.py (V-22)
- Reads a `table.py` output of `attrindex` runs. For each (column, selectivity), it prints every `find` and `prefilter` cell in cycles per query (median, min and max `cycles_per_row` × `matches_per_query`), find cells first, each group cheapest first. `index_build` and `insert` lines pass through per row.

## v26-hnsw.py, v26-find.py (V-26)
- **`v26-hnsw.py`** reads `throughput hnsw` summaries from `v18-cells.py` and prints each event per distance at T = 1 and T = 4, for every ef and prefetch setting. Each pair's header line carries the contamination gate: the change in instructions per query from T = 1 to T = 4.
- **`v26-find.py`** reads `attrindex` summaries. Per matching row, it sets the ts column find alone against the find inside pre-filter, which is the pre-filter minus the sorted cells' scan (V-22's subtraction), for every event. At 10% that subtraction of two ~270-cycle (100K) or 300–320-cycle (1M) cells swamps a ~15-cycle find.
