# V-07: cheapest IVF config per recall threshold vs Flat, in cycles per query (cycles/touched × touched).
# Usage: python3 -I scripts/v07-speedup.py <n> results/V-07/table_<n>_cycles.txt
import sys, re
n, rows = int(sys.argv[1]), []
for line in open(sys.argv[2]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or not p[1].startswith("cycles_per_"):
        continue
    c = float(p[3].split()[0])
    if "control vectorized" in p[0]:
        flat = c * n
    elif (m := re.search(r"^ivf .*nlist=(\d+) nprobe=(\d+) scanned_per_query=(\S+).* recall10=(\S+)", p[0])):
        nl, npb, sc, rec = int(m[1]), int(m[2]), float(m[3]), float(m[4])
        rows.append(((sc + nl) * c, rec, nl, npb, sc + nl))
print(f"n={n} flat cycles/query={flat/1e6:.2f}M")
for t in (0.9, 0.95, 0.99):
    best = min((r for r in rows if r[1] >= t), default=None)
    if best is None:
        print(f"recall>={t}: none")
        continue
    cyc, rec, nl, npb, touched = best
    print(f"recall>={t}: nlist={nl} nprobe={npb} recall={rec:.4f} touched={touched:.0f} cycles/query={cyc/1e6:.3f}M vs_flat={flat/cyc:.1f}x")
