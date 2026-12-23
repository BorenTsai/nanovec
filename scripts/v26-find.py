# V-26: per matching row, the ts column find alone against the find inside pre-filter (pre-filter minus the sorted
# cells' scan, V-22's subtraction), for every event of an attrindex v18-cells.py summary. Usage: python3 -I scripts/v26-find.py <_cells.txt>...
import sys

NAMES = [("FIXED_CYCLES", "cycles (binary)"), ("FIXED_INSTRUCTIONS", "instructions"), ("BRANCH_MISPRED_NONSPEC", "mispredicts"),
         ("ST_MEMORY_ORDER_VIOLATION_NONSPEC", "memory-order violations"), ("L1D_CACHE_MISS_LD_NONSPEC", "L1D misses, retired"),
         ("L1D_CACHE_MISS_LD", "L1D misses, all"), ("LD_UNIT_UOP", "load-unit uops"), ("MAP_STALL_DISPATCH", "dispatch-stall cycles"),
         ("MAP_DISPATCH_BUBBLE", "dispatch bubbles"), ("MMU_TABLE_WALK_DATA", "page walks")]
for path in sys.argv[1:]:
    lines = [l.rstrip("\n").split(" | ") for l in open(path)]
    events = lines[0][0].split()[0].removeprefix("events=").split(",")
    cells = {}
    for x in lines[2:]:
        f = dict(t.split("=", 1) for t in x[0].split() if "=" in t)
        if f.get("col") == "ts" and "via" in f:
            key = (x[0].split()[0], f["via"] + "/" + f.get("kind", ""), f["selectivity"])
            cells[key] = (dict(zip(events, [float(x[1])] + [float(v) for v in x[3:-1]])), x[2])
    print(f"# {path}")
    for s in ("10%", "1%", "0.1%", "0.01%"):
        (sf, _), (sp, _) = cells[("find", "sorted/", s)], cells[("prefilter", "sorted/", s)]
        for kind in ("branchless", "branchy"):
            (fa, ca), (pf, cp) = cells[("find", "column/" + kind, s)], cells[("prefilter", "column/" + kind, s)]
            gap = fa["FIXED_CYCLES"] / (pf["FIXED_CYCLES"] - sp["FIXED_CYCLES"] + sf["FIXED_CYCLES"]) - 1
            print(f"selectivity={s} kind={kind}: find alone | find in pre-filter | difference (coverage {ca} / {cp}; cycles {gap * 100:+.1f}%)")
            for e, name in NAMES:
                a, b = fa[e], pf[e] - (sp[e] - sf[e])
                print(f"   {name:24s} {a:11.3f} {b:11.3f} {a - b:+10.3f}")
