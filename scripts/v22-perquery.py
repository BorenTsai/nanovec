# V-22: cycles per query of finding a filter's matches and of pre-filter end to end (find + scan), per column, selectivity
# and finder: table.py's cycles_per_row × matches_per_query. Usage: python3 -I scripts/v22-perquery.py <table.py output>
import sys, re
cells = {}
for line in open(sys.argv[1]):
    p = [x.strip() for x in line.split("|")]
    if len(p) != 4 or p[1] != "cycles_per_row":
        continue
    med, lo, hi = (float(x) for x in re.match(r"(\S+) \((\S+)-(\S+)\)", p[3]).groups())
    m = re.match(r"(find|prefilter) via=(\S+)(?: kind=(\S+))? col=(\S+) selectivity=(\S+) .*matches_per_query=(\S+)", p[0])
    if not m:
        print(f"{p[0]} cycles_per_row={med:.2f} ({lo:.2f}-{hi:.2f})")  # builds and inserts
        continue
    cell, via, kind, col, s, per_query = m.groups()
    finder, q = via + (f"/{kind}" if kind else ""), float(per_query)
    cells.setdefault((col, s), []).append((cell, med * q, lo * q, hi * q, finder))
for (col, s), rows in cells.items():
    for cell, med, lo, hi, finder in sorted(rows):
        print(f"col={col} selectivity={s} {cell} via={finder} cycles_per_query={med / 1e3:.1f}K ({lo / 1e3:.1f}-{hi / 1e3:.1f}K)")
