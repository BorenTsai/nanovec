# V-08: split IVF-PQ cycles/query into table entries, codes and re-rank (least squares over nprobe at rerank=0).
# Usage: python3 -I scripts/v08-split.py results/V-08/table_<n>_cycles.txt
import sys, re
import numpy as np
rows = {}
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or p[1] != "cycles_per_touched":
        continue
    m = re.search(r"^ivfpq neon nlist=(\d+) m=(\d+) nprobe=(\d+) rerank=(\d+) scanned_per_query=(\S+) table_entries=(\S+).* recall10=(\S+)", p[0])
    if not m:
        continue
    nl, mm, npb, rr = map(int, m.groups()[:4])
    sc, tab, rec = map(float, m.groups()[4:])
    rows[(mm, npb, rr)] = (float(p[3].split()[0]) * (sc + nl + tab), sc, tab, rec)
for mm in (8, 16, 32):
    base = [rows[(mm, npb, 0)] for npb in (1, 4, 16, 64)]
    print(f"m={mm} recall rerank=0 by nprobe 1/4/16/64: {[r[3] for r in base]}")
    A, y = np.array([[1, r[2], r[1]] for r in base]), np.array([r[0] for r in base])
    c = np.linalg.lstsq(A, y, rcond=None)[0]
    print(f"  fit: const={c[0]/1e3:.0f}K cycles, per table entry={c[1]:.2f}, per code={c[2]:.2f}; max rel err={max(abs(A @ c - y) / y):.3f}")
    for a in (7, 11):  # identifiability: force the per-entry cost and refit
        f = np.linalg.lstsq(A[:, [0, 2]], y - a * A[:, 1], rcond=None)[0]
        print(f"  forced table entry={a}: per code={f[1]:.1f}; max rel err={max(abs(A[:, [0, 2]] @ f + a * A[:, 1] - y) / y):.3f}")
    for npb, (q0, sc, tab, _) in zip((1, 4, 16, 64), base):
        rr = "  ".join(f"rerank={r}: +{(rows[(mm, npb, r)][0] - q0) / r:.0f}/cand recall={rows[(mm, npb, r)][3]:.3f}"
                       for r in (160, 640) if r <= sc)
        print(f"  nprobe={npb}: Q0={q0/1e6:.3f}M table={c[1]*tab/q0:.0%} codes={c[2]*sc/q0:.0%}  {rr}")
