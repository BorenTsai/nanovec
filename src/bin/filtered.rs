//! V-21: filtered top-k by pre-, in- and post-filter over IVF-Flat and HNSW, for uncorrelated and correlated filters
//! at five selectivities (src/NOTES.md, "Filtered search"). Usage: filtered sift <n_base> <n_queries> [crossover]
use nanovec::bench::{end, run_config, run_config_approx, start, Rung};
use nanovec::data::{topk_among, Vecs};
use nanovec::exec::vectorized;
use nanovec::filter::{scan_selvec, ts_column};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::Kernel;
use std::time::Instant;

const K: usize = 10;
/// Categories are coarse k-means clusters (V-20's random `category` also has 16 values).
const CATS: usize = 16;
const M: usize = 32;
const EFC: usize = 200;
/// A graph distance costs ~8 streamed rows (V-09 ~300 cycles, V-14 36), so n/8 HNSW distances ≈ one flat scan.
const GRAPH_ROW: usize = 8;
const KINDS: [&str; 3] = ["uncorrelated", "near", "far"];
const SELECTIVITIES: [f64; 5] = [0.5, 0.1, 0.01, 0.001, 0.0001];
/// `crossover` (1M, architect 2026-12-10): the uncorrelated filter around PLAN's crossovers, without IVF.
const CROSSOVER: [f64; 5] = [0.1, 0.03, 0.01, 0.003, 0.001];

/// Synthetic attributes: V-20's `ts` (a seeded permutation of 0..n, uncorrelated with the vectors) and the category,
/// the row's coarse k-means cluster (correlated). `coarse` keeps centroids and lists; its row copy is dropped.
struct Attrs {
    ts: Vec<u32>,
    coarse: Ivf,
    /// Category c's rows in ts order.
    lists: Vec<Vec<u32>>,
}

/// One filter's m matching rows: ascending ids (`sel`, scattered layout), positions in the (category, ts) layout
/// (`pos`, contiguous layout), and a bitmap by id (the `keep` of in- and post-filter).
struct Filter {
    sel: Vec<u32>,
    pos: Vec<u32>,
    bits: Vec<bool>,
}

impl Attrs {
    fn new(base: &Vecs<f32>, kernel: Kernel) -> Attrs {
        let (n, ts) = (base.n(), ts_column(base.n(), 31));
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

    /// The contiguous layout: the rows of the categories' ts-ordered lists end to end (category c from
    /// `coarse.offsets[c]`), so every filter is at most CATS runs. Returns the rows and their ids.
    fn layout(&self, base: &Vecs<f32>) -> (Vecs<f32>, Vec<u32>) {
        let ids = self.lists.concat();
        (Vecs { dim: base.dim, data: ids.iter().flat_map(|&i| base.row(i as usize)).copied().collect() }, ids)
    }

    /// A query's group: its category (nearest coarse centroid). Near and far filters are defined per group.
    fn group(&self, q: &[f32], kernel: Kernel) -> usize {
        self.coarse.probes(q, kernel, 1)[0]
    }

    /// Filter `kind` for group `g`: m rows, one ts range per category list. Uncorrelated is the ts window j·m..(j+1)·m,
    /// j = g mod n/m; near / far fill whole categories by centroid distance from g's, nearest / farthest first.
    fn filter(&self, kind: &str, m: usize, g: usize, kernel: Kernel) -> Filter {
        let span: Vec<(usize, usize)> = if kind == "uncorrelated" {
            let j = g % (self.ts.len() / m);
            let at = |l: &[u32], t: usize| l.partition_point(|&i| (self.ts[i as usize] as usize) < t);
            self.lists.iter().map(|l| (at(l, j * m), at(l, (j + 1) * m))).collect()
        } else {
            let mut order = self.coarse.probes(self.coarse.centroids.row(g), kernel, CATS);
            if kind == "far" {
                order.reverse();
            }
            let (mut span, mut left) = (vec![(0, 0); CATS], m);
            for c in order {
                span[c].1 = left.min(self.lists[c].len());
                left -= span[c].1;
            }
            span
        };
        let off = &self.coarse.offsets;
        let pos = (0..CATS).flat_map(|c| (off[c] + span[c].0..off[c] + span[c].1).map(|p| p as u32)).collect();
        let mut sel: Vec<u32> = (0..CATS).flat_map(|c| self.lists[c][span[c].0..span[c].1].iter().copied()).collect();
        sel.sort_unstable();
        let mut bits = vec![false; self.ts.len()];
        sel.iter().for_each(|&i| bits[i as usize] = true);
        Filter { sel, pos, bits }
    }
}

/// What the strategies read: the contiguous layout and its ids, the identity id map of the base (scattered layout),
/// IVF-Flat as V-07 builds it (None under `crossover`) and HNSW as V-09 builds it.
struct Indexes {
    layout: Vecs<f32>,
    layout_ids: Vec<u32>,
    identity: Vec<u32>,
    ivf: Option<Ivf>,
    hnsw: Hnsw,
}

/// `start`, then doubling, capped at and ending with `cap`: the sweep and retry schedule.
fn doubling(start: usize, cap: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(start.clamp(1, cap)), move |&x| (x < cap).then_some((2 * x).min(cap)))
}

/// IVF post-filter: the matching rows of the `nprobe` nearest lists; nprobe doubles (each retry rescans) until K ids
/// come back or every list is probed. Returns the ids and the attempts.
fn ivf_post(ivf: &Ivf, q: &[f32], kernel: Kernel, nprobe: usize, keep: impl Fn(u32) -> bool) -> (Vec<u32>, usize) {
    let (mut ids, mut tries) = (Vec::new(), 0);
    for p in doubling(nprobe, ivf.centroids.n()) {
        (ids, tries) = (ivf.search_with(q, kernel, K, p, &keep), tries + 1);
        if ids.len() == K {
            break;
        }
    }
    (ids, tries)
}

/// HNSW in-filter: V-15's `keep` search, cut at `budget` distances; a cut query gives up and returns no ids (a miss).
/// Returns the ids and the distances.
fn hnsw_in(
    g: &Hnsw, base: &Vecs<f32>, q: &[f32], kernel: Kernel, ef: usize, budget: usize, keep: impl Fn(u32) -> bool,
) -> (Vec<u32>, usize) {
    let (ids, st) = g.search_rows(base, q, kernel, K, ef, budget, keep);
    (if st.dists >= budget { Vec::new() } else { ids }, st.dists)
}

/// HNSW post-filter: the unfiltered ef-beam, then the filter; ef doubles until K ids match. At `budget` distances
/// (attempts summed, cut mid-search) it gives up and returns no ids. Returns the ids, distances and attempts.
fn hnsw_post(
    g: &Hnsw, base: &Vecs<f32>, q: &[f32], kernel: Kernel, ef: usize, budget: usize, keep: impl Fn(u32) -> bool,
) -> (Vec<u32>, usize, usize) {
    let (mut dists, mut tries) = (0, 0);
    for e in doubling(ef, base.n()) {
        let (beam, st) = g.search_rows(base, q, kernel, e, e, budget - dists, |_| true);
        (dists, tries) = (dists + st.dists, tries + 1);
        if dists >= budget {
            break;
        }
        let ids: Vec<u32> = beam.into_iter().filter(|&id| keep(id)).take(K).collect();
        if ids.len() == K {
            return (ids, dists, tries);
        }
    }
    (Vec::new(), dists, tries)
}

/// Which query `q` is: bench passes every query as `qs.row(i)`, so the slice's offset in `qs` gives i.
fn query_index(qs: &Vecs<f32>, q: &[f32]) -> usize {
    let (bytes, row) = ((q.as_ptr() as usize).wrapping_sub(qs.data.as_ptr() as usize), std::mem::size_of_val(q));
    let i = bytes / row;
    assert!(q.len() == qs.dim && i < qs.n() && i * row == bytes, "query is not a row of the query set");
    i
}

/// A sweep ends at recall 0.99 in one attempt per query, at half its queries giving up, or once the first attempt
/// alone costs `limit` streamed rows (`weight` per touched vector); src/NOTES.md, "Sweeps".
fn done((recall, first, attempts, gave_up): (f64, f64, f64, f64), weight: usize, limit: usize) -> bool {
    (recall >= 0.99 && attempts <= 1.0) || gave_up >= 0.5 || first * weight as f64 >= limit as f64
}

/// One query's untimed run of a strategy: ids, vectors touched in all and in the first attempt, attempts, gave up.
type Run = (Vec<u32>, f64, f64, usize, bool);

/// Every strategy's sweep for one filter kind and selectivity; `fs[g]` is the filter of query group g.
fn sweep(tag: &str, r: &Rung, ix: &Indexes, fs: &[Filter], group: &[usize], m: usize) {
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    let fq = |q: &[f32]| &fs[group[query_index(&r.queries, q)]];
    let (cap, limit) = (n / GRAPH_ROW, n.min(GRAPH_ROW * m));
    // Untimed first: every id must pass its query's filter; per-query work, attempts and give-ups go in the label.
    let cell = |label: String, untimed: &dyn Fn(&[f32]) -> Run, search: &dyn Fn(&[f32]) -> Vec<u32>| {
        let (mut touched, mut first, mut tries, mut gave_up) = (0.0, 0.0, 0, 0);
        for q in (0..nq).map(|q| r.queries.row(q)) {
            let (ids, t, f, a, g) = untimed(q);
            assert!(ids.iter().all(|&id| fq(q).bits[id as usize]), "{tag} {label}: an id fails the filter");
            (touched, first, tries, gave_up) = (touched + t, first + f, tries + a, gave_up + g as usize);
        }
        let per = |x: f64| x / nq as f64;
        let (t, f, a, g) = (per(touched), per(first), per(tries as f64), per(gave_up as f64));
        let label = format!(
            "{tag} {label} touched_per_query={t:.1} attempts_per_query={a:.3} gave_up_per_query={g:.3} first_touched_per_query={f:.1}"
        );
        (run_config_approx(&label, r, K, t, search), f, a, g)
    };
    let mf = m as f64;
    let contiguous = |q: &[f32]| scan_selvec(&ix.layout, &ix.layout_ids, &fq(q).pos, q, kernel, K);
    cell("strategy=pre layout=contiguous".into(), &|q| (contiguous(q), mf, mf, 1, false), &contiguous);
    let scattered = |q: &[f32]| scan_selvec(&r.base, &ix.identity, &fq(q).sel, q, kernel, K);
    cell("strategy=pre layout=scattered".into(), &|q| (scattered(q), mf, mf, 1, false), &scattered);

    if let Some(ivf) = &ix.ivf {
        let nlist = ivf.centroids.n();
        let scanned = |q: &[f32], p: usize, tries: usize| {
            doubling(p, nlist).take(tries).map(|x| ivf.scanned(q, kernel, x) + nlist).sum::<usize>() as f64
        };
        for p in doubling(1, nlist) {
            let search = |q: &[f32]| {
                let f = fq(q);
                ivf.search_with(q, kernel, K, p, |id| f.bits[id as usize])
            };
            let untimed = |q: &[f32]| (search(q), scanned(q, p, 1), scanned(q, p, 1), 1, false);
            if done(cell(format!("strategy=in index=ivf nprobe={p}"), &untimed, &search), 1, limit) {
                break;
            }
        }
        for p in doubling(1, nlist) {
            let post = |q: &[f32]| {
                let f = fq(q);
                ivf_post(ivf, q, kernel, p, |id| f.bits[id as usize])
            };
            let untimed = |q: &[f32]| {
                let (ids, tries) = post(q);
                (ids, scanned(q, p, tries), scanned(q, p, 1), tries, false)
            };
            if done(cell(format!("strategy=post index=ivf nprobe={p}"), &untimed, &|q| post(q).0), 1, limit) {
                break;
            }
        }
    }

    for ef in doubling(10, n) {
        let search = |q: &[f32]| {
            let f = fq(q);
            hnsw_in(&ix.hnsw, &r.base, q, kernel, ef, cap, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| {
            let (ids, dists) = search(q);
            (ids, dists as f64, dists as f64, 1, dists >= cap)
        };
        if done(cell(format!("strategy=in index=hnsw ef={ef}"), &untimed, &|q| search(q).0), GRAPH_ROW, limit) {
            break;
        }
    }
    for ef in doubling(10, n) {
        let post = |q: &[f32]| {
            let f = fq(q);
            hnsw_post(&ix.hnsw, &r.base, q, kernel, ef, cap, |id| f.bits[id as usize])
        };
        let untimed = |q: &[f32]| {
            // The first attempt is one unfiltered search at the starting ef, cut at the cap.
            let first = ix.hnsw.search_rows(&r.base, q, kernel, ef, ef, cap, |_| true).1.dists;
            let (ids, dists, tries) = post(q);
            (ids, dists as f64, first as f64, tries, dists >= cap)
        };
        if done(cell(format!("strategy=post index=hnsw ef={ef}"), &untimed, &|q| post(q).0), GRAPH_ROW, limit) {
            break;
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let crossover = args.get(3).is_some_and(|a| a == "crossover");
    let (kinds, sels): (&[&str], &[f64]) = if crossover { (&["uncorrelated"], &CROSSOVER) } else { (&KINDS, &SELECTIVITIES) };
    let mut r = start(&args, K)?;
    let (n, nq, kernel) = (r.base.n(), r.queries.n(), r.kernel);
    run_config("control vectorized neon batch=1024", &r, K, |q| vectorized::search(&r.base, q, kernel, K, 1024));
    let top = Vecs { dim: r.gt.dim, data: r.gt.data.clone() };
    let t = Instant::now();
    let a = Attrs::new(&r.base, kernel);
    let nlist = (4.0 * (n as f64).sqrt()).round() as usize;
    let (layout, layout_ids) = a.layout(&r.base);
    let ix = Indexes {
        layout,
        layout_ids,
        identity: (0..n as u32).collect(),
        ivf: (!crossover).then(|| Ivf::build(&r.base, nlist, (64 * nlist).min(n), 10, 7, kernel)),
        hnsw: Hnsw::build(&r.base, M, EFC, 7, kernel),
    };
    println!(
        "build categories={CATS} category_rows_min_median_max={} nlist={} hnsw_m={M} ef_construction={EFC} build_s={:.2}",
        a.coarse.skew(), ix.ivf.as_ref().map_or(0, |i| i.centroids.n()), t.elapsed().as_secs_f64()
    );
    let group: Vec<usize> = (0..nq).map(|q| a.group(r.queries.row(q), kernel)).collect();
    for &kind in kinds {
        for &s in sels {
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
            sweep(&tag, &r, &ix, &fs, &group, m);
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
        let ((layout, layout_ids), identity) = (a.layout(&base), (0..n as u32).collect::<Vec<u32>>());
        assert_eq!(layout_ids, a.lists.concat(), "the layout is the categories' ts-ordered lists end to end");
        assert!((0..n).all(|p| layout.row(p) == base.row(layout_ids[p] as usize)));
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
                    let mut ids: Vec<u32> = f.pos.iter().map(|&p| layout_ids[p as usize]).collect();
                    ids.sort_unstable();
                    assert_eq!(ids, f.sel, "{label}");
                    // Near takes the group's own category first, far last; uncorrelated is ts window j = grp mod n/m.
                    let (own, size) = (f.sel.iter().filter(|&&i| cat[i as usize] == grp).count(), a.lists[grp].len());
                    match kind {
                        "uncorrelated" => {
                            let j = grp % (n / m);
                            assert!(f.sel.iter().all(|&i| (a.ts[i as usize] as usize) / m == j), "{label}")
                        }
                        "near" => assert_eq!(own, m.min(size), "{label}"),
                        _ => assert_eq!(own, m.saturating_sub(n - size), "{label}"),
                    }
                    for s in 0..3 {
                        let q = synthetic(1, 16, 100 + s).data;
                        let keep = |id: u32| f.bits[id as usize];
                        let want = topk_among(&base, &f.sel, &q, K);
                        assert_eq!(scan_selvec(&layout, &layout_ids, &f.pos, &q, kern, K), want, "pre contiguous {label}");
                        assert_eq!(scan_selvec(&base, &identity, &f.sel, &q, kern, K), want, "pre scattered {label}");
                        assert_eq!(ivf.search_with(&q, kern, K, 20, keep), want, "in ivf {label}");
                        assert_eq!(ivf_post(&ivf, &q, kern, 20, keep).0, want, "post ivf {label}");
                        assert_eq!(hnsw_in(&g, &base, &q, kern, n, usize::MAX, keep).0, want, "in hnsw {label}");
                        assert_eq!(hnsw_post(&g, &base, &q, kern, n, usize::MAX, keep).0, want, "post hnsw {label}");
                    }
                }
            }
        }
    }

    #[test]
    fn post_filters_retry_until_k_ids_match_and_graph_searches_give_up_at_the_budget() {
        // A 1% uncorrelated filter: from the smallest start both post-filters must retry; a budget cut returns no ids.
        let (n, kern) = (2000, l2sq_neon as Kernel);
        let base = synthetic(n, 16, 3);
        let a = Attrs::new(&base, kern);
        let ivf = Ivf::build(&base, 20, n, 5, 7, kern);
        let g = Hnsw::build(&base, 8, 64, 11, kern);
        let f = a.filter("uncorrelated", 20, 3, kern);
        let keep = |id: u32| f.bits[id as usize];
        let q = synthetic(1, 16, 100).data;
        let (ids, tries) = ivf_post(&ivf, &q, kern, 1, keep);
        assert!(ids.len() == K && ids.iter().all(|&i| keep(i)) && tries > 1, "ivf tries={tries}");
        let (ids, dists, tries) = hnsw_post(&g, &base, &q, kern, 10, usize::MAX, keep);
        assert!(ids.len() == K && ids.iter().all(|&i| keep(i)) && tries > 1, "hnsw tries={tries}");
        // Budget = the uncut work: a no-op one distance above it, a give-up (no ids) at it; same for in-filter.
        assert_eq!(hnsw_post(&g, &base, &q, kern, 10, dists + 1, keep), (ids.clone(), dists, tries));
        assert!(hnsw_post(&g, &base, &q, kern, 10, dists, keep).0.is_empty());
        let (ids, dists) = hnsw_in(&g, &base, &q, kern, 10, usize::MAX, keep);
        assert_eq!(hnsw_in(&g, &base, &q, kern, 10, dists + 1, keep), (ids, dists));
        assert!(hnsw_in(&g, &base, &q, kern, 10, dists, keep).0.is_empty());
        assert_eq!(doubling(1, 20).collect::<Vec<_>>(), [1, 2, 4, 8, 16, 20]);
        assert_eq!(doubling(40, 20).collect::<Vec<_>>(), [20]);
        let qs = synthetic(5, 4, 1);
        assert_eq!((0..5).map(|i| query_index(&qs, qs.row(i))).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    }
}
