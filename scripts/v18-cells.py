# V-18, V-26: per-cell PMC counts per row or query for one run recorded by scripts/v18-record.sh or v26-record.sh.
# Notes: scripts/NOTES.md. Usage: python3 -I scripts/v18-cells.py <toc.xml> <samples.xml.gz> <stamped stdout>
import sys, re, gzip, statistics, datetime, bisect
import xml.etree.ElementTree as ET

def rows(f):
    """(time_ns, tid, core, [counter values]) per time sample, and the first row's tid (the main thread); xctrace's
    id/ref compression resolved."""
    ids, out, main = {}, [], None
    for _, row in ET.iterparse(f):
        if row.tag != "row":
            continue
        cells = []
        for c in row:
            if "ref" in c.attrib:
                c = ids[c.attrib["ref"]]
            elif "id" in c.attrib:
                ids[c.attrib["id"]] = c
            cells.append(c)
        t, th, core, pmc = cells[0], cells[1], cells[2], cells[-1]
        main = main or th.find("tid").text
        if pmc.tag == "pmc-events" and core.tag == "core":
            out.append((int(t.text), th.find("tid").text, int(core.text), [int(x) for x in pmc.text.split()]))
        row.clear()
    return out, main

toc = open(sys.argv[1]).read()
t0 = datetime.datetime.fromisoformat(re.search(r"<start-date>(.*?)</start-date>", toc).group(1)).timestamp()
table = re.search(r'<table [^>]*schema="kdebug-counters-with-time-sample"[^>]*>', toc).group(0)
attr = re.search(r'pmc-events="([^"]*)"', table).group(1)  # attribute order varies between traces
events = re.findall(r"&quot;([A-Z0-9_]+)&quot;", attr)
cyc, TRIM = events.index("FIXED_CYCLES"), 0.03  # s cut from both ends of each cell window
cells, prev, nq = [], None, None
for line in open(sys.argv[3]):
    wall, text = line.split(" ", 1)
    rel = float(wall) - t0
    f = dict(t.split("=", 1) for t in text.split() if "=" in t)
    if text.startswith("qos_"):
        nq = int(f["nq"])
    if text.startswith("marker start"):
        prev = rel
    elif prev is not None:  # each line after the start marker closes the window that a cell line covers
        unit = "row" if "cycles_per_row" in f else "query"
        if "passes" in f and f"cycles_per_{unit}" in f:
            cpu = statistics.median(float(x) for x in f[f"cycles_per_{unit}"].split(","))
            per_pass = nq if unit == "query" else int(f.get("inserts_per_clone", f["n"]))
            cells.append((text.split(" passes=")[0], prev, rel, cpu, int(f["passes"]), per_pass, unit, "threads" in f))
        prev = rel
r, main = rows(gzip.open(sys.argv[2]))
by_tid = {}
for s in r:
    by_tid.setdefault(s[1], []).append(s)
pairs = sorted((a, b) for ss in by_tid.values() for a, b in zip(ss, ss[1:]))  # a thread's consecutive samples
starts = [a[0] for a, _ in pairs]
unit = cells[0][6]
assert all(c[6] == unit for c in cells), "one unit (row or query) per run"
print(f"events={','.join(events)} samples={len(r)} trim_s={TRIM}")
print(f"cell | binary_cycles_per_{unit} | coverage | " + " | ".join(f"{e}_per_{unit}" for e in events if e != "FIXED_CYCLES") + " | intervals kept/cross-core")
for key, lo, hi, cpu, passes, per_pass, _, workers in cells:
    full, trimmed, kept, cross = [0] * len(events), [0] * len(events), 0, 0
    for a, b in pairs[bisect.bisect_left(starts, lo * 1e9):bisect.bisect_right(starts, hi * 1e9)]:
        if b[0] / 1e9 > hi or (workers and a[1] == main):  # threaded cells: worker threads only
            continue
        if a[2] != b[2]:
            cross += 1  # per-core counters: a delta across cores is meaningless
            continue
        d = [y - x for x, y in zip(a[3], b[3])]
        full = [s + x for s, x in zip(full, d)]
        if a[0] / 1e9 >= lo + TRIM and b[0] / 1e9 <= hi - TRIM:
            trimmed = [s + x for s, x in zip(trimmed, d)]
            kept += 1
    coverage = full[cyc] / (cpu * (7 * passes - 1) * per_pass)  # bench::reps runs 2p - 1 calibration + 5p timed passes
    per_unit = [trimmed[i] / trimmed[cyc] * cpu for i, e in enumerate(events) if e != "FIXED_CYCLES"]
    print(f"{key} | {cpu:.1f} | {coverage:.3f} | " + " | ".join(f"{x:.3f}" for x in per_unit) + f" | {kept}/{cross}")
