//! HNSW: random levels, greedy descent on upper layers, ef-beam search on layer 0, heuristic neighbour
//! selection; adjacency in flat fixed-capacity arrays per layer; search counts hops and distances. Notes: src/NOTES.md.
use crate::data::{splitmix64, Vecs};
use crate::exec::volcano::Cand;
use crate::kernels::Kernel;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const NONE: u32 = u32::MAX;

/// ef values V-09 sweeps; V-15 fixes the smallest of them reaching recall 0.95 (bench::pick).
pub const EF_SWEEP: [usize; 7] = [10, 20, 40, 80, 160, 320, 640];

/// One layer: node v's neighbours are `nbrs[slot[v]·cap ..][..len[slot[v]]]`; `slot[v]` = NONE if v is absent.
#[derive(Clone)]
struct Layer {
    cap: usize,
    slot: Vec<u32>,
    len: Vec<u16>,
    nbrs: Vec<u32>,
}

impl Layer {
    fn neighbours(&self, v: u32) -> &[u32] {
        let s = self.slot[v as usize] as usize;
        &self.nbrs[s * self.cap..s * self.cap + self.len[s] as usize]
    }
    fn set(&mut self, v: u32, ns: &[u32]) {
        let s = self.slot[v as usize] as usize;
        self.nbrs[s * self.cap..s * self.cap + ns.len()].copy_from_slice(ns);
        self.len[s] = ns.len() as u16;
    }
}

/// Per-query work: `hops` = expanded nodes (each waits on the heap state the previous expansion left, so the
/// hop count is the dependent chain); `dists` = distance computations.
#[derive(Default)]
pub struct Stats {
    pub hops: usize,
    pub dists: usize,
}

#[derive(Clone)]
pub struct Hnsw {
    m: usize,
    /// Level of every node, drawn up front so rows can be inserted later in any order (V-15).
    levels: Vec<usize>,
    /// Entry point and its level; None until the first insert.
    entry: Option<(u32, usize)>,
    layers: Vec<Layer>,
    kernel: Kernel,
    /// Prefetch every neighbour's row before scoring any of them (V-10); off by default, results unchanged.
    pub prefetch: bool,
}

thread_local! {
    /// Epoch-stamped visited marks (no per-search clearing), one array per thread so threads can share a graph.
    static VISITED: std::cell::Cell<(Vec<u32>, u32)> = const { std::cell::Cell::new((Vec::new(), 0)) };
}

/// PRFM PLDL1KEEP on each 128-byte line (M2's line size) of `row`, as stable inline asm (V-10).
fn prefetch<T>(row: &[T]) {
    const LINE: usize = 128;
    for a in (row.as_ptr() as usize & !(LINE - 1)..row.as_ptr_range().end as usize).step_by(LINE) {
        // SAFETY: PRFM is a hint: it never faults and changes no memory, registers or flags.
        unsafe { std::arch::asm!("prfm pldl1keep, [{a}]", a = in(reg) a, options(nostack, readonly, preserves_flags)) };
    }
}

impl Hnsw {
    /// Inserts rows 0..n in order: levels drawn with mL = 1/ln M (seeded); M links out per new node, cap 2M on layer 0.
    pub fn build(base: &Vecs<f32>, m: usize, ef_construction: usize, seed: u64, kernel: Kernel) -> Hnsw {
        let mut g = Hnsw::new(base.n(), m, seed, kernel);
        for v in 0..base.n() {
            g.insert(base, v as u32, ef_construction);
        }
        g
    }

    /// An empty graph with room for rows 0..n: levels drawn and adjacency allocated, nothing inserted yet.
    pub fn new(n: usize, m: usize, seed: u64, kernel: Kernel) -> Hnsw {
        let (ml, mut x) = (1.0 / (m as f64).ln(), seed);
        let mut level = || {
            let u = ((splitmix64(&mut x) >> 11) as f64 / (1u64 << 53) as f64).max(1e-300);
            (-u.ln() * ml) as usize
        };
        let levels: Vec<usize> = (0..n).map(|_| level()).collect();
        let top = levels.iter().copied().max().unwrap_or(0);
        let layers = (0..=top)
            .map(|l| {
                let cap = if l == 0 { 2 * m } else { m };
                let (mut slot, mut count) = (vec![NONE; n], 0u32);
                for v in (0..n).filter(|&v| levels[v] >= l) {
                    slot[v] = count;
                    count += 1;
                }
                Layer { cap, slot, len: vec![0; count as usize], nbrs: vec![0; count as usize * cap] }
            })
            .collect();
        Hnsw { m, levels, entry: None, layers, kernel, prefetch: false }
    }

    /// Inserts row `v` of `base` (the same step for build and for later inserts, V-15). Each row once.
    pub fn insert(&mut self, base: &Vecs<f32>, v: u32, ef_construction: usize) {
        let lv = self.levels[v as usize];
        let Some((entry, top)) = self.entry else {
            self.entry = Some((v, lv));
            return;
        };
        let (q, mut stats) = (base.row(v as usize), Stats::default());
        let mut eps = vec![entry];
        for l in (lv + 1..=top).rev() {
            eps = vec![self.greedy(base, q, self.kernel, eps[0], l, &mut stats)];
        }
        for l in (0..=lv.min(top)).rev() {
            let w = self.search_layer(base, q, self.kernel, &eps, ef_construction, l, &mut stats, usize::MAX, |_| true);
            // Paper Alg. 1: a new node links to M neighbours on every layer; the 2M cap on layer 0 only
            // bounds back-links (re-pruned in `link`).
            let chosen = self.select(base, &w, self.m);
            self.layers[l].set(v, &chosen);
            for &e in &chosen {
                self.link(base, e, v, l);
            }
            eps = w.iter().map(|c| c.1).collect();
        }
        if lv > top {
            self.entry = Some((v, lv));
        }
    }

    /// Adds `v` to `e`'s list on layer `l`; if full, re-selects e's neighbours with the heuristic.
    fn link(&mut self, base: &Vecs<f32>, e: u32, v: u32, l: usize) {
        let mut ns = self.layers[l].neighbours(e).to_vec();
        ns.push(v);
        if ns.len() > self.layers[l].cap {
            let pe = base.row(e as usize);
            let dist = |u: u32| Cand((self.kernel)(pe, base.row(u as usize)), u, ());
            let mut cands: Vec<Cand<()>> = ns.iter().map(|&u| dist(u)).collect();
            cands.sort();
            ns = self.select(base, &cands, self.layers[l].cap);
        }
        self.layers[l].set(e, &ns);
    }

    /// Heuristic selection (Malkov & Yashunin, Alg. 4, keepPrunedConnections): nearest-first, keep a candidate only
    /// if it is closer to the query than to every one kept; then fill up to `cap` with the nearest pruned ones.
    fn select(&self, base: &Vecs<f32>, cands: &[Cand<()>], cap: usize) -> Vec<u32> {
        let (mut kept, mut pruned): (Vec<u32>, Vec<u32>) = (Vec::with_capacity(cap), Vec::new());
        for c in cands {
            if kept.len() == cap {
                break;
            }
            let pc = base.row(c.1 as usize);
            if kept.iter().all(|&r| c.0 < (self.kernel)(pc, base.row(r as usize))) {
                kept.push(c.1);
            } else {
                pruned.push(c.1);
            }
        }
        let room = cap - kept.len();
        kept.extend(pruned.into_iter().take(room));
        kept
    }

    /// With `prefetch` on, issues loads for every row in `ns` before any of their distances is computed.
    fn prefetch_rows<T>(&self, base: &Vecs<T>, ns: &[u32]) {
        if self.prefetch {
            ns.iter().for_each(|&u| prefetch(base.row(u as usize)));
        }
    }

    /// Greedy walk to a local minimum on layer `l` (ef = 1).
    fn greedy<T>(&self, base: &Vecs<T>, q: &[T], kernel: Kernel<T>, mut cur: u32, l: usize, st: &mut Stats) -> u32 {
        let mut d = kernel(q, base.row(cur as usize));
        st.dists += 1;
        loop {
            st.hops += 1;
            let ns = self.layers[l].neighbours(cur);
            self.prefetch_rows(base, ns);
            let mut best = (d, cur);
            for &u in ns {
                let du = kernel(q, base.row(u as usize));
                st.dists += 1;
                if (du, u) < best {
                    best = (du, u);
                }
            }
            if best.1 == cur {
                return cur;
            }
            (d, cur) = best;
        }
    }

    /// Beam search on layer `l` from `eps`: up to `ef` nearest with `keep(id)` true, by (distance, id). Nodes failing
    /// `keep` (V-15 tombstones) are expanded, never returned; expansion stops once `st.dists` reaches `budget` (V-21).
    #[allow(clippy::too_many_arguments)]
    fn search_layer<T>(
        &self, base: &Vecs<T>, q: &[T], kernel: Kernel<T>, eps: &[u32], ef: usize, l: usize, st: &mut Stats,
        budget: usize, keep: impl Fn(u32) -> bool,
    ) -> Vec<Cand<()>> {
        let mut vis = VISITED.take();
        if vis.0.len() < self.levels.len() {
            vis.0 = vec![0; self.levels.len()];
        }
        vis.1 += 1;
        let stamp = vis.1;
        let (mut cand, mut res) = (BinaryHeap::new(), BinaryHeap::new());
        for &e in eps {
            vis.0[e as usize] = stamp;
            let d = kernel(q, base.row(e as usize));
            st.dists += 1;
            cand.push(Reverse(Cand(d, e, ())));
            if keep(e) {
                res.push(Cand(d, e, ()));
            }
        }
        while res.len() > ef {
            res.pop();
        }
        while let Some(Reverse(c)) = cand.pop() {
            if (res.len() >= ef && res.peek().is_some_and(|w: &Cand<()>| c > *w)) || st.dists >= budget {
                break;
            }
            st.hops += 1;
            let ns = self.layers[l].neighbours(c.1);
            self.prefetch_rows(base, ns);
            for &u in ns {
                if vis.0[u as usize] == stamp {
                    continue;
                }
                vis.0[u as usize] = stamp;
                let du = kernel(q, base.row(u as usize));
                st.dists += 1;
                let cu = Cand(du, u, ());
                if res.len() < ef || res.peek().is_some_and(|w| cu < *w) {
                    cand.push(Reverse(cu));
                    if keep(u) {
                        res.push(cu);
                        if res.len() > ef {
                            res.pop();
                        }
                    }
                }
            }
        }
        VISITED.set(vis);
        res.into_sorted_vec()
    }

    /// Top-k ids (ties by lower id) with beam width `ef` (≥ k) on layer 0, and the query's work counters.
    pub fn search(&self, base: &Vecs<f32>, q: &[f32], k: usize, ef: usize) -> (Vec<u32>, Stats) {
        self.search_with(base, q, k, ef, |_| true)
    }

    /// `search` returning only ids with `keep(id)` true (V-15 tombstones); dead nodes are still traversed.
    pub fn search_with(&self, base: &Vecs<f32>, q: &[f32], k: usize, ef: usize, keep: impl Fn(u32) -> bool) -> (Vec<u32>, Stats) {
        self.search_rows(base, q, self.kernel, k, ef, usize::MAX, keep)
    }

    /// `search_with` over rows of any type T scored by `kernel` (V-16 walks the f32-built graph with u8 rows), its
    /// layer-0 beam cut once the query has computed `budget` distances (V-21's cap; usize::MAX = none).
    #[allow(clippy::too_many_arguments)]
    pub fn search_rows<T>(
        &self, base: &Vecs<T>, q: &[T], kernel: Kernel<T>, k: usize, ef: usize, budget: usize,
        keep: impl Fn(u32) -> bool,
    ) -> (Vec<u32>, Stats) {
        let mut st = Stats::default();
        let Some((mut cur, top)) = self.entry else { return (Vec::new(), st) };
        for l in (1..=top).rev() {
            cur = self.greedy(base, q, kernel, cur, l, &mut st);
        }
        let w = self.search_layer(base, q, kernel, &[cur], ef.max(k), 0, &mut st, budget, keep);
        (w.into_iter().take(k).map(|c| c.1).collect(), st)
    }

    /// Mean (hops, distances) per query of `search_with` over all `queries` (V-09's work counters).
    pub fn mean_stats(&self, base: &Vecs<f32>, queries: &Vecs<f32>, k: usize, ef: usize, keep: impl Fn(u32) -> bool) -> (f64, f64) {
        let st = (0..queries.n()).map(|q| self.search_with(base, queries.row(q), k, ef, &keep).1);
        let (hops, dists) = st.fold((0, 0), |a, s| (a.0 + s.hops, a.1 + s.dists));
        (hops as f64 / queries.n() as f64, dists as f64 / queries.n() as f64)
    }

    /// Adjacency bytes: neighbour arrays, lengths and slot maps over all layers.
    pub fn bytes(&self) -> usize {
        self.layers.iter().map(|l| 4 * (l.nbrs.len() + l.slot.len()) + 2 * l.len.len()).sum()
    }

    /// Adjacency bytes a graph allocated for only the `inserted` nodes would hold (V-15; `bytes` counts all n).
    pub fn bytes_used(&self, inserted: impl Fn(u32) -> bool) -> usize {
        let per = |v: usize| (0..=self.levels[v]).map(|l| 4 * self.layers[l].cap + 4 + 2).sum::<usize>();
        (0..self.levels.len()).filter(|&v| inserted(v as u32)).map(per).sum()
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// Largest neighbour count on any node of layer `l`, and layer `l`'s cap.
    #[cfg(test)]
    pub fn max_degree(&self, l: usize) -> (usize, usize) {
        (self.layers[l].len.iter().map(|&x| x as usize).max().unwrap_or(0), self.layers[l].cap)
    }

    /// Nodes present on layers ≥ 1 (bounds the greedy descent's distance count).
    #[cfg(test)]
    pub fn upper_layer_nodes(&self) -> usize {
        self.layers[1..].iter().map(|l| l.len.len()).sum()
    }

    /// Nodes reachable from the entry point on layer 0 (BFS).
    #[cfg(test)]
    pub fn reachable_on_layer0(&self) -> usize {
        let n = self.layers[0].slot.len();
        let entry = self.entry.expect("graph is empty").0;
        let (mut seen, mut queue) = (vec![false; n], vec![entry]);
        seen[entry as usize] = true;
        while let Some(v) = queue.pop() {
            for &u in self.layers[0].neighbours(v) {
                if !std::mem::replace(&mut seen[u as usize], true) {
                    queue.push(u);
                }
            }
        }
        seen.iter().filter(|&&s| s).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk, topk_among};
    use crate::ivf::holdout;
    use crate::kernels::l2sq_neon;

    #[test]
    fn ef_at_least_n_equals_brute_force() {
        let base = synthetic(400, 16, 3);
        for m in [4, 8] {
            let g = Hnsw::build(&base, m, 64, 11, l2sq_neon);
            for qs in 0..5 {
                let q = synthetic(1, 16, 100 + qs).data;
                for k in [1, 10, 400] {
                    let (got, st) = g.search(&base, &q, k, 400);
                    assert_eq!(got, topk(&base, &q, k), "M={m} k={k}");
                    // Layer 0 computes each node's distance once (visited marks); each greedy step on an upper
                    // layer computes ≤ M + 1, and a greedy walk never revisits its current node.
                    let bound = 400 + g.upper_layer_nodes() * (m + 1);
                    assert!(st.dists <= bound, "M={m}: {} distances > {bound}", st.dists);
                }
            }
        }
    }

    #[test]
    fn inserts_after_build_and_tombstones_match_brute_force_over_the_live_set() {
        // "Build" on rows 0..n0, insert the rest later (in reverse, as a stream), tombstone every 5th id. n0 = 200, or
        // V-19's holdout: the 2 smallest of 10 clusters arrive only as inserts, into regions with no nodes.
        let raw = synthetic(400, 16, 3);
        let held = holdout(&raw, 10, 2, 23, l2sq_neon);
        for (base, n0) in [(&raw, 200), (&held.0, held.1)] {
            assert!(0 < n0 && n0 < 400, "n0={n0}");
            let mut g = Hnsw::new(400, 8, 11, l2sq_neon);
            for v in (0..n0 as u32).chain((n0 as u32..400).rev()) {
                g.insert(base, v, 64);
            }
            let alive = |id: u32| !id.is_multiple_of(5);
            let live: Vec<u32> = (0..400).filter(|&i| alive(i)).collect();
            assert_eq!(g.reachable_on_layer0(), 400, "n0={n0}");
            for qs in 0..5 {
                let q = synthetic(1, 16, 100 + qs).data;
                for k in [1, 10, 320] {
                    assert_eq!(g.search_with(base, &q, k, 400, alive).0, topk_among(base, &live, &q, k), "n0={n0} k={k}");
                }
            }
        }
    }

    #[test]
    fn a_distance_budget_cuts_within_one_expansion_and_a_larger_one_changes_nothing() {
        // The cut search follows the uncut one until the budget check, so D + 1 is a no-op (D = uncut distances).
        let base = synthetic(2000, 16, 3);
        let g = Hnsw::build(&base, 8, 64, 11, l2sq_neon);
        for qs in 0..5 {
            let q = synthetic(1, 16, 100 + qs).data;
            let (ids, st) = g.search(&base, &q, 10, 200);
            let (same, s2) = g.search_rows(&base, &q, l2sq_neon, 10, 200, st.dists + 1, |_| true);
            assert_eq!((same, s2.hops, s2.dists), (ids, st.hops, st.dists));
            let half = st.dists / 2;
            let cut = g.search_rows(&base, &q, l2sq_neon, 10, 200, half, |_| true).1;
            assert!(half <= cut.dists && cut.dists < half + 2 * 8, "budget {half}: {} distances", cut.dists);
        }
    }

    #[test]
    fn degrees_are_capped_and_layer0_is_connected() {
        let base = synthetic(2000, 8, 7);
        for m in [4, 16] {
            let g = Hnsw::build(&base, m, 100, 5, l2sq_neon);
            for l in 0..g.layer_count() {
                let (deg, cap) = g.max_degree(l);
                assert!(deg <= cap && cap == if l == 0 { 2 * m } else { m }, "M={m} layer {l}: {deg} > {cap}");
            }
            assert_eq!(g.reachable_on_layer0(), 2000, "M={m}: layer 0 must be connected from the entry point");
        }
    }

    #[test]
    fn prefetch_changes_neither_results_nor_work() {
        // A prefetching clone, searched in turn on one thread's visited marks, must match ids, hops and distances.
        // n = 3000 has upper layers (greedy steps); d = 100 gives rows that are not 128-byte aligned.
        let base = synthetic(3000, 100, 4);
        let g = Hnsw::build(&base, 8, 64, 9, l2sq_neon);
        let mut p = g.clone();
        p.prefetch = true;
        for qs in 0..10 {
            let q = synthetic(1, 100, 300 + qs).data;
            for (k, ef) in [(1, 10), (10, 40), (100, 200)] {
                let ((ids, st), (pids, pst)) = (g.search(&base, &q, k, ef), p.search(&base, &q, k, ef));
                assert_eq!((pids, pst.hops, pst.dists), (ids, st.hops, st.dists), "k={k} ef={ef}");
            }
        }
    }
}
