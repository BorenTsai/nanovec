//! V-23: one index per partition (an HNSW or a flat block) vs one global index searched with a filter, over 16 equal
//! categories and Zipf tenants (src/NOTES.md, "Partitioned indexes"). Usage: partitioned sift <n> <nq> [categories|tenants]
use nanovec::bench::{doubling, end, once, query_index, run_config, run_config_approx, start, time_inserts, Rung};
use nanovec::data::{sample_ids, topk_among, Vecs};
use nanovec::exec::vectorized;
use nanovec::exec::volcano::{push_topk, Cand};
use nanovec::filter::{hnsw_in, scan_selvec, ts_column, GRAPH_ROW};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::Kernel;
use std::collections::{BTreeMap, BinaryHeap};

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

/// A query mix: query i searches the `k` partitions from `first[i]` (mod P), whose rows are `sel[&first[i]]`.
struct Mix {
    tag: String,
    k: usize,
    first: Vec<usize>,
    sel: BTreeMap<usize, Vec<u32>>,
}

impl Mix {
    fn new(tag: String, s: &Scheme, k: usize, first: Vec<usize>) -> Mix {
        let mut sel = BTreeMap::new();
        for &f in &first {
            sel.entry(f).or_insert_with(|| s.rows(f, k));
        }
        Mix { tag, k, first, sel }
    }

    /// Ids of query i's partitions, ascending.
    fn rows(&self, i: usize) -> &[u32] {
        &self.sel[&self.first[i]]
    }

    /// Distinct rows one pass over the queries reads (512 B each at d = 128): whether a pass can stay in cache.
    fn distinct_rows(&self) -> usize {
        let mut all: Vec<u32> = self.sel.values().flatten().copied().collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    }
}

/// Categories: query i spans k = 1, 2, 4, … P partitions from (i·k) mod P: consecutive queries take disjoint windows,
/// covering the base every P/k queries (V-20's rule). Tenants: one per query per size decade, then all P.
fn mixes(name: &str, s: &Scheme, nq: usize) -> Vec<Mix> {
    let (p, sizes) = (s.parts.len(), s.sizes());
    if name == "categories" {
        let first = |k: usize| -> Vec<usize> { (0..nq).map(|i| (i * k) % p).collect() };
        return doubling(1, p).map(|k| Mix::new(format!("{name}-{k}of{p}"), s, k, first(k))).collect();
    }
    // A decade (of ≥ K rows) needs ≥ 2 tenants, or every query re-reads one tenant's rows. Seeded order, cycled.
    let largest = sizes.iter().copied().max().unwrap();
    let mut out: Vec<Mix> = std::iter::successors(Some(K), |&lo| Some(10 * lo))
        .take_while(|&lo| lo <= largest)
        .map(|lo| (lo, (0..p).filter(|&t| (lo..10 * lo).contains(&sizes[t])).collect::<Vec<usize>>()))
        .filter(|(_, class)| class.len() > 1)
        .map(|(lo, class)| {
            let order = sample_ids(class.len(), class.len(), 23);
            let first = (0..nq).map(|i| class[order[i % class.len()]]).collect();
            Mix::new(format!("{name}-{lo}to{}rows", 10 * lo - 1), s, 1, first)
        })
        .collect();
    out.push(Mix::new(format!("{name}-all{p}"), s, p, vec![0; nq]));
    out
}

/// The global design: V-09's HNSW and V-07's IVF-Flat (V-21's builds) over all rows, and the base's identity id map.
struct Global {
    hnsw: Hnsw,
    ivf: Ivf,
    identity: Vec<u32>,
}

/// One query's untimed run: ids, graph distances, rows scored, and whether it gave up at the cap.
type Run = (Vec<u32>, usize, usize, bool);

/// Every strategy's sweep for one mix. A sweep stops at recall 0.99, at half its queries giving up, or at V-21's
/// dominance limit: min(n, 8m) streamed-row equivalents, a graph distance counting GRAPH_ROW (src/NOTES.md).
fn sweep(r: &Rung, global: &Global, s: &Scheme, x: &Mix) {
    let (n, nq, kernel, nlist) = (r.base.n(), r.queries.n(), r.kernel, global.ivf.centroids.n());
    let at = |q: &[f32]| query_index(&r.queries, q);
    let m = (0..nq).map(|i| x.rows(i).len()).sum::<usize>() as f64 / nq as f64;
    let tag = format!(
        "filter={} selectivity={:.6} matches={m:.1} partitions_per_query={} distinct_rows_per_pass={}",
        x.tag, m / n as f64, x.k, x.distinct_rows()
    );
    let (cap, limit) = (n / GRAPH_ROW, (n as f64).min(GRAPH_ROW as f64 * m));
    let keep = |i: usize| move |id: u32| s.keep(x.first[i], x.k, id);
    // Untimed first: every id must be in the query's partitions; per-query work and give-ups go in the label.
    let cell = |label: String, untimed: &dyn Fn(&[f32]) -> Run, search: &dyn Fn(&[f32]) -> Vec<u32>| {
        let (mut dists, mut rows, mut gave_up) = (0, 0, 0);
        for i in 0..nq {
            let (ids, d, f, gave) = untimed(r.queries.row(i));
            assert!(ids.iter().all(|&id| keep(i)(id)), "{tag} {label}: an id is outside the filter");
            (dists, rows, gave_up) = (dists + d, rows + f, gave_up + gave as usize);
        }
        let (d, f, g) = (dists as f64 / nq as f64, rows as f64 / nq as f64, gave_up as f64 / nq as f64);
        let label = format!(
            "{tag} strategy={label} touched_per_query={:.1} attempts_per_query=1.000 gave_up_per_query={g:.3} \
             graph_dists_per_query={d:.1} rows_per_query={f:.1}",
            d + f
        );
        run_config_approx(&label, r, K, d + f, search) >= 0.99 || g >= 0.5 || GRAPH_ROW as f64 * d + f >= limit
    };

    let pre = |q: &[f32]| scan_selvec(&r.base, &global.identity, x.rows(at(q)), q, kernel, K);
    cell("global-pre layout=scattered".into(), &|q| (pre(q), 0, x.rows(at(q)).len(), false), &pre);
    for ef in doubling(10, n) {
        let search = |q: &[f32]| hnsw_in(&global.hnsw, &r.base, q, kernel, K, ef, cap, keep(at(q)));
        let untimed = |q: &[f32]| {
            let (ids, d) = search(q);
            (ids, d, 0, d >= cap)
        };
        if cell(format!("global-in index=hnsw ef={ef}"), &untimed, &|q| search(q).0) {
            break;
        }
    }
    for p in doubling(1, nlist) {
        let search = |q: &[f32]| global.ivf.search_with(q, kernel, K, p, keep(at(q)));
        let untimed = |q: &[f32]| (search(q), 0, global.ivf.scanned(q, kernel, p) + nlist, false);
        if cell(format!("global-in index=ivf nprobe={p}"), &untimed, &search) {
            break;
        }
    }

    let part = |q: &[f32], ef: usize, graph_min: usize| {
        let (ids, d, f) = s.search(q, kernel, x.first[at(q)], x.k, ef, graph_min);
        (ids, d, f, false)
    };
    cell("part index=flat".into(), &|q| part(q, 0, usize::MAX), &|q| part(q, 0, usize::MAX).0);
    // Partitions under graph_min rows are scanned. ef + 1 scans those a beam of ef holds whole; multi-partition mixes
    // also sweep fixed switches, where some partition is smaller than the switch.
    let sizes = s.sizes();
    let (smallest, largest) = (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap());
    let fixed = [100, 1000].into_iter().filter(|&gm| x.k > 1 && gm > smallest);
    for gm in std::iter::once(None).chain(fixed.map(Some)) {
        let name = gm.map_or_else(|| "ef+1".to_string(), |gm| gm.to_string());
        for ef in doubling(10, largest) {
            let run = |q: &[f32]| part(q, ef, gm.unwrap_or(ef + 1));
            if cell(format!("part index=hnsw graph_min={name} ef={ef}"), &run, &|q| run(q).0) {
                break;
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let only = args.get(3).map(String::as_str);
    assert!(only.is_none_or(|o| o == "categories" || o == "tenants"), "the 4th argument is categories or tenants");
    let mut r = start(&args, K)?;
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    run_config("control vectorized neon batch=1024", &r, K, |q| vectorized::search(&r.base, q, kernel, K, BATCH));
    let (ts, identity) = (ts_column(n, 31), (0..n as u32).collect::<Vec<u32>>());
    // Both designs build their graphs on the rows with id < cut, then insert the last 1% of ids, timed.
    let cut = (n - n / 100) as u32;
    let tail: Vec<u32> = (cut..n as u32).collect();
    let (mut hnsw, build_s, c) = once(|| graph_upto(&r.base, &identity, cut, 7, kernel));
    time_inserts("design=global index=hnsw", &tail, |id| hnsw.insert(&r.base, id, EFC));
    println!(
        "build design=global index=hnsw rows_built={cut} build_s={build_s:.2} build_cycles={} p_share={:.3} \
         adjacency_bytes={} row_bytes={}",
        c.cycles, c.p_share(), hnsw.bytes(), 4 * r.base.data.len()
    );
    let nlist = (4.0 * (n as f64).sqrt()).round() as usize;
    let (ivf, build_s, c) = once(|| Ivf::build(&r.base, nlist, (64 * nlist).min(n), 10, 7, kernel));
    println!(
        "build design=global index=ivf nlist={nlist} build_s={build_s:.2} build_cycles={} p_share={:.3} bytes={}",
        c.cycles, c.p_share(), ivf.bytes()
    );
    let global = Global { hnsw, ivf, identity };
    let schemes = [("categories", equal_bounds(n, CATEGORIES)), ("tenants", zipf_bounds(n, TENANTS))];
    for (name, bounds) in schemes.into_iter().filter(|(name, _)| only.is_none_or(|o| o == *name)) {
        let (mut s, build_s, c) = once(|| Scheme::build(&r.base, &ts, &bounds, cut, kernel));
        time_inserts(&format!("design=partitioned scheme={name}"), &tail, |id| s.insert(id));
        let mut sizes = s.sizes();
        sizes.sort_unstable();
        let p = sizes.len();
        println!(
            "build design=partitioned scheme={name} partitions={p} rows_min_median_max={}/{}/{} rows_built={cut} \
             build_s={build_s:.2} build_cycles={} p_share={:.3} adjacency_bytes={} row_bytes={}",
            sizes[0], sizes[p / 2], sizes[p - 1], c.cycles, c.p_share(),
            s.parts.iter().map(|x| x.graph.bytes()).sum::<usize>(),
            s.parts.iter().map(|x| 4 * x.rows.data.len()).sum::<usize>()
        );
        for x in mixes(name, &s, nq) {
            let gt = (0..nq).flat_map(|i| topk_among(&r.base, x.rows(i), r.queries.row(i), K));
            r.gt = Vecs { dim: K, data: gt.collect() };
            sweep(&r, &global, &s, &x);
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
        let ivf = Ivf::build(&base, 20, n, 5, 7, kern);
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
                        assert_eq!(ivf.search_with(&q, kern, K, 20, keep), want, "global ivf {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn zipf_sizes_follow_one_over_rank_and_mixes_cover_their_partitions() {
        let (n, p) = (100_000, TENANTS);
        let b = zipf_bounds(n, p);
        let h: f64 = (1..=p).map(|r| 1.0 / r as f64).sum();
        assert_eq!((b.len(), b[0], b[p]), (p + 1, 0, n), "no empty tenant at 100K");
        assert!((0..p).all(|r| ((b[r + 1] - b[r]) as f64 - n as f64 / (h * (r + 1) as f64)).abs() <= 1.0));
        assert_eq!(equal_bounds(n, 16).windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>(), vec![n / 16; 16]);
        let (base, ts) = (synthetic(3000, 4, 3), ts_column(3000, 31));
        // Categories: query i + 1 takes the k partitions after query i's, so P/k queries cover the base.
        let cats = Scheme::build(&base, &ts, &equal_bounds(3000, 16), 0, l2sq_neon);
        for x in mixes("categories", &cats, 50) {
            assert!((1..50).all(|i| x.first[i] == (x.first[i - 1] + x.k) % 16), "{}", x.tag);
            assert_eq!((x.sel.len(), x.distinct_rows()), (16 / x.k, 3000), "{}", x.tag);
        }
        // Tenants: one mix per size decade from K rows that holds ≥ 2 tenants, then all. Zipf over 3 tenants (1,636,
        // 819 and 545 rows) leaves its largest alone in its decade, so that decade is dropped.
        for (tenants, dropped) in [(300, 0), (3, 1)] {
            let s = Scheme::build(&base, &ts, &zipf_bounds(3000, tenants), 0, l2sq_neon);
            let sizes = s.sizes();
            let mut per = [0; 8];
            sizes.iter().filter(|&&z| z >= K).for_each(|&z| per[z.ilog10() as usize] += 1);
            assert_eq!(per.iter().filter(|&&c| c == 1).count(), dropped);
            let xs = mixes("tenants", &s, 50);
            let decades = per.iter().filter(|&&c| c > 1).count();
            assert_eq!(xs.len(), decades + 1, "one mix per decade of ≥ 2 tenants, then all");
            for x in &xs[..decades] {
                let d = sizes[x.first[0]].ilog10();
                assert!(x.k == 1 && x.first.iter().all(|&t| sizes[t] >= K && sizes[t].ilog10() == d), "{}", x.tag);
                assert_eq!(x.sel.len(), per[d as usize].min(50), "{}: tenants cycled in a seeded order", x.tag);
            }
            let all = &xs[decades];
            assert_eq!((all.k, &all.first, all.distinct_rows()), (s.parts.len(), &vec![0; 50], 3000));
            for x in &xs {
                assert!((0..50).all(|i| x.rows(i) == s.rows(x.first[i], x.k)), "{}", x.tag);
                let mut all: Vec<u32> = x.sel.values().flatten().copied().collect();
                all.sort_unstable();
                assert_eq!(x.distinct_rows(), all.len(), "{}: disjoint partitions", x.tag);
            }
        }
    }
}
