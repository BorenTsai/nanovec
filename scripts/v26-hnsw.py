# V-26: per-distance PMC counts of `throughput hnsw` cells at T = 1 and T = 4, from v18-cells.py summaries.
# Gate: instructions per query must match across T (same work). Usage: python3 -I scripts/v26-hnsw.py <_cells.txt>...
import sys

NAMES = [("FIXED_CYCLES", "cycles (binary)"), ("FIXED_INSTRUCTIONS", "instructions"), ("L1D_CACHE_MISS_LD_NONSPEC", "L1D misses, retired"),
         ("L1D_CACHE_MISS_LD", "L1D misses, all"), ("LD_UNIT_UOP", "load-unit uops"), ("MAP_STALL_DISPATCH", "dispatch-stall cycles"),
         ("MAP_DISPATCH_BUBBLE", "dispatch bubbles"), ("MMU_TABLE_WALK_DATA", "page walks"), ("BRANCH_MISPRED_NONSPEC", "mispredicts"),
         ("ST_MEMORY_ORDER_VIOLATION_NONSPEC", "memory-order violations")]
for path in sys.argv[1:]:
    lines = [l.rstrip("\n").split(" | ") for l in open(path)]
    events = lines[0][0].split()[0].removeprefix("events=").split(",")
    cells = {}
    for x in lines[2:]:
        f = dict(t.split("=", 1) for t in x[0].split() if "=" in t)
        cells[(f["ef"], f["prefetch"], f["threads"])] = (dict(zip(events, [float(x[1])] + [float(v) for v in x[3:-1]])), float(f["dists_per_query"]), x[2])
    print(f"# {path}")
    for ef in ("40", "80"):
        for pf in ("0", "1"):
            (a, d, ca), (b, _, cb) = cells[(ef, pf, "1")], cells[(ef, pf, "4")]
            gate = b["FIXED_INSTRUCTIONS"] / a["FIXED_INSTRUCTIONS"] - 1
            print(f"ef={ef} prefetch={pf}: per distance, T=1 -> T=4 (coverage {ca} / {cb}; instructions per query {gate * 100:+.1f}%)")
            for e, name in NAMES:
                x, y = a[e] / d, b[e] / d
                print(f"   {name:24s} {x:9.3f} -> {y:9.3f}  {y - x:+9.3f}  ({(y / x - 1) * 100:+.1f}%)")
