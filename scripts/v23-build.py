# V-23: median (min-max) over runs of each number on the build and insert lines, which table.py skips (single values).
# Usage: python3 -I scripts/v23-build.py results/V-23/n100000-[0-9]*_run*.txt
import sys, re, statistics, collections
LABEL = ("nlist", "partitions", "count", "rows_built")  # numbers that name the line rather than measure it
num = lambda v: re.fullmatch(r"[\d.]+", v)
vals = collections.defaultdict(list)
for path in sys.argv[1:]:
    for line in open(path):
        if line.startswith(("build ", "insert ")):
            fields = [t.partition("=") for t in line.split()]
            key = " ".join(k + s + v for k, s, v in fields if not num(v) or k in LABEL)
            for k, _, v in fields:
                if num(v) and k not in LABEL:
                    vals[(key, k)].append(float(v))
for (key, k), v in vals.items():
    print(f"{key} | {k} | n={len(v)} | {statistics.median(v):.6g} ({min(v):.6g}-{max(v):.6g})")
