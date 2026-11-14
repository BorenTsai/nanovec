# V-12: median effective GHz (and GB/s) per minute and kernel from `stream` output. Usage: python3 -I v12-stream-minutes.py <files>
import sys, statistics, collections
for path in sys.argv[1:]:
    rows = collections.defaultdict(list)
    for line in open(path):
        if line.startswith("t="):
            f = dict(t.split("=") for t in line.split())
            rows[(int((float(f["t"]) - 0.01) // 60), f["kernel"])].append((float(f["ghz"]), float(f["gb_per_s"])))
    print(f"== {path}")
    for (m, k), v in sorted(rows.items()):
        g, b = [x[0] for x in v], [x[1] for x in v]
        print(f"minute {m} {k:6s} windows={len(v):2d} ghz median={statistics.median(g):.2f} (min {min(g):.2f} max {max(g):.2f}) gb_per_s median={statistics.median(b):.2f}")
