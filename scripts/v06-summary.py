# V-06 summary CSV (stdout): per rung × set × d × model × kernel, with the M1 reporting policy applied.
# Usage: python3 -I scripts/v06-summary.py results/V-06   (notes: scripts/NOTES.md)
import sys, re, glob, subprocess, statistics
d = sys.argv[1]
def table(files, *flags):
    out = subprocess.run([sys.executable, "-I", "scripts/table.py", *flags, *files], capture_output=True, text=True, check=True).stdout
    rows, head = {}, [l for l in out.splitlines() if l.startswith(("runs=", "min_pshare="))]
    for l in out.splitlines():
        p = [x.strip() for x in l.split("|")]
        if len(p) == 4:
            k = " ".join(t for t in p[0].split() if not t.startswith(("recall10=", "n=")))
            rows.setdefault(k, {})[p[1]] = (float(p[3].split()[0]), int(p[2][2:]))
    return rows, head
NAN = (float("nan"), 0)

def morsel_row(m):
    # Multi-thread: unfiltered ns and p_share; cycles are summed over all threads.
    ns, nn = m["ns_per_row"]
    return ns, nn, m["cycles_per_row"][0], m["p_share"][0], "multi-thread: unfiltered; cycles summed over threads"

def single_row(ps, fast):
    # Single-thread: cycles and p_share from --min-pshare; ns from reps that also ran at >= 3.3 GHz.
    ns, nn = fast.get("ns_per_row", NAN)
    note = "single-thread: ns at >=3.3 GHz" if nn else "single-thread: clock-dependent (no rep >=3.3 GHz); compare cycles"
    return ns, nn, ps.get("cycles_per_row", NAN)[0], ps.get("p_share", NAN)[0], note

print("n,set,d,model,kernel,threads,kept_runs,ns_per_row,ns_n,cycles_per_row,p_share,gb_per_s,note")
for pre in sorted({re.sub(r"-\d+_run\d+\.txt$", "", f.split("/")[-1]) for f in glob.glob(f"{d}/n*_run*.txt")}):
    files = sorted(glob.glob(f"{d}/{pre}-[0-9]*_run*.txt"))
    n = int(re.match(r"n(\d+)-", pre).group(1))
    raw, head = table(files)
    kept = re.search(r"kept=(\d+)", head[0]).group(1)
    ps, _ = table(files, "--min-pshare", "0.99")
    fast, _ = table(files, "--min-pshare", "0.99", "--min-ghz", "3.3")
    for k, m in raw.items():
        model, kernel, st, dd = k.split()
        dim = int(dd[2:])
        row = morsel_row(m) if model.startswith("morsel") else single_row(ps.get(k, {}), fast.get(k, {}))
        ns, nn, cyc, share, note = row
        threads = int(model[6:]) if model.startswith("morsel") else 1
        gbs = 4 * dim / ns if ns == ns else float("nan")
        print(f"{n},{st[4:]},{dim},{model},{kernel},{threads},{kept},{ns:.3f},{nn},{cyc:.2f},{share:.3f},{gbs:.2f},{note}")
