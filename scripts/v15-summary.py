# V-15: insert cost per index and step, control-rebuild seconds and cycles (medians over runs), then cycles per query per phase.
# Usage: python3 -I scripts/v15-summary.py results/V-15/table_<n>_<order>_cycles.txt <kept run files...>
import sys, re, statistics as st
ins, reb = {}, {}
for path in sys.argv[2:]:
    text = open(path).read()
    for line in re.findall(r"^control rebuild build_s .*", text, re.M):
        kv = dict(t.split("=", 1) for t in line.split() if "=" in t)
        for idx in ("ivf", "ivfpq", "hnsw"):
            reb.setdefault((kv["phase"], idx), []).append((float(kv[idx]), float(kv["cycles_" + idx])))
    for m in re.finditer(r"^insert index=(\w+) order=(\w+) step=(\d) count=\d+ ns_per_insert=(\S+) cycles_per_insert=(\S+) p_share=(\S+)", text, re.M):
        ins.setdefault((m[2], m[1], int(m[3])), []).append((float(m[4]), float(m[5]), float(m[6])))
print("insert: order index step | cycles/insert median (min-max) n | burst ns/insert median (n at >=3.3 GHz, p_share >= 0.99)")
for k in sorted(ins, key=lambda k: (k[0], ["flat", "ivf", "ivfpq", "hnsw"].index(k[1]), k[2])):
    cy = [c for _, c, p in ins[k] if p >= 0.99]
    burst = [ns for ns, c, p in ins[k] if p >= 0.99 and c / ns >= 3.3]
    burst_txt = f"{st.median(burst):.1f} ({len(burst)})" if burst else "- (0)"
    print(f"{k[0]} {k[1]} {k[2]} | {st.median(cy):.0f} ({min(cy):.0f}-{max(cy):.0f}) n={len(cy)} | {burst_txt}")
if reb:
    print("rebuild: phase index | build_s median (min-max) | cycles median, n")
for (phase, idx), v in sorted(reb.items(), key=lambda kv: (kv[0][0].startswith("delete"), kv[0])):
    secs, c = [x[0] for x in v], [x[1] for x in v]
    print(f"{phase} {idx} | {st.median(secs):.1f} ({min(secs):.1f}-{max(secs):.1f}) | {st.median(c) / 1e9:.1f}G, n={len(v)}")
build = re.search(r"^build .*", open(sys.argv[2]).read(), re.M)[0]
cfg = dict(t.split("=", 1) for t in build.split() if "=" in t)
nlist, pq_m = int(cfg["nlist"]), int(cfg["pq_m"])
work = {"flat": lambda kv: 1.0, "ivf": lambda kv: float(kv["scanned_per_query"]) + nlist,
        "hnsw": lambda kv: float(kv["dists_per_query"]),
        "ivfpq": lambda kv: float(kv["scored_per_query"]) + nlist + pq_m * 256 * int(kv["nprobe"])}
print("query: kind index phase live | recall cycles/query (touched x cycles/touched)")
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or p[1] != "cycles_per_touched":
        continue
    kv = dict(t.split("=", 1) for t in p[0].split() if "=" in t)
    kind = "control" if p[0].startswith("control") else "fresh"
    c = float(p[3].split()[0]) * work[kv["index"]](kv)
    print(f"{kind} {kv['index']} {kv['phase']} {kv['live']} | {float(kv['recall10']):.4f} {c / 1e3:.1f}K")
