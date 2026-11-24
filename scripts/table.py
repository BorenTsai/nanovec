# Median (min-max) of every comma-list metric per row key, over runs whose clock markers pass. Notes: scripts/NOTES.md.
# Usage: python3 -I scripts/table.py [--no-marker-gate] [--min-pshare X] [--min-ghz X] <run files>
import sys, statistics, collections
args, gate, min_pshare, min_ghz = sys.argv[1:], True, None, None
while args and args[0].startswith("--"):
    opt = args.pop(0)
    if opt == "--no-marker-gate":
        gate = False
    elif opt == "--min-pshare":
        min_pshare = float(args.pop(0))
    elif opt == "--min-ghz":
        min_ghz = float(args.pop(0))
    else:
        sys.exit(f"unknown option {opt}")
paths = args
REF_NS = 830.0  # marker: l2sq_scalar d=768 on a full-clock P-core
vals, kept, reps_all = collections.defaultdict(list), 0, 0
filters = [("p_share", min_pshare, "--min-pshare needs p_share"), ("ghz", min_ghz, "--min-ghz needs cycles")]
drops = {f: 0 for f, _, _ in filters}
for path in paths:
    lines = open(path).read().splitlines()
    marks = [statistics.median(float(x) for x in l.split("=")[1].split(",")) for l in lines if l.startswith("marker ")]
    ok = not gate or len(marks) == 2 and all(abs(m / REF_NS - 1) <= 0.10 for m in marks)
    print(f"{path} markers_ns={[round(m, 1) for m in marks]} {'kept' if ok else 'DISCARDED'}")
    if not ok:
        continue
    kept += 1
    for line in lines:
        toks = line.split()
        lists = [t for t in toks if "=" in t and "," in t]
        if not lists or line.startswith(("marker ", "build ")):
            continue
        key = " ".join(t for t in toks if t not in lists and not t.startswith("passes="))
        parsed = {t.split("=")[0]: [float(x) for x in t.split("=")[1].split(",")] for t in lists}
        per = next((u for u in ("row", "dist", "touched") if f"cycles_per_{u}" in parsed), None)
        if per:
            parsed["ghz"] = [c / ns for c, ns in zip(parsed[f"cycles_per_{per}"], parsed[f"ns_per_{per}"])]
        keep = None
        for field, lo, need in filters:
            if lo is None:
                continue
            if field not in parsed:
                sys.exit(f"{need}: {path} has a data line without it: {line[:80]}")
            if keep is None:
                keep = [True] * len(parsed[field])
                reps_all += len(keep)
            drops[field] += sum(k and x < lo for k, x in zip(keep, parsed[field]))
            keep = [k and x >= lo for k, x in zip(keep, parsed[field])]
        for name, xs in parsed.items():
            vals[(key, name)] += xs if keep is None else [x for x, k in zip(xs, keep) if k]
print(f"runs={len(paths)} kept={kept} discarded={len(paths) - kept}")
if reps_all:
    print(f"min_pshare={min_pshare} min_ghz={min_ghz} reps={reps_all} "
          f"dropped_below_min_pshare={drops['p_share']} dropped_below_min_ghz={drops['ghz']} "
          f"kept_reps={reps_all - sum(drops.values())}")
dims = {key: int(t[2:]) for key, _ in vals for t in key.split() if t.startswith("d=")}
for (key, name), v in list(vals.items()):
    if name == "ns_per_row" and key in dims:
        vals[(key, "gb_per_s")] = [4 * dims[key] / x for x in v]
for (key, name), v in vals.items():
    if not v:
        continue
    m, lo, hi = statistics.median(v), min(v), max(v)
    print(f"{key} | {name} | n={len(v)} | {m:.3f} ({lo:.3f}-{hi:.3f})")
