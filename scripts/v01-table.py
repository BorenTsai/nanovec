# V-01: median (min-max) across runs of each kernel line. Usage: python3 -I v01-table.py results/V-01/<tag>_run*.txt
import sys, statistics, collections
ns, gb = collections.defaultdict(list), collections.defaultdict(list)
for path in sys.argv[1:]:
    for line in open(path):
        f = line.split()
        if len(f) == 6 and f[4].startswith("ns_per_dist="):
            key = tuple(f[:4])
            ns[key].append(float(f[4].split("=")[1]))
            gb[key].append(float(f[5].split("=")[1]))
print(f"runs={len(sys.argv) - 1}")
print("metric kernel d cond | ns/dist median (min-max) | GB/s median (min-max)")
for k in ns:
    n, g = ns[k], gb[k]
    print(" ".join(k), f"| {statistics.median(n):.2f} ({min(n):.2f}-{max(n):.2f}) | {statistics.median(g):.1f} ({min(g):.1f}-{max(g):.1f})")
