# scripts notes

## table.py
- **Process gate.** A run file counts only if both `marker` lines (start, end) have a median within 10% of `REF_NS` = 830 ns, the l2sq_scalar d=768 marker on a full-clock P-core. `--no-marker-gate` keeps every file. It exists for qualitative runs that are off P-cores by design, such as `taskpolicy -c background`, and such output is never a gated result.
- **Rows.** Lines starting with `marker ` or `build ` are skipped; V-07 build lines are summarized by `scripts/v07-build.py`. Each data line's tokens of the form `name=v1,v2,…` are per-rep lists. The remaining tokens, except `passes=`, form the row key. Output is the median (min–max) per key and metric, over all reps of all kept runs.
- **Derived metrics.** `gb_per_s` = 4·d / ns_per_row when the key has `d=`. `ghz` = cycles/ns per rep (`cycles_per_row / ns_per_row` or `cycles_per_dist / ns_per_dist`) when a line has cycles.
- **Rep filters.** `--min-pshare X` and `--min-ghz X` drop single reps below the threshold, using one keep-mask so every list on the line stays aligned. The dropped reps are counted per filter, and the script exits nonzero if a line lacks the needed field. The policy for single-threaded cells is in CLAUDE.md Evidence.

## v06-summary.py
- Runs `table.py` three ways per V-06 cell prefix: unfiltered (morsel cells: ns, p_share), `--min-pshare 0.99` (single-thread cycles/row), and `--min-pshare 0.99 --min-ghz 3.3` (single-thread ns and GB/s, with the surviving rep count `ns_n`; `nan` with a "clock-dependent" note when no rep survives). One CSV row per rung × set × d × model × kernel.
