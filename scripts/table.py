# Median (min-max) of every comma-list metric per row key, over runs whose clock markers are within 10% of REF_NS.
# Usage: python3 -I scripts/table.py results/V-XX/<tag>_run*.txt
import sys, statistics, collections
REF_NS = 830.0  # marker: l2sq_scalar d=768 on a full-clock P-core
vals, kept = collections.defaultdict(list), 0
for path in sys.argv[1:]:
    lines = open(path).read().splitlines()
    marks = [statistics.median(float(x) for x in l.split("=")[1].split(",")) for l in lines if l.startswith("marker ")]
    ok = len(marks) == 2 and all(abs(m / REF_NS - 1) <= 0.10 for m in marks)
    print(f"{path} markers_ns={[round(m, 1) for m in marks]} {'kept' if ok else 'DISCARDED'}")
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
print(f"runs={len(sys.argv) - 1} kept={kept} discarded={len(sys.argv) - 1 - kept}")
for (key, name), v in vals.items():
    print(f"{key} | {name} | n={len(v)} | {statistics.median(v):.3f} ({min(v):.3f}-{max(v):.3f})")
