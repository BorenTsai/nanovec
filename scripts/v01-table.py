# V-01: per cell over all reps of all runs: median (min-max), per-run median range, reps within 1.1x of the
# fastest (a P-core estimate on a contended machine), and GB/s at the median and at the minimum.
# Runs whose start or end clock marker is >10% off the P-core reference are discarded (CLAUDE.md).
# Usage: python3 -I v01-table.py results/V-01/<tag>_run*.txt
import sys, statistics, collections
REF_NS = 830.0  # l2sq_scalar d=768 L1 on a full-clock P-core
reps, meds, nbytes, kept = collections.defaultdict(list), collections.defaultdict(list), {}, 0
for path in sys.argv[1:]:
    lines = open(path).read().splitlines()
    marks = [statistics.median(float(x) for x in l.split("=")[1].split(",")) for l in lines if l.startswith("marker ")]
    ok = len(marks) == 2 and all(abs(m / REF_NS - 1) <= 0.10 for m in marks)
    print(f"{path} markers_ns={[round(m, 1) for m in marks]} {'kept' if ok else 'DISCARDED'}")
    if not ok:
        continue
    kept += 1
    for line in lines:
        f = line.split()
        if len(f) == 7 and f[6].startswith("ns_per_dist="):
            key = tuple(f[:4])
            ns = [float(x) for x in f[6].split("=")[1].split(",")]
            reps[key] += ns
            meds[key].append(statistics.median(ns))
            nbytes[key] = int(f[5].split("=")[1])
print(f"runs={len(sys.argv) - 1} kept={kept} discarded={len(sys.argv) - 1 - kept}")
print("metric kernel d cond | n | ns/dist median (min-max) | per-run medians min-max | reps <= 1.1x min | GB/s at median / at min")
for k, v in reps.items():
    m = statistics.median(v)
    fast = sum(x <= 1.1 * min(v) for x in v)
    print(" ".join(k), f"| {len(v)} | {m:.2f} ({min(v):.2f}-{max(v):.2f}) | {min(meds[k]):.2f}-{max(meds[k]):.2f} | {fast}/{len(v)} | {nbytes[k] / m:.1f} / {nbytes[k] / min(v):.1f}")
