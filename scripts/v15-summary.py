# V-15: insert cost per index and step (median over runs; ns only from reps at >= 3.3 GHz), then cycles per query per phase.
# Usage: python3 -I scripts/v15-summary.py results/V-15/table_<n>_<order>_cycles.txt <kept run files...>
import sys, re, statistics as st
ins = {}
for f in sys.argv[2:]:
    for m in re.finditer(r"^insert index=(\w+) order=(\w+) step=(\d) count=\d+ ns_per_insert=(\S+) cycles_per_insert=(\S+) p_share=(\S+)", open(f).read(), re.M):
        ins.setdefault((m[2], m[1], int(m[3])), []).append((float(m[4]), float(m[5]), float(m[6])))
print("insert: order index step | cycles/insert median (min-max) n | burst ns/insert median (n at >=3.3 GHz, p_share >= 0.99)")
for k in sorted(ins, key=lambda k: (k[0], ["flat", "ivf", "ivfpq", "hnsw"].index(k[1]), k[2])):
    cy = [c for _, c, p in ins[k] if p >= 0.99]
    burst = [ns for ns, c, p in ins[k] if p >= 0.99 and c / ns >= 3.3]
    b = f"{st.median(burst):.1f} ({len(burst)})" if burst else "- (0)"
    print(f"{k[0]} {k[1]} {k[2]} | {st.median(cy):.0f} ({min(cy):.0f}-{max(cy):.0f}) n={len(cy)} | {b}")
nlist = int(re.search(r"^build .* nlist=(\d+)", open(sys.argv[2]).read(), re.M)[1])
print("query: kind index phase live | recall cycles/query (touched x cycles/touched)")
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or p[1] != "cycles_per_touched":
        continue
    lab, c = p[0], float(p[3].split()[0])
    g = lambda key: float(re.search(rf"{key}=(\S+)", lab)[1]) if re.search(rf"{key}=", lab) else 0.0
    idx = re.search(r"index=(\w+)", lab)[1]
    touched = {"flat": 1.0, "ivf": g("scanned_per_query") + nlist, "hnsw": g("dists_per_query"),
               "ivfpq": g("scored_per_query") + nlist + 16 * 256 * g("nprobe")}[idx]
    kind = "control" if lab.startswith("control") else "fresh"
    print(f"{kind} {idx} {re.search(r'phase=(\w+)', lab)[1]} {int(g('live'))} | {g('recall10'):.4f} {c * touched / 1e3:.1f}K")
