//! V-23: one index per partition (an HNSW or a flat block) vs one global HNSW searched with a filter, over 16 equal
//! categories and Zipf-sized tenants (src/NOTES.md, "Partitioned indexes"). Usage: partitioned sift <n_base> <n_queries>
use nanovec::bench::{doubling, end, once, query_index, run_config, run_config_approx, start, time_inserts, Rung};
use nanovec::data::{topk_among, Vecs};
use nanovec::exec::vectorized;
use nanovec::exec::volcano::{push_topk, Cand};
use nanovec::filter::{hnsw_in, scan_selvec, ts_column, GRAPH_ROW};
use nanovec::hnsw::Hnsw;
use nanovec::kernels::Kernel;
use std::collections::BinaryHeap;

const K: usize = 10;
const BATCH: usize = 1024;
const M: usize = 32;
const EFC: usize = 200;
const CATEGORIES: usize = 16;
/// V-20's tenant count; with Zipf sizes the smallest tenant has ~n / 98,000 rows.
const TENANTS: usize = 10_000;

/// Partition j holds the rows with bounds[j] ≤ ts < bounds[j + 1]; ts is a seeded permutation, so partitions are
/// uncorrelated with the vectors. Equal: `p` ranges of n / p rows (V-20's `window`).
fn equal_bounds(n: usize, p: usize) -> Vec<usize> {
    (0..=p).map(|j| (j * n).div_ceil(p)).collect()
}

/// Zipf (exponent 1): partition r holds ~n / ((r + 1) · H_p) rows, by rounding cumulative sums; empty ones are dropped.
fn zipf_bounds(n: usize, p: usize) -> Vec<usize> {
    let harmonic = (1..=p).scan(0.0, |h, r| {
        *h += 1.0 / r as f64;
        Some(*h)
    });
    let h: Vec<f64> = std::iter::once(0.0).chain(harmonic).collect();
    let mut b: Vec<usize> = h.iter().map(|x| (n as f64 * x / h[p]).round() as usize).collect();
    b.dedup();
    b
}

/// HNSW over `rows` as V-09 builds it (positions in order, M 32, efC 200), stopped before the first position whose id
/// is ≥ `cut`; the rest are inserted later, timed, in the same order (so the final graph is `Hnsw::build`'s).
fn graph_upto(rows: &Vecs<f32>, ids: &[u32], cut: u32, seed: u64, kernel: Kernel) -> Hnsw {
    let mut g = Hnsw::new(rows.n(), M, seed, kernel);
    for pos in 0..ids.partition_point(|&id| id < cut) {
        g.insert(rows, pos as u32, EFC);
    }
    g
}

/// One partition: its rows in ascending id order, copied into one block; their ids; an HNSW over the block.
struct Part {
    rows: Vecs<f32>,
    ids: Vec<u32>,
    graph: Hnsw,
}

/// A partitioning of the rows: row i is in partition `of[i]`.
struct Scheme {
    of: Vec<u32>,
    parts: Vec<Part>,
}

impl Scheme {
    /// Copies every partition's rows and builds its graph up to `cut` (seed 7 + partition).
    fn build(base: &Vecs<f32>, ts: &[u32], bounds: &[usize], cut: u32, kernel: Kernel) -> Scheme {
        let of: Vec<u32> = ts.iter().map(|&t| (bounds.partition_point(|&b| b <= t as usize) - 1) as u32).collect();
        let mut lists = vec![Vec::new(); bounds.len() - 1];
        for (i, &p) in of.iter().enumerate() {
            lists[p as usize].push(i as u32);
        }
        let parts = lists
            .into_iter()
            .enumerate()
            .map(|(p, ids)| {
                let rows = Vecs { dim: base.dim, data: ids.iter().flat_map(|&i| base.row(i as usize)).copied().collect() };
                let graph = graph_upto(&rows, &ids, cut, 7 + p as u64, kernel);
                Part { rows, ids, graph }
            })
            .collect();
        Scheme { of, parts }
    }

    /// Inserts row `id` (one of the last, ≥ cut) into its partition's graph.
    fn insert(&mut self, id: u32) {
        let part = &mut self.parts[self.of[id as usize] as usize];
        let pos = part.ids.binary_search(&id).expect("row not in its partition") as u32;
        part.graph.insert(&part.rows, pos, EFC);
    }

    /// Whether row `id` is in the `k` partitions from `first` (mod P): the global index's filter.
    fn keep(&self, first: usize, k: usize, id: u32) -> bool {
        (self.of[id as usize] as usize + self.parts.len() - first) % self.parts.len() < k
    }

    /// The ids in those partitions, ascending: global pre-filter's selection vector and the ground truth's rows.
    fn rows(&self, first: usize, k: usize) -> Vec<u32> {
        let p = self.parts.len();
        let mut sel: Vec<u32> = (0..k).flat_map(|j| self.parts[(first + j) % p].ids.iter().copied()).collect();
        sel.sort_unstable();
        sel
    }

    /// Top-K over those partitions: a flat scan of each one with fewer than `graph_min` rows, else its graph at `ef`; one
    /// heap by (distance, id) merges them. Returns ids, graph distances, and rows scored (flat rows + merged results).
    fn search(&self, q: &[f32], kernel: Kernel, first: usize, k: usize, ef: usize, graph_min: usize) -> (Vec<u32>, usize, usize) {
        let (mut heap, mut dists, mut rows) = (BinaryHeap::with_capacity(K + 1), 0, 0);
        for j in 0..k {
            let part = &self.parts[(first + j) % self.parts.len()];
            let mut push = |pos: usize| push_topk(&mut heap, K, Cand(kernel(q, part.rows.row(pos)), part.ids[pos], ()));
            if part.ids.len() < graph_min {
                (0..part.ids.len()).for_each(&mut push);
                rows += part.ids.len();
            } else {
                let (local, st) = part.graph.search(&part.rows, q, K, ef);
                local.iter().for_each(|&pos| push(pos as usize));
                (dists, rows) = (dists + st.dists, rows + local.len());
            }
        }
        (heap.into_sorted_vec().into_iter().map(|c| c.1).collect(), dists, rows)
    }

    fn sizes(&self) -> Vec<usize> {
        self.parts.iter().map(|p| p.ids.len()).collect()
    }
}

/// A query mix: query i searches the `k` partitions from `first[i]` (mod P); its rows are `sel[slot[i]]`.
struct Mix {
    tag: String,
    k: usize,
    first: Vec<usize>,
    slot: Vec<usize>,
    sel: Vec<Vec<u32>>,
}

impl Mix {
    fn new(tag: String, s: &Scheme, k: usize, first: Vec<usize>) -> Mix {
        let mut distinct = first.clone();
        distinct.sort_unstable();
        distinct.dedup();
        let slot = first.iter().map(|f| distinct.binary_search(f).unwrap()).collect();
        let sel = distinct.iter().map(|&f| s.rows(f, k)).collect();
        Mix { tag, k, first, slot, sel }
    }
}

/// Categories: query i spans k = 1, 2, 4, … P partitions from its own (i mod P). Tenants: one tenant per query from each
/// size decade of at least K rows (i-th of the decade, cyclically), then all P.
fn mixes(name: &str, s: &Scheme, nq: usize) -> Vec<Mix> {
    let (p, sizes) = (s.parts.len(), s.sizes());
    if name == "categories" {
        let first = |k: usize| -> Vec<usize> { (0..nq).map(|i| if k == p { 0 } else { i % p }).collect() };
        return doubling(1, p).map(|k| Mix::new(format!("{name}-{k}of{p}"), s, k, first(k))).collect();
    }
    let largest = sizes.iter().copied().max().unwrap();
    let mut out: Vec<Mix> = std::iter::successors(Some(K), |&lo| Some(10 * lo))
        .take_while(|&lo| lo <= largest)
        .filter_map(|lo| {
            let class: Vec<usize> = (0..p).filter(|&t| (lo..10 * lo).contains(&sizes[t])).collect();
            let first = (0..nq).map(|i| class[i % class.len()]).collect();
            (!class.is_empty()).then(|| Mix::new(format!("{name}-{lo}to{}rows", 10 * lo - 1), s, 1, first))
        })
        .collect();
    out.push(Mix::new(format!("{name}-all{p}"), s, p, vec![0; nq]));
    out
}

/// One query's untimed run: ids, graph distances, rows scored, and whether it gave up at the cap.
type Run = (Vec<u32>, usize, usize, bool);

/// Every strategy's sweep for one mix. A sweep stops at recall 0.99 or at V-21's dominance limit: min(n, 8m) in
/// streamed-row equivalents (a graph distance counts GRAPH_ROW), i.e. exact pre-filter over scattered rows or flat.
fn sweep(r: &Rung, global: &Hnsw, identity: &[u32], s: &Scheme, x: &Mix) {
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    let at = |q: &[f32]| query_index(&r.queries, q);
    let m = x.slot.iter().map(|&j| x.sel[j].len()).sum::<usize>() as f64 / nq as f64;
    let tag = format!("filter={} selectivity={:.6} matches={m:.1} partitions_per_query={}", x.tag, m / n as f64, x.k);
    let (cap, limit) = (n / GRAPH_ROW, (n as f64).min(GRAPH_ROW as f64 * m));
    // Untimed first: every id must be in the query's partitions; per-query work and give-ups go in the label.
    let cell = |label: String, untimed: &dyn Fn(&[f32]) -> Run, search: &dyn Fn(&[f32]) -> Vec<u32>| {
        let (mut dists, mut rows, mut gave_up) = (0, 0, 0);
        for i in 0..nq {
            let (ids, d, f, g) = untimed(r.queries.row(i));
            assert!(ids.iter().all(|&id| s.keep(x.first[i], x.k, id)), "{tag} {label}: an id is outside the filter");
            (dists, rows, gave_up) = (dists + d, rows + f, gave_up + g as usize);
        }
        let (d, f, g) = (dists as f64 / nq as f64, rows as f64 / nq as f64, gave_up as f64 / nq as f64);
        let label = format!(
            "{tag} strategy={label} touched_per_query={:.1} attempts_per_query=1.000 gave_up_per_query={g:.3} \
             graph_dists_per_query={d:.1} rows_per_query={f:.1}",
            d + f
        );
        run_config_approx(&label, r, K, d + f, search) >= 0.99 || GRAPH_ROW as f64 * d + f >= limit
    };

    let pre = |q: &[f32]| scan_selvec(&r.base, identity, &x.sel[x.slot[at(q)]], q, kernel, K);
    cell("global-pre layout=scattered".into(), &|q| (pre(q), 0, x.sel[x.slot[at(q)]].len(), false), &pre);
    for ef in doubling(10, n) {
        let search = |q: &[f32]| {
            let i = at(q);
            hnsw_in(global, &r.base, q, kernel, K, ef, cap, |id| s.keep(x.first[i], x.k, id))
        };
        let untimed = |q: &[f32]| {
            let (ids, d) = search(q);
            (ids, d, 0, d >= cap)
        };
        if cell(format!("global-in index=hnsw ef={ef}"), &untimed, &|q| search(q).0) {
            break;
        }
    }

    let part = |q: &[f32], ef: usize, graph_min: usize| s.search(q, kernel, x.first[at(q)], x.k, ef, graph_min);
    let flat = |q: &[f32]| part(q, 0, usize::MAX);
    cell("part index=flat".into(), &|q| { let (ids, d, f) = flat(q); (ids, d, f, false) }, &|q| flat(q).0);
    // A partition of ≤ ef rows is scanned: its graph's beam would hold all of it, so the graph does flat's work and more.
    for ef in doubling(10, s.sizes().into_iter().max().unwrap()) {
        let graph = |q: &[f32]| part(q, ef, ef + 1);
        if cell(format!("part index=hnsw ef={ef}"), &|q| { let (ids, d, f) = graph(q); (ids, d, f, false) }, &|q| graph(q).0) {
            break;
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut r = start(&args, K)?;
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    run_config("control vectorized neon batch=1024", &r, K, |q| vectorized::search(&r.base, q, kernel, K, BATCH));
    let (ts, identity) = (ts_column(n, 31), (0..n as u32).collect::<Vec<u32>>());
    // Both designs build on the rows with id < cut, then insert the last 1% of ids, timed (insert cost per row).
    let cut = (n - n / 100) as u32;
    let tail: Vec<u32> = (cut..n as u32).collect();
    let (mut global, build_s, c) = once(|| graph_upto(&r.base, &identity, cut, 7, kernel));
    time_inserts("design=global", &tail, |id| global.insert(&r.base, id, EFC));
    println!(
        "build design=global partitions=1 rows_built={cut} build_s={build_s:.2} build_cycles={} adjacency_bytes={} row_bytes={}",
        c.cycles, global.bytes(), 4 * r.base.data.len()
    );
    for (name, bounds) in [("categories", equal_bounds(n, CATEGORIES)), ("tenants", zipf_bounds(n, TENANTS))] {
        let (mut s, build_s, c) = once(|| Scheme::build(&r.base, &ts, &bounds, cut, kernel));
        time_inserts(&format!("design=partitioned scheme={name}"), &tail, |id| s.insert(id));
        let mut sizes = s.sizes();
        sizes.sort_unstable();
        let p = sizes.len();
        println!(
            "build design=partitioned scheme={name} partitions={p} rows_min_median_max={}/{}/{} rows_built={cut} \
             build_s={build_s:.2} build_cycles={} adjacency_bytes={} row_bytes={}",
            sizes[0], sizes[p / 2], sizes[p - 1], c.cycles,
            s.parts.iter().map(|x| x.graph.bytes()).sum::<usize>(),
            s.parts.iter().map(|x| 4 * x.rows.data.len()).sum::<usize>()
        );
        for x in mixes(name, &s, nq) {
            let gt = (0..nq).flat_map(|i| topk_among(&r.base, &x.sel[x.slot[i]], r.queries.row(i), K));
            r.gt = Vecs { dim: K, data: gt.collect() };
            sweep(&r, &global, &identity, &s, &x);
        }
    }
    end(&r);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nanovec::data::synthetic;
    use nanovec::kernels::l2sq_neon;

    /// (ids, hops, distances) of one search, to compare two graphs.
    fn probe(g: &Hnsw, rows: &Vecs<f32>, q: &[f32]) -> (Vec<u32>, usize, usize) {
        let (ids, st) = g.search(rows, q, K, 40);
        (ids, st.hops, st.dists)
    }

    #[test]
    fn partitioned_search_at_exhaustive_settings_equals_brute_force_over_the_partitions_rows() {
        // Integer rows (exact ties); equal and Zipf partitions of n = 2000 (TENANTS leaves many 1-row tenants).
        let (n, kern) = (2000, l2sq_neon as Kernel);
        let base = synthetic(n, 16, 3);
        let (ts, identity, cut) = (ts_column(n, 31), (0..n as u32).collect::<Vec<u32>>(), 1980);
        let mut global = graph_upto(&base, &identity, cut, 7, kern);
        (cut..n as u32).for_each(|id| global.insert(&base, id, EFC));
        let q = synthetic(1, 16, 50).data;
        assert_eq!(probe(&global, &base, &q), probe(&Hnsw::build(&base, M, EFC, 7, kern), &base, &q));
        for bounds in [equal_bounds(n, CATEGORIES), zipf_bounds(n, 100), zipf_bounds(n, TENANTS)] {
            let mut s = Scheme::build(&base, &ts, &bounds, cut, kern);
            (cut..n as u32).for_each(|id| s.insert(id));
            let p = s.parts.len();
            assert_eq!((p, bounds[0], bounds[p]), (bounds.len() - 1, 0, n));
            let mut all: Vec<u32> = s.parts.iter().flat_map(|x| x.ids.clone()).collect();
            all.sort_unstable();
            assert_eq!(all, identity, "every row in exactly one partition");
            for (j, part) in s.parts.iter().enumerate() {
                assert!(!part.ids.is_empty() && part.ids.windows(2).all(|w| w[0] < w[1]), "p={p} part {j}");
                assert!(part.ids.iter().enumerate().all(|(pos, &id)| part.rows.row(pos) == base.row(id as usize)));
                assert!(part.ids.iter().all(|&id| s.of[id as usize] == j as u32));
                let built = Hnsw::build(&part.rows, M, EFC, 7 + j as u64, kern);
                assert_eq!(probe(&part.graph, &part.rows, &q), probe(&built, &part.rows, &q), "p={p} part {j}");
            }
            for k in [1, 2, 5, p] {
                for first in [0, p / 2, p - 1] {
                    let sel = s.rows(first, k);
                    assert_eq!(sel, identity.iter().copied().filter(|&id| s.keep(first, k, id)).collect::<Vec<_>>());
                    for t in 0..3 {
                        let q = synthetic(1, 16, 100 + t).data;
                        let want = topk_among(&base, &sel, &q, K);
                        let at = format!("p={p} k={k} first={first} t={t}");
                        for graph_min in [0, 50, usize::MAX] {
                            assert_eq!(s.search(&q, kern, first, k, n, graph_min).0, want, "part {at} graph_min={graph_min}");
                        }
                        assert_eq!(scan_selvec(&base, &identity, &sel, &q, kern, K), want, "global pre {at}");
                        let keep = |id: u32| s.keep(first, k, id);
                        assert_eq!(hnsw_in(&global, &base, &q, kern, K, n, usize::MAX, keep).0, want, "global in {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn zipf_sizes_follow_one_over_rank_and_mixes_cover_their_decades() {
        let (n, p) = (100_000, TENANTS);
        let b = zipf_bounds(n, p);
        let h: f64 = (1..=p).map(|r| 1.0 / r as f64).sum();
        assert_eq!((b.len(), b[0], b[p]), (p + 1, 0, n), "no empty tenant at 100K");
        assert!((0..p).all(|r| ((b[r + 1] - b[r]) as f64 - n as f64 / (h * (r + 1) as f64)).abs() <= 1.0));
        assert_eq!(equal_bounds(n, 16).windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>(), vec![n / 16; 16]);
        // Mixes on a small Zipf scheme: each tenant decade's queries target only tenants of that size.
        let base = synthetic(3000, 4, 3);
        let s = Scheme::build(&base, &ts_column(3000, 31), &zipf_bounds(3000, 300), 0, l2sq_neon);
        let sizes = s.sizes();
        let decade = |t: usize| sizes[t].ilog10();
        let xs = mixes("tenants", &s, 50);
        let want = (K.ilog10()..=sizes[0].ilog10()).count() + 1;
        assert_eq!(xs.len(), want, "one mix per decade from K rows to the largest tenant, then all");
        for x in &xs[..want - 1] {
            assert!(x.k == 1 && x.first.iter().all(|&t| sizes[t] >= K && decade(t) == decade(x.first[0])), "{}", x.tag);
        }
        assert_eq!((xs[want - 1].k, &xs[want - 1].first), (s.parts.len(), &vec![0; 50]));
        assert!(xs.iter().all(|x| x.slot.iter().zip(&x.first).all(|(&j, &f)| x.sel[j] == s.rows(f, x.k))));
    }
}
