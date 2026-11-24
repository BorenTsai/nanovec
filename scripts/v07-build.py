# V-07: summarize `build` lines per nlist over runs (build_s, index bytes, list sizes, marker medians); not a timed cell.
# Usage: python3 -I scripts/v07-build.py results/V-07/<prefix>*_run*.txt
import sys, statistics, collections
rows = collections.defaultdict(list)
for path in sys.argv[1:]:
    for line in open(path):
        if line.startswith("build "):
            f = dict(t.split("=") for t in line.split()[1:])
            rows[int(f["nlist"])].append(f)
for nlist, fs in sorted(rows.items()):
    b = [float(f["build_s"]) for f in fs]
    mk = lambda key: statistics.median(statistics.median(float(x) for x in f[key].split(",")) for f in fs)
    f0 = fs[0]
    print(f"nlist={nlist} runs={len(fs)} sample={f0['sample']} iters={f0['iters']} build_s median={statistics.median(b):.2f} "
          f"(min {min(b):.2f} max {max(b):.2f}) index_bytes={f0['index_bytes']} lists min/median/max={f0['list_min']}/{f0['list_median']}/{f0['list_max']} "
          f"marker_before_ns={mk('build_marker_before_ns'):.1f} marker_after_ns={mk('build_marker_after_ns'):.1f}")
