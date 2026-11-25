# V-07: one line per config from a table.py output: recall, QPS, p99, ns and cycles per touched vector, scanned.
# Usage: python3 -I scripts/v07-summary.py results/V-07/table_<n>.txt
import sys, re
rows = {}
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) == 4:
        rows.setdefault(p[0], {})[p[1]] = (p[3].split()[0], p[2])
for key, m in rows.items():
    rec = re.search(r"recall10=(\S+)", key).group(1)
    name = re.sub(r" (n|recall10)=\S+", "", key)
    ns = m.get("ns_per_touched", m.get("ns_per_row"))
    cyc = m.get("cycles_per_touched", m.get("cycles_per_row"))
    print(f"{name:62s} recall={rec} qps={m['qps'][0]:>10s} p99_us={m['p99_us'][0]:>9s} ns/touched={ns[0]:>7s} cycles/touched={cyc[0]:>7s} ({ns[1]})")
