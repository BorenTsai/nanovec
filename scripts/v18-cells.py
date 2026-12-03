# V-18: per-cell PMC counts per row for one `access` run recorded by scripts/v18-record.sh. Notes: scripts/NOTES.md.
# Usage: python3 -I scripts/v18-cells.py <toc.xml> <samples.xml.gz> <stamped stdout>
import sys, re, gzip, statistics, datetime
import xml.etree.ElementTree as ET

def rows(f):
    """(time_ns, tid, core, [counter values]) per time sample; xctrace's id/ref compression resolved."""
    ids, out = {}, []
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
        if pmc.tag == "pmc-events" and core.tag == "core":
            tid = th.find("tid")
            tid = ids[tid.attrib["ref"]].text if "ref" in tid.attrib else tid.text
            out.append((int(t.text), tid, int(core.text), [int(x) for x in pmc.text.split()]))
        row.clear()
    return out

toc = open(sys.argv[1]).read()
t0 = datetime.datetime.fromisoformat(re.search(r"<start-date>(.*?)</start-date>", toc).group(1)).timestamp()
attr = re.search(r'pmc-events="([^"]*)" schema="kdebug-counters-with-time-sample"', toc).group(1)
events = re.findall(r"&quot;([A-Z0-9_]+)&quot;", attr)
cyc, TRIM = events.index("FIXED_CYCLES"), 0.03  # s cut from both ends of each cell window
cells, prev = [], None
for line in open(sys.argv[3]):
    wall, text = line.split(" ", 1)
    rel = float(wall) - t0
    if text.startswith("marker start"):
        prev = rel
    elif text.split()[0] in ("contiguous", "random", "dependent", "dependent_l2") and prev is not None:
        f = dict(t.split("=", 1) for t in text.split() if "=" in t)
        cpr = statistics.median(float(x) for x in f["cycles_per_row"].split(","))
        cells.append((" ".join(text.split()[:3]), prev, rel, cpr, int(f["passes"]), int(f["n"])))
        prev = rel
r = rows(gzip.open(sys.argv[2]))
tid = statistics.mode(x[1] for x in r)
r = [x for x in r if x[1] == tid]
print(f"events={','.join(events)} samples={len(r)} trim_s={TRIM}")
print("cell | binary_cycles_per_row | coverage | " + " | ".join(f"{e}_per_row" for e in events if e != "FIXED_CYCLES") + " | intervals kept/cross-core")
for key, lo, hi, cpr, passes, n in cells:
    full, trimmed, kept, cross = [0] * len(events), [0] * len(events), 0, 0
    for a, b in zip(r, r[1:]):
        if a[0] / 1e9 < lo or b[0] / 1e9 > hi:
            continue
        if a[2] != b[2]:
            cross += 1  # per-core counters: a delta across cores is meaningless
            continue
        d = [y - x for x, y in zip(a[3], b[3])]
        full = [s + x for s, x in zip(full, d)]
        if a[0] / 1e9 >= lo + TRIM and b[0] / 1e9 <= hi - TRIM:
            trimmed = [s + x for s, x in zip(trimmed, d)]
            kept += 1
    coverage = full[cyc] / (cpr * (7 * passes - 1) * n)  # bench::reps runs 2p - 1 calibration + 5p timed passes
    per_row = [trimmed[i] / trimmed[cyc] * cpr for i, e in enumerate(events) if e != "FIXED_CYCLES"]
    print(f"{key} | {cpr:.1f} | {coverage:.3f} | " + " | ".join(f"{x:.3f}" for x in per_row) + f" | {kept}/{cross}")
