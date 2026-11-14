# scripts notes

## table.py
- **Process gate.** A run file counts only if both `marker` lines (start, end) have a median within 10% of `REF_NS` = 830 ns, the l2sq_scalar d=768 marker on a full-clock P-core.
- **Rows.** Each data line's tokens of the form `name=v1,v2,…` are per-rep lists. The remaining tokens, except `passes=`, form the row key. Output is the median (min–max) per key and metric, over all reps of all kept runs.
- **Derived metrics.** `gb_per_s` = 4·d / ns_per_row when the key has `d=`. `ghz` = cycles/ns per rep (`cycles_per_row / ns_per_row` or `cycles_per_dist / ns_per_dist`) when a line has cycles.
- **Rep filters.** `--min-pshare X` and `--min-ghz X` drop single reps below the threshold, using one keep-mask so every list on the line stays aligned. The dropped reps are counted per filter, and the script exits nonzero if a line lacks the needed field. The policy for single-threaded cells is in CLAUDE.md Evidence.
