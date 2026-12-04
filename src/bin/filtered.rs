//! V-21: filtered top-k by pre-, in- and post-filter over IVF-Flat and HNSW, for uncorrelated and correlated filters
//! at five selectivities (src/NOTES.md, "Filtered search"). Usage: filtered sift <n_base> <n_queries>
use nanovec::bench::{end, run_config, run_config_approx, start, Rung};
use nanovec::data::{sample_ids, topk_among, Vecs};
use nanovec::exec::vectorized;
use nanovec::exec::volcano::{push_topk, Cand};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::Kernel;
use std::collections::BinaryHeap;
use std::time::Instant;

const K: usize = 10;
const BATCH: usize = 1024;
/// Categories are coarse k-means clusters (V-20's random `category` also has 16 values).
const CATS: usize = 16;
const M: usize = 32;
const EFC: usize = 200;
/// A graph distance costs ~8 streamed rows (V-09 ~300 cycles, V-14 36), so n/8 HNSW distances ≈ one flat scan.
const GRAPH_ROW: usize = 8;
const KINDS: [&str; 3] = ["uncorrelated", "near", "far"];
const SELECTIVITIES: [f64; 5] = [0.5, 0.1, 0.01, 0.001, 0.0001];

/// Synthetic attributes: `ts`, a seeded permutation of 0..n (uncorrelated with the vectors), and the category, the
/// row's coarse k-means cluster (correlated). `coarse` keeps centroids and lists; its row copy is dropped.
struct Attrs {
    ts: Vec<u32>,
    coarse: Ivf,
    /// Category c's rows in ts order.
    lists: Vec<Vec<u32>>,
}

/// One filter's m matching rows: ascending ids (`sel`, scattered layout), positions in the (category, ts) layout
/// and their ids (`pos`, `pos_ids`, contiguous layout), and a bitmap by id (in- and post-filter).
struct Filter {
    sel: Vec<u32>,
    pos: Vec<u32>,
    pos_ids: Vec<u32>,
    bits: Vec<bool>,
}

impl Attrs {
    fn new(base: &Vecs<f32>, kernel: Kernel) -> Attrs {
        let n = base.n();
        let mut ts = vec![0u32; n];
        for (t, i) in sample_ids(n, n, 31).into_iter().enumerate() {
            ts[i] = t as u32;
        }
        let mut coarse = Ivf::build(base, CATS, (64 * CATS).min(n), 10, 23, kernel);
        coarse.data = Vec::new();
        let lists = (0..CATS)
            .map(|c| {
                let mut l = coarse.ids[coarse.offsets[c]..coarse.offsets[c + 1]].to_vec();
                l.sort_unstable_by_key(|&i| ts[i as usize]);
                l
            })
            .collect();
        Attrs { ts, coarse, lists }
    }

    /// The base rows in (category, ts) order: the contiguous layout, where every filter is at most CATS runs.
    fn layout(&self, base: &Vecs<f32>) -> Vecs<f32> {
        Vecs { dim: base.dim, data: self.lists.iter().flatten().flat_map(|&i| base.row(i as usize)).copied().collect() }
    }

    /// A query's group: its category (nearest coarse centroid). Near and far filters are defined per group.
    fn group(&self, q: &[f32], kernel: Kernel) -> usize {
        self.coarse.probes(q, kernel, 1)[0]
    }

    /// Filter `kind` for group `g`: m rows from the fronts of the categories' ts-ordered lists. Uncorrelated is
    /// `ts < m`; near / far fill whole categories by centroid distance from g's, nearest / farthest first.
    fn filter(&self, kind: &str, m: usize, g: usize, kernel: Kernel) -> Filter {
        let take: Vec<usize> = if kind == "uncorrelated" {
            self.lists.iter().map(|l| l.partition_point(|&i| (self.ts[i as usize] as usize) < m)).collect()
        } else {
            let mut order = self.coarse.probes(self.coarse.centroids.row(g), kernel, CATS);
            if kind == "far" {
                order.reverse();
            }
            let (mut take, mut left) = (vec![0; CATS], m);
            for c in order {
                take[c] = left.min(self.lists[c].len());
                left -= take[c];
            }
            take
        };
        let off = &self.coarse.offsets;
        let pos = (0..CATS).flat_map(|c| (off[c]..off[c] + take[c]).map(|p| p as u32)).collect();
        let pos_ids: Vec<u32> = (0..CATS).flat_map(|c| self.lists[c][..take[c]].iter().copied()).collect();
        let mut sel = pos_ids.clone();
        sel.sort_unstable();
        let mut bits = vec![false; self.ts.len()];
        sel.iter().for_each(|&i| bits[i as usize] = true);
        Filter { sel, pos, pos_ids, bits }
    }
}

/// What the strategies read: the contiguous layout, IVF-Flat as V-07 builds it and HNSW as V-09 builds it.
struct Indexes {
    layout: Vecs<f32>,
    ivf: Ivf,
    hnsw: Hnsw,
}

/// `start`, then doubling, capped at and ending with `cap`: the sweep and retry schedule.
fn doubling(start: usize, cap: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(start.clamp(1, cap)), move |&x| (x < cap).then_some((2 * x).min(cap)))
}

/// Pre-filter: exact top-k over rows `pos` of `rows`, reported as `ids` (same order), in BATCH-row distance columns.
fn pre(rows: &Vecs<f32>, pos: &[u32], ids: &[u32], q: &[f32], kernel: Kernel, k: usize) -> Vec<u32> {
    let (mut heap, mut dist) = (BinaryHeap::with_capacity(k + 1), Vec::with_capacity(BATCH));
    for (ps, is) in pos.chunks(BATCH).zip(ids.chunks(BATCH)) {
        dist.clear();
        dist.extend(ps.iter().map(|&p| kernel(q, rows.row(p as usize))));
        for (&x, &id) in dist.iter().zip(is) {
            push_topk(&mut heap, k, Cand(x, id, ()));
        }
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

/// IVF post-filter: the matching rows of the `nprobe` nearest lists; nprobe doubles (each retry rescans) until k ids
/// come back or every list is probed. Returns the ids and the attempts.
fn ivf_post(
    ivf: &Ivf, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, keep: impl Fn(u32) -> bool,
) -> (Vec<u32>, usize) {
    let (mut ids, mut tries) = (Vec::new(), 0);
    for p in doubling(nprobe, ivf.centroids.n()) {
        (ids, tries) = (ivf.search_with(q, kernel, k, p, &keep), tries + 1);
        if ids.len() == k {
            break;
        }
    }
    (ids, tries)
}

/// HNSW post-filter: the unfiltered ef-beam, then the filter; ef doubles until k ids match or the query has computed
/// `budget` distances, then returns what it has. Returns the ids, the distances and the attempts.
fn hnsw_post(
    g: &Hnsw, base: &Vecs<f32>, q: &[f32], k: usize, ef: usize, budget: usize, keep: impl Fn(u32) -> bool,
) -> (Vec<u32>, usize, usize) {
    let (mut ids, mut dists, mut tries) = (Vec::new(), 0, 0);
    for e in doubling(ef, base.n()) {
        let (beam, st) = g.search(base, q, e, e);
        (dists, tries) = (dists + st.dists, tries + 1);
        ids = beam.into_iter().filter(|&id| keep(id)).take(k).collect();
        if ids.len() == k || dists >= budget {
            break;
        }
    }
    (ids, dists, tries)
}

/// Which query `q` is: bench passes every query as `qs.row(i)`, so the slice's offset in `qs` gives i.
fn query_index(qs: &Vecs<f32>, q: &[f32]) -> usize {
    (q.as_ptr() as usize - qs.data.as_ptr() as usize) / std::mem::size_of_val(q)
}

/// A sweep ends at a cell reaching recall 0.99 in one attempt per query (larger settings only cost more), or touching
/// a flat scan's worth (`weight` streamed rows per touched vector).
fn done((recall, touched, attempts): (f64, f64, f64), weight: usize, n: usize) -> bool {
    (recall >= 0.99 && attempts <= 1.0) || touched * weight as f64 >= n as f64
}

/// Every strategy's sweep for one filter kind and selectivity; `fs[g]` is the filter of query group g.
fn sweep(tag: &str, r: &Rung, ix: &Indexes, fs: &[Filter], group: &[usize]) {
    let (n, nq, kernel, nlist, m) = (r.base.n(), r.queries.n(), r.kernel, ix.ivf.centroids.n(), fs[0].sel.len() as f64);
    let fq = |q: &[f32]| &fs[group[query_index(&r.queries, q)]];
    // Untimed first: every id must pass its query's filter; touched vectors and attempts per query go in the label.
    let cell = |label: String, untimed: &dyn Fn(&[f32]) -> (Vec<u32>, f64, usize), search: &dyn Fn(&[f32]) -> Vec<u32>| {
        let (mut touched, mut tries) = (0.0, 0);
        for q in (0..nq).map(|q| r.queries.row(q)) {
            let (ids, t, a) = untimed(q);
            assert!(ids.iter().all(|&id| fq(q).bits[id as usize]), "{tag} {label}: an id fails the filter");
            (touched, tries) = (touched + t, tries + a);
        }
        let (t, a) = (touched / nq as f64, tries as f64 / nq as f64);
        let label = format!("{tag} {label} touched_per_query={t:.1} attempts_per_query={a:.3}");
        (run_config_approx(&label, r, K, t, search), t, a)
    };
    let contiguous = |q: &[f32]| {
        let f = fq(q);
        pre(&ix.layout, &f.pos, &f.pos_ids, q, kernel, K)
    };
    cell("strategy=pre layout=contiguous".into(), &|q| (contiguous(q), m, 1), &contiguous);
    let scattered = |q: &[f32]| {
        let f = fq(q);
        pre(&r.base, &f.sel, &f.sel, q, kernel, K)
    };
    cell("strategy=pre layout=scattered".into(), &|q| (scattered(q), m, 1), &scattered);

    let scanned = |q: &[f32], p: usize, tries: usize| {
        doubling(p, nlist).take(tries).map(|x| ix.ivf.scanned(q, kernel, x) + nlist).sum::<usize>() as f64
    };
    for p in doubling(1, nlist) {
        let search = |q: &[f32]| {
            let f = fq(q);
            ix.ivf.search_with(q, kernel, K, p, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| (search(q), scanned(q, p, 1), 1);
        if done(cell(format!("strategy=in index=ivf nprobe={p}"), &untimed, &search), 1, n) {
            break;
        }
    }
    for p in doubling(1, nlist) {
        let post = |q: &[f32]| {
            let f = fq(q);
            ivf_post(&ix.ivf, q, kernel, K, p, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| {
            let (ids, tries) = post(q);
            (ids, scanned(q, p, tries), tries)
        };
        if done(cell(format!("strategy=post index=ivf nprobe={p}"), &untimed, &|q| post(q).0), 1, n) {
            break;
        }
    }

    for ef in doubling(10, n) {
        let search = |q: &[f32]| {
            let f = fq(q);
            ix.hnsw.search_with(&r.base, q, K, ef, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| {
            let (ids, st) = search(q);
            (ids, st.dists as f64, 1)
        };
        if done(cell(format!("strategy=in index=hnsw ef={ef}"), &untimed, &|q| search(q).0), GRAPH_ROW, n) {
            break;
        }
    }
    for ef in doubling(10, n) {
        let post = |q: &[f32]| {
            let f = fq(q);
            hnsw_post(&ix.hnsw, &r.base, q, K, ef, n / GRAPH_ROW, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| {
            let (ids, dists, tries) = post(q);
            (ids, dists as f64, tries)
        };
        if done(cell(format!("strategy=post index=hnsw ef={ef}"), &untimed, &|q| post(q).0), GRAPH_ROW, n) {
            break;
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut r = start(&args, K)?;
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    run_config("control vectorized neon batch=1024", &r, K, |q| vectorized::search(&r.base, q, kernel, K, BATCH));
    let top = Vecs { dim: r.gt.dim, data: r.gt.data.clone() };
    let t = Instant::now();
    let a = Attrs::new(&r.base, kernel);
    let nlist = (4.0 * (n as f64).sqrt()).round() as usize;
    let ix = Indexes {
        layout: a.layout(&r.base),
        ivf: Ivf::build(&r.base, nlist, (64 * nlist).min(n), 10, 7, kernel),
        hnsw: Hnsw::build(&r.base, M, EFC, 7, kernel),
    };
    let mut sizes: Vec<usize> = a.lists.iter().map(Vec::len).collect();
    sizes.sort_unstable();
    println!(
        "build categories={CATS} category_rows_min_median_max={}/{}/{} nlist={nlist} hnsw_m={M} ef_construction={EFC} build_s={:.2}",
        sizes[0], sizes[CATS / 2], sizes[CATS - 1], t.elapsed().as_secs_f64()
    );
    let group: Vec<usize> = (0..nq).map(|q| a.group(r.queries.row(q), kernel)).collect();
    for kind in KINDS {
        for s in SELECTIVITIES {
            let m = (s * n as f64).round() as usize;
            let tag = format!("filter={kind} selectivity={s} matches={m}");
            if m < K {
                println!("skip {tag}: fewer matching rows than k");
                continue;
            }
            let fs: Vec<Filter> = (0..CATS).map(|g| a.filter(kind, m, g, kernel)).collect();
            // How much of each query's unfiltered top-k its filter keeps: ~s uncorrelated, high near, ~0 far.
            let kept: usize = (0..nq).map(|q| top.row(q)[..K].iter().filter(|&&id| fs[group[q]].bits[id as usize]).count()).sum();
            println!("{tag} unfiltered_top{K}_in_filter={:.4}", kept as f64 / (nq * K) as f64);
            r.gt = Vecs { dim: K, data: (0..nq).flat_map(|q| topk_among(&r.base, &fs[group[q]].sel, r.queries.row(q), K)).collect() };
            sweep(&tag, &r, &ix, &fs, &group);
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

    #[test]
    fn every_strategy_at_exhaustive_settings_equals_brute_force_over_the_matching_rows() {
        // Integer rows (exact ties); every kind for every group at m = 50%, 10%, 1% and k of n = 2000.
        let (n, kern) = (2000, l2sq_neon as Kernel);
        let base = synthetic(n, 16, 3);
        let a = Attrs::new(&base, kern);
        let layout = a.layout(&base);
        let ivf = Ivf::build(&base, 20, n, 5, 7, kern);
        let g = Hnsw::build(&base, 8, 64, 11, kern);
        let mut cat = vec![0; n];
        for (c, l) in a.lists.iter().enumerate() {
            l.iter().for_each(|&i| cat[i as usize] = c);
        }
        for kind in KINDS {
            for m in [1000, 200, 20, K] {
                for grp in 0..CATS {
                    let f = a.filter(kind, m, grp, kern);
                    let label = format!("{kind} m={m} group={grp}");
                    assert!(f.sel.len() == m && f.sel.windows(2).all(|w| w[0] < w[1]), "{label}");
                    assert_eq!(f.bits.iter().filter(|&&b| b).count(), m, "{label}");
                    let mut ids = f.pos_ids.clone();
                    ids.sort_unstable();
                    assert_eq!(ids, f.sel, "{label}");
                    assert!(f.pos.iter().zip(&f.pos_ids).all(|(&p, &i)| layout.row(p as usize) == base.row(i as usize)));
                    // Near takes the group's own category first, far last; uncorrelated is exactly ts < m.
                    let (own, size) = (f.sel.iter().filter(|&&i| cat[i as usize] == grp).count(), a.lists[grp].len());
                    match kind {
                        "uncorrelated" => assert!(f.sel.iter().all(|&i| (a.ts[i as usize] as usize) < m), "{label}"),
                        "near" => assert_eq!(own, m.min(size), "{label}"),
                        _ => assert_eq!(own, m.saturating_sub(n - size), "{label}"),
                    }
                    for s in 0..3 {
                        let q = synthetic(1, 16, 100 + s).data;
                        let keep = |id: u32| f.bits[id as usize];
                        let want = topk_among(&base, &f.sel, &q, K);
                        assert_eq!(pre(&layout, &f.pos, &f.pos_ids, &q, kern, K), want, "pre contiguous {label}");
                        assert_eq!(pre(&base, &f.sel, &f.sel, &q, kern, K), want, "pre scattered {label}");
                        assert_eq!(ivf.search_with(&q, kern, K, 20, keep), want, "in ivf {label}");
                        assert_eq!(ivf_post(&ivf, &q, kern, K, 20, keep).0, want, "post ivf {label}");
                        assert_eq!(g.search_with(&base, &q, K, n, keep).0, want, "in hnsw {label}");
                        assert_eq!(hnsw_post(&g, &base, &q, K, n, usize::MAX, keep).0, want, "post hnsw {label}");
                    }
                }
            }
        }
    }

    #[test]
    fn post_filters_retry_until_k_ids_match_or_the_budget_is_spent() {
        // A 1% uncorrelated filter: from the smallest start both post-filters must retry; budget 0 allows one attempt.
        let (n, kern) = (2000, l2sq_neon as Kernel);
        let base = synthetic(n, 16, 3);
        let a = Attrs::new(&base, kern);
        let ivf = Ivf::build(&base, 20, n, 5, 7, kern);
        let g = Hnsw::build(&base, 8, 64, 11, kern);
        let f = a.filter("uncorrelated", 20, 0, kern);
        let keep = |id: u32| f.bits[id as usize];
        let q = synthetic(1, 16, 100).data;
        let (ids, tries) = ivf_post(&ivf, &q, kern, K, 1, keep);
        assert!(ids.len() == K && ids.iter().all(|&i| keep(i)) && tries > 1, "ivf tries={tries}");
        let (ids, dists, tries) = hnsw_post(&g, &base, &q, K, 10, usize::MAX, keep);
        assert!(ids.len() == K && ids.iter().all(|&i| keep(i)) && tries > 1 && dists > 0, "hnsw tries={tries}");
        assert_eq!(hnsw_post(&g, &base, &q, K, 10, 0, keep).2, 1);
        assert_eq!(doubling(1, 20).collect::<Vec<_>>(), [1, 2, 4, 8, 16, 20]);
        assert_eq!(doubling(40, 20).collect::<Vec<_>>(), [20]);
        let qs = synthetic(5, 4, 1);
        assert_eq!((0..5).map(|i| query_index(&qs, qs.row(i))).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    }
}
