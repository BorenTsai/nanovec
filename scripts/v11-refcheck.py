# V-11: our HNSW (V-09 summary) against usearch (refcheck output): both ef sweeps side by side, then distances per
# query at recall 0.90/0.95/0.99, log-interpolated between adjacent ef cells (a bound when the first cell is already above).
# Usage: python3 -I scripts/v11-refcheck.py results/V-09/summary_<n>.txt results/V-11/refcheck_<n>.txt
import sys, re, math

def curves(path, prefix):
    c = {}
    for line in open(path):
        m = re.match(prefix + r" m=(\d+) ef=(\d+) .*?recall(?:10)?=(\S+)", line)
        d = re.search(r"dists_per_query=(\S+)", line)
        if m and d:
            c.setdefault(int(m[1]), {})[int(m[2])] = (float(m[3]), float(d[1]))
    return {m: sorted(v.items()) for m, v in c.items()}

def at(curve, t):
    pts = [p for _, p in curve]
    if pts[0][0] >= t:
        return pts[0][1], "<="
    for (r0, d0), (r1, d1) in zip(pts, pts[1:]):
        if r0 < t <= r1:
            return d0 * math.exp(math.log(d1 / d0) * (t - r0) / (r1 - r0)), ""
    return None, "not reached"

ours, ref = curves(sys.argv[1], r"hnsw neon"), curves(sys.argv[2], r"usearch")
for m in sorted(ref):
    print(f"M={m}   ef | ours recall dists/query | usearch recall dists/query")
    for (ef, (ro, do)), (_, (rr, dr)) in zip(ours[m], ref[m]):
        print(f"  {ef:6d} |   {ro:.4f} {do:9.1f}       |   {rr:.4f} {dr:9.1f}")
    for t in (0.90, 0.95, 0.99):
        (do, bo), (dr, br) = at(ours[m], t), at(ref[m], t)
        ratio = f"{do / dr:.2f}" if do and dr and not (bo or br) else "n/a (bound)"
        print(f"  recall {t:.2f}: ours {bo}{do:.0f}, usearch {br}{dr:.0f} dists/query, ours/usearch = {ratio}")
