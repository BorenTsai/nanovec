# V-21: one row per cell of one `filtered` run: recall, work per query, attempts, give-ups, and the median of its reps'
# cycles per touched vector and per query. Usage: python3 -I scripts/v21-cells.py results/V-21/<run>.txt
import sys, re, statistics
print("filter selectivity strategy setting recall10 touched first_touched attempts gave_up cycles_per_touched cycles_per_query_M")
for line in open(sys.argv[1]):
    if "unfiltered_top" in line or line.startswith(("build ", "skip ")):
        print("#", line.strip())
    m = re.search(r"^filter=(\S+) selectivity=(\S+) matches=\d+ strategy=(.+?) touched_per_query=(\S+) attempts_per_query=(\S+)"
                  r" gave_up_per_query=(\S+)(?: first_touched_per_query=(\S+))? .*recall10=(\S+) .*cycles_per_touched=(\S+)", line)
    if not m:
        continue
    kind, s, strat, t, a, g, f, rec, cyc = m.groups()
    c = statistics.median(float(x) for x in cyc.split(","))
    name, _, setting = strat.rpartition(" ") if re.search(r" (nprobe|ef)=\d+$", strat) else (strat, "", "-")
    print(kind, s, name.replace(" ", "/"), setting, rec, t, f or "-", a, g, f"{c:.1f}", f"{c * float(t) / 1e6:.4f}")
