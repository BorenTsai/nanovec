# V-21: cheapest cell per strategy, (filter, selectivity) and recall target, in cycles per query (cycles/touched × touched,
# as v07-speedup.py). Usage: python3 -I scripts/v21-cheapest.py <n> results/V-21/table_<n>_cycles.txt
import sys, re
n, flat, cells, reps, dropped = int(sys.argv[1]), None, {}, {}, {}
for line in open(sys.argv[2]):
    if line.startswith("min_pshare="):
        dropped = {k: int(v) for k, v in (t.split("=") for t in line.split()) if k.startswith("dropped_")}
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or not p[1].startswith("cycles_per_"):
        continue
    c, reps[p[0]] = float(p[3].split()[0]), int(p[2].split("=")[1])
    if p[0].startswith("control vectorized"):
        flat = c * n
    elif (m := re.search(r"^filter=(\S+) selectivity=(\S+) .*strategy=(.+?) touched_per_query=(\S+) attempts_per_query=(\S+) gave_up_per_query=(\S+) .*recall10=(\S+)", p[0])):
        kind, s, strat, t, a, gave, rec = m.groups()
        st = re.search(r" ((?:nprobe|ef)=\d+)$", strat)
        name, setting = (strat[:st.start()], st[1]) if st else (strat, "-")
        cells.setdefault((kind, s), []).append((float(t) * c, float(rec), name, setting, float(a), float(gave)))
print(f"n={n} flat cycles/query={flat / 1e6:.3f}M")
# table.py's rep filters drop reps silently, and a cell whose every rep is dropped vanishes from its output.
if sum(dropped.values()):
    print(f"WARNING: table.py dropped reps {dropped}; cells left with no rep are missing below")
short = [k for k, v in reps.items() if v < max(reps.values())]
if short:
    print(f"WARNING: {len(short)} cells have fewer reps than the most-measured cell, e.g. {short[0]}")
for (kind, s), rows in cells.items():
    for target in (0.9, 0.95, 0.99):
        best = {}
        for cyc, rec, name, setting, a, gave in rows:
            if rec >= target and (name not in best or cyc < best[name][0]):
                best[name] = (cyc, rec, setting, a, gave)
        ranked = sorted(best.items(), key=lambda kv: kv[1][0])
        cols = "; ".join(f"{k} {v[2]} {v[0] / 1e6:.3f}M recall={v[1]:.4f} attempts={v[3]:.2f} gave_up={v[4]:.3f} vs_flat={flat / v[0]:.1f}x" for k, v in ranked)
        print(f"filter={kind} selectivity={s} recall>={target}: {cols or 'none'}")
