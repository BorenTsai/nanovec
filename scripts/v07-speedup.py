# V-07/V-08/V-09: cheapest IVF, IVF-PQ or HNSW config per recall threshold vs Flat, in cycles per query (cycles/touched × touched).
# Usage: python3 -I scripts/v07-speedup.py <n> results/V-0X/table_<n>_cycles.txt [label filter, "!" negates (V-17)]
import sys, re
n, rows, f = int(sys.argv[1]), [], sys.argv[3] if len(sys.argv) > 3 else ""
keep = lambda label: (f[1:] not in label) if f.startswith("!") else (f in label)
for line in open(sys.argv[2]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or not p[1].startswith("cycles_per_"):
        continue
    c = float(p[3].split()[0])
    if "control vectorized" in p[0]:
        flat = c * n
    elif not keep(p[0]):
        continue
    elif (m := re.search(r"^ivf(?:pq)? .*nlist=(\d+).* nprobe=(\d+).* scanned_per_query=(\S+)(?: table_entries=(\S+))?.* recall10=(\S+)", p[0])):
        nl, npb, sc, tab, rec = int(m[1]), int(m[2]), float(m[3]), float(m[4] or 0), float(m[5])
        rows.append(((sc + nl + tab) * c, rec, p[0].split(" n=")[0], sc + nl + tab))
    elif (m := re.search(r"^hnsw .* dists_per_query=(\S+).* recall10=(\S+)", p[0])):
        rows.append((float(m[1]) * c, float(m[2]), p[0].split(" n=")[0], float(m[1])))
print(f"n={n} flat cycles/query={flat/1e6:.2f}M")
for t in (0.9, 0.95, 0.99):
    best = min((r for r in rows if r[1] >= t), default=None)
    if best is None:
        print(f"recall>={t}: none")
        continue
    cyc, rec, cfg, touched = best
    print(f"recall>={t}: {cfg} recall={rec:.4f} touched={touched:.0f} cycles/query={cyc/1e6:.3f}M vs_flat={flat/cyc:.1f}x")
