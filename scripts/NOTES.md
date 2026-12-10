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

## v21-cheapest.py (V-21)
- Reads a `table.py` output of `filtered` runs. For each (filter, selectivity), recall target 0.90/0.95/0.99 and strategy (`pre layout=…`, `in|post index=ivf|hnsw`), it prints the cheapest cell reaching the target in cycles per query (median `cycles_per_touched` × `touched_per_query`), ranked cheapest first, with its setting, recall, attempts, gave-up share and speedup over the same-process flat control.

## v22-perquery.py (V-22)
- Reads a `table.py` output of `attrindex` runs. For each (column, selectivity), it prints every `find` and `prefilter` cell in cycles per query (median, min and max `cycles_per_row` × `matches_per_query`), find cells first, each group cheapest first. `index_build` and `insert` lines pass through per row.
