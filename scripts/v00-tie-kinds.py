# V-00: classify id differences between our 1M ground truth and the provided one. Usage: python -I v00-tie-kinds.py <data/sift>
import sys, numpy as np

def rows(path, dtype):
    m = np.fromfile(path, dtype="<i4"); d = m[0]; m = m.reshape(-1, d + 1)
    assert (m[:, 0] == d).all(); return m[:, 1:].view(dtype)

D = sys.argv[1]
B = rows(f"{D}/sift_base.fvecs", "<f4"); Q = rows(f"{D}/sift_query.fvecs", "<f4")[:1000].astype(np.float64)
ours = rows(f"{D}/gt_1000000.ivecs", "<i4"); given = rows(f"{D}/sift_groundtruth.ivecs", "<i4")[:1000]
same = lambda a, b: bool((B[a] == B[b]).all())
dist = lambda q, i: float(((B[i] - Q[q]) ** 2).sum())
pos = {"same_vector": 0, "distinct_vector": 0, "unequal_distance": 0}
top1 = {"same_vector": 0, "distinct_vector": 0}
miss = {"duplicates_a_vector_in_ours": 0, "distinct_from_all_ours": 0, "not_tied_with_our_100th": 0}
for q in range(1000):
    o, g = ours[q], given[q]
    for i in np.nonzero(o != g)[0]:
        pos["unequal_distance"] += dist(q, o[i]) != dist(q, g[i])
        pos["same_vector" if same(o[i], g[i]) else "distinct_vector"] += 1
        if i == 0: top1["same_vector" if same(o[0], g[0]) else "distinct_vector"] += 1
    for m in set(g.tolist()) - set(o.tolist()):
        miss["not_tied_with_our_100th"] += dist(q, m) != dist(q, o[-1])
        miss["duplicates_a_vector_in_ours" if any(same(m, x) for x in o) else "distinct_from_all_ours"] += 1
print("positions with different ids (of 100000):", sum(pos.values()) - pos["unequal_distance"], pos)
print("rank-1 differences:", top1)
print("provided ids missing from our top-100:", sum(miss.values()) - miss["not_tied_with_our_100th"], miss)
