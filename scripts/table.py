# Median (min-max) of every comma-list metric per row key, over runs whose clock markers are within 10% of REF_NS.
# Usage: python3 -I scripts/table.py [--csv] results/V-XX/<tag>_run*.txt   (--csv adds gb_per_s when the key has d=)
import sys, statistics, collections
csv = sys.argv[1:2] == ["--csv"]
paths = sys.argv[2:] if csv else sys.argv[1:]
REF_NS = 830.0  # marker: l2sq_scalar d=768 on a full-clock P-core
vals, kept = collections.defaultdict(list), 0
for path in paths:
    lines = open(path).read().splitlines()
    marks = [statistics.median(float(x) for x in l.split("=")[1].split(",")) for l in lines if l.startswith("marker ")]
    ok = len(marks) == 2 and all(abs(m / REF_NS - 1) <= 0.10 for m in marks)
    print(f"{'# ' if csv else ''}{path} markers_ns={[round(m, 1) for m in marks]} {'kept' if ok else 'DISCARDED'}")
    if not ok:
        continue
    kept += 1
    for line in lines:
        toks = line.split()
        lists = [t for t in toks if "=" in t and "," in t]
        if not lists or line.startswith("marker "):
            continue
        key = " ".join(t for t in toks if t not in lists and not t.startswith("passes="))
        for t in lists:
            name, xs = t.split("=")
            vals[(key, name)] += [float(x) for x in xs.split(",")]
print(f"{'# ' if csv else ''}runs={len(paths)} kept={kept} discarded={len(paths) - kept}")
if csv:
    print("key,metric,n,median,min,max")
    dims = {key: int(t[2:]) for key, _ in vals for t in key.split() if t.startswith("d=")}
    for (key, name), v in list(vals.items()):
        if name == "ns_per_row" and key in dims:
            vals[(key, "gb_per_s")] = [4 * dims[key] / x for x in v]
for (key, name), v in vals.items():
    m, lo, hi = statistics.median(v), min(v), max(v)
    print(f"{key},{name},{len(v)},{m:.3f},{lo:.3f},{hi:.3f}" if csv else f"{key} | {name} | n={len(v)} | {m:.3f} ({lo:.3f}-{hi:.3f})")
