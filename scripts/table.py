# Median (min-max) of every comma-list metric per row key, over runs whose clock markers are within 10% of REF_NS.
# Usage: python3 -I scripts/table.py [--csv] [--min-pshare X] [--min-ghz X] <run files>
# Derived: gb_per_s when the key has d=; ghz (cycles/ns per rep) when a line has cycles. Filters drop single reps.
import sys, statistics, collections
args, csv, min_pshare, min_ghz = sys.argv[1:], False, None, None
while args and args[0].startswith("--"):
    opt = args.pop(0)
    if opt == "--csv":
        csv = True
    elif opt == "--min-pshare":
        min_pshare = float(args.pop(0))
    elif opt == "--min-ghz":
        min_ghz = float(args.pop(0))
    else:
        sys.exit(f"unknown option {opt}")
paths = args
REF_NS = 830.0  # marker: l2sq_scalar d=768 on a full-clock P-core
vals, kept, reps_all, drop_ps, drop_ghz = collections.defaultdict(list), 0, 0, 0, 0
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
        parsed = {t.split("=")[0]: [float(x) for x in t.split("=")[1].split(",")] for t in lists}
        per = next((u for u in ("row", "dist") if f"cycles_per_{u}" in parsed), None)
        if per:
            parsed["ghz"] = [c / ns for c, ns in zip(parsed[f"cycles_per_{per}"], parsed[f"ns_per_{per}"])]
        keep = None
        if min_pshare is not None or min_ghz is not None:
            keep = [True] * len(next(iter(parsed.values())))
            reps_all += len(keep)
        if min_pshare is not None:
            if "p_share" not in parsed:
                sys.exit(f"--min-pshare: {path} has a data line without p_share: {line[:80]}")
            drop_ps += sum(k and p < min_pshare for k, p in zip(keep, parsed["p_share"]))
            keep = [k and p >= min_pshare for k, p in zip(keep, parsed["p_share"])]
        if min_ghz is not None:
            if "ghz" not in parsed:
                sys.exit(f"--min-ghz: {path} has a data line without cycles: {line[:80]}")
            drop_ghz += sum(k and g < min_ghz for k, g in zip(keep, parsed["ghz"]))
            keep = [k and g >= min_ghz for k, g in zip(keep, parsed["ghz"])]
        for name, xs in parsed.items():
            vals[(key, name)] += xs if keep is None else [x for x, k in zip(xs, keep) if k]
print(f"{'# ' if csv else ''}runs={len(paths)} kept={kept} discarded={len(paths) - kept}")
if min_pshare is not None or min_ghz is not None:
    print(f"{'# ' if csv else ''}min_pshare={min_pshare} min_ghz={min_ghz} reps={reps_all} "
          f"dropped_below_min_pshare={drop_ps} dropped_below_min_ghz={drop_ghz} kept_reps={reps_all - drop_ps - drop_ghz}")
dims = {key: int(t[2:]) for key, _ in vals for t in key.split() if t.startswith("d=")}
for (key, name), v in list(vals.items()):
    if name == "ns_per_row" and key in dims:
        vals[(key, "gb_per_s")] = [4 * dims[key] / x for x in v]
if csv:
    print("key,metric,n,median,min,max")
for (key, name), v in vals.items():
    if not v:
        continue
    m, lo, hi = statistics.median(v), min(v), max(v)
    print(f"{key},{name},{len(v)},{m:.3f},{lo:.3f},{hi:.3f}" if csv else f"{key} | {name} | n={len(v)} | {m:.3f} ({lo:.3f}-{hi:.3f})")
