# V-23: every cell of a table.py table with its recall, work and cycles per query, median (min-max over reps).
# Usage: python3 -I scripts/v23-cells.py results/V-23/table_100000_cycles.txt
import sys, re
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or p[1] != "cycles_per_touched":
        continue
    m = re.search(r"filter=(\S+).*strategy=(.+?) touched_per_query=(\S+).*gave_up_per_query=(\S+) "
                  r"graph_dists_per_query=(\S+) rows_per_query=(\S+).*recall10=(\S+)", p[0])
    mix, strategy, t, gave, d, rows, rec = m.groups()
    med, lo, hi = (float(x) * float(t) / 1e6 for x in re.findall(r"[\d.]+", p[3]))
    print(f"{mix} | {strategy} | recall={float(rec):.4f} gave_up={gave} graph_dists={d} rows={rows} | {p[2]} | "
          f"cycles_per_query={med:.4f}M ({lo:.4f}-{hi:.4f})")
