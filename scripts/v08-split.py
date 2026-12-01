# V-08: split IVF-PQ cycles/query into table entries, codes and re-rank (least squares over nprobe at rerank=0).
# Usage: python3 -I scripts/v08-split.py results/V-08/table_<n>_cycles.txt
import sys, re
import numpy as np
rows={}
for line in open(sys.argv[1]):
    p=[x.strip() for x in line.split("|")]
    if len(p)!=4 or p[1]!="cycles_per_touched": continue
    m=re.search(r"^ivfpq neon nlist=(\d+) m=(\d+) nprobe=(\d+) rerank=(\d+) scanned_per_query=(\S+) table_entries=(\S+).* recall10=(\S+)",p[0])
    if not m: continue
    nl,mm,npb,rr=map(int,m.groups()[:4]); sc,tab,rec=map(float,m.groups()[4:])
    q=float(p[3].split()[0])*(sc+nl+tab)
    rows[(mm,npb,rr)]=(q,sc,tab,rec,nl)
for mm in (8,16,32):
    print(f"m={mm} recall rerank=0 by nprobe:", {npb:rows[(mm,npb,0)][3] for npb in (1,4,16,64)})
    A=[[1,rows[(mm,npb,0)][2],rows[(mm,npb,0)][1]] for npb in (1,4,16,64)]
    y=[rows[(mm,npb,0)][0] for npb in (1,4,16,64)]
    c,res,_,_=np.linalg.lstsq(np.array(A,float),np.array(y),rcond=None)
    fit=np.array(A,float)@c
    print(f"  fit Q0: const={c[0]/1e3:.0f}K cyc, per table entry={c[1]:.2f}, per code={c[2]:.2f}; max rel err={max(abs(fit-y)/y):.3f}")
    for npb in (1,4,16,64):
        q0,sc,tab,_,_=rows[(mm,npb,0)]
        print(f"  nprobe={npb}: Q0={q0/1e6:.3f}M  table={c[1]*tab/q0:.0%} codes={c[2]*sc/q0:.0%}  " + "  ".join(f"rr{rr}: +{(rows[(mm,npb,rr)][0]-q0)/rr:.0f}/cand rec={rows[(mm,npb,rr)][3]:.3f}" for rr in (10,40,160,640)))
