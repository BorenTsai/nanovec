# V-00: are id differences vs the provided 1M ground truth duplicate or distinct vectors? Usage: python -I v00-tie-kinds.py <data/sift>
import sys
import numpy as np

def rows(path, dtype):
    m = np.fromfile(path, dtype="<i4")
    m = m.reshape(-1, m[0] + 1)
    assert (m[:, 0] == m[0, 0]).all()
    return m[:, 1:].view(dtype)

D = sys.argv[1]
B = rows(f"{D}/sift_base.fvecs", "<f4")
ours = rows(f"{D}/gt_1000000.ivecs", "<i4")
given = rows(f"{D}/sift_groundtruth.ivecs", "<i4")[:1000]
pos_dup = pos_distinct = miss_dup = miss_distinct = 0
for o, g in zip(ours, given):
    for a, b in zip(o, g):
        if a != b:
            if (B[a] == B[b]).all():
                pos_dup += 1
            else:
                pos_distinct += 1
    for m in set(g.tolist()) - set(o.tolist()):
        if any((B[m] == B[x]).all() for x in o):
            miss_dup += 1
        else:
            miss_distinct += 1
print(f"positions with different ids: {pos_dup + pos_distinct} (duplicate vector {pos_dup}, distinct vector {pos_distinct})")
print(f"provided ids missing from our top-100: {miss_dup + miss_distinct} (duplicate of a vector in ours {miss_dup}, distinct {miss_distinct})")
