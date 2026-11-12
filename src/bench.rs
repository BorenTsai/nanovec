use crate::data::{ground_truth, read_fvecs, read_ivecs, synthetic, Vecs};
use crate::kernels::{l2sq_auto, l2sq_scalar, Kernel};
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

pub const MIN_SECS: f64 = 0.1; // each timed rep runs at least this long
pub const REPS: usize = 5; // timed reps per cell, in one process
const MARKER_FLOATS: usize = 8192; // 32 KiB marker block: fits every core's L1d

/// Tie-aware recall@k: distinct ids among the first k found whose distance is <= the k-th true
/// distance, divided by k. Both sides use `l2sq_auto` on `base`, so exact `<=` is consistent.
pub fn recall_at_k(base: &Vecs<f32>, query: &[f32], found: &[u32], truth: &[u32], k: usize) -> f64 {
    assert!(k > 0 && truth.len() >= k, "need k > 0 true neighbours");
    let d = |id: u32| l2sq_auto(base.row(id as usize), query);
    let kth = d(truth[k - 1]);
    let mut hits: Vec<u32> = found.iter().take(k).copied().filter(|&id| d(id) <= kth).collect();
    hits.sort_unstable();
    hits.dedup();
    hits.len() as f64 / k as f64
}

extern "C" {
    fn pthread_set_qos_class_self_np(qos: u32, relpri: i32) -> i32;
}

/// Requests QOS_CLASS_USER_INTERACTIVE (P-cores preferred, not guaranteed); returns the rc.
pub fn request_p_cores() -> i32 {
    unsafe { pthread_set_qos_class_self_np(0x21, 0) }
}

/// Doubles `passes` until `run(passes)` reports MIN_SECS (also a warm-up), then returns REPS results.
pub fn reps<T>(mut run: impl FnMut(usize) -> (f64, T)) -> (usize, Vec<T>) {
    let mut passes = 1;
    while run(passes).0 < MIN_SECS {
        passes *= 2;
    }
    (passes, (0..REPS).map(|_| run(passes).1).collect())
}

/// ns per distance of `f(q, row)` over every d-sized row of `block` (REPS values) and the passes used.
pub fn kernel_cell(f: Kernel, q: &[f32], block: &[f32], d: usize) -> (usize, Vec<f64>) {
    let (f, rows) = (black_box(f), block.len() / d);
    reps(|passes| {
        let t = Instant::now();
        let mut sink = 0.0f32;
        for _ in 0..passes {
            for row in black_box(block).chunks_exact(d) {
                sink += f(q, row);
            }
        }
        black_box(sink);
        let s = t.elapsed().as_secs_f64();
        (s, s * 1e9 / (rows * passes) as f64)
    })
}

/// Clock marker: l2sq_scalar on a 32 KiB block at d=768 is one dependent fmadd per element, so it tracks clock.
pub fn print_marker(data: &[f32], when: &str) {
    let d = 768;
    let (_, ns) = kernel_cell(l2sq_scalar, &data[data.len() - d..], &data[..MARKER_FLOATS / d * d], d);
    println!("marker {when} ns_per_dist={}", join(&ns));
}

pub fn join(xs: &[f64]) -> String {
    xs.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(",")
}

/// Runs `search` on every query, `passes` times; returns total seconds and each call's latency in ns.
pub fn time_queries(queries: &Vecs<f32>, passes: usize, search: &mut impl FnMut(&[f32]) -> Vec<u32>) -> (f64, Vec<f64>) {
    let mut lat = Vec::with_capacity(passes * queries.n());
    for _ in 0..passes {
        for q in 0..queries.n() {
            let t = Instant::now();
            black_box(search(black_box(queries.row(q))));
            lat.push(t.elapsed().as_nanos() as f64);
        }
    }
    (lat.iter().sum::<f64>() / 1e9, lat)
}

/// Value at quantile `p` (0..=1) of `xs`, by sorting a copy.
pub fn quantile(xs: &[f64], p: f64) -> f64 {
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * p).round() as usize]
}

/// One SIFT rung: the first n base vectors, the first nq queries and their exact top-100 for that prefix.
pub struct Rung {
    pub base: Vecs<f32>,
    pub queries: Vecs<f32>,
    pub gt: Vecs<u32>,
}

pub fn load_rung(n: usize, nq: usize) -> std::io::Result<Rung> {
    let dir = Path::new("data/sift");
    let base = read_fvecs(&dir.join("sift_base.fvecs"), n)?;
    let queries = read_fvecs(&dir.join("sift_query.fvecs"), nq)?;
    let gt = read_ivecs(&dir.join(format!("gt_{n}.ivecs")), nq)?;
    assert_eq!((base.n(), queries.n(), gt.n()), (n, nq, nq), "rung files too short");
    Ok(Rung { base, queries, gt })
}

/// A synthetic rung (seeded integer vectors) with exact top-k ground truth computed by brute force.
pub fn synthetic_rung(n: usize, nq: usize, dim: usize, k: usize) -> Rung {
    let (base, queries) = (synthetic(n, dim, 1), synthetic(nq, dim, 2));
    let gt = ground_truth(&base, &queries, k);
    Rung { base, queries, gt }
}

/// Common start of a timing binary: loads `sift <n> <nq>` or `syn <n> <nq> <dim>` from `args` (synthetic
/// ground truth is top-`k`), requests P-cores, prints the header and the start clock marker.
pub fn start(args: &[String], k: usize) -> std::io::Result<Rung> {
    let usage = "expected sift <n_base> <n_queries> | syn <n_base> <n_queries> <dim>";
    let num = |i: usize| args.get(i).map(|a| a.parse::<usize>().expect(usage)).expect(usage);
    let (set, n, nq) = (args.first().expect(usage).as_str(), num(1), num(2));
    let qos = request_p_cores();
    let r = match set {
        "sift" => load_rung(n, nq)?,
        "syn" => synthetic_rung(n, nq, num(3), k),
        _ => panic!("{usage}"),
    };
    println!("qos_user_interactive_rc={qos} set={set} n={n} nq={nq} d={}", r.base.dim);
    print_marker(&r.base.data, "start");
    Ok(r)
}

pub fn end(r: &Rung) {
    print_marker(&r.base.data, "end");
}

/// Measures one exact-search config: asserts recall@k = 1.0, then REPS timed reps; prints one line.
pub fn run_config(label: &str, r: &Rung, k: usize, mut search: impl FnMut(&[f32]) -> Vec<u32>) {
    let (n, nq) = (r.base.n(), r.queries.n());
    let recall_q = |q: usize, found: &[u32]| recall_at_k(&r.base, r.queries.row(q), found, r.gt.row(q), k);
    let recall = (0..nq).map(|q| recall_q(q, &search(r.queries.row(q)))).sum::<f64>() / nq as f64;
    assert_eq!(recall, 1.0, "{label}: exact search must have recall 1.0");
    let (passes, lats) = reps(|p| time_queries(&r.queries, p, &mut search));
    let stat = |f: &dyn Fn(&[f64]) -> f64| join(&lats.iter().map(|l| f(l)).collect::<Vec<_>>());
    println!(
        "{label} n={n} passes={passes} recall{k}={recall:.6} ns_per_row={} qps={} p50_us={} p99_us={}",
        stat(&|l| l.iter().sum::<f64>() / l.len() as f64 / n as f64),
        stat(&|l| l.len() as f64 * 1e9 / l.iter().sum::<f64>()),
        stat(&|l| quantile(l, 0.5) / 1e3),
        stat(&|l| quantile(l, 0.99) / 1e3),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2-d points; query origin -> squared distances: id0 0, id1 1, id2 4, id3 4, id4 9, id5 10
    fn base() -> Vecs<f32> {
        Vecs { dim: 2, data: vec![0., 0., 1., 0., 2., 0., 0., -2., 3., 0., 3., 1.] }
    }

    #[test]
    fn recall_counts_overlap_ignoring_order() {
        let b = base();
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[2, 1, 0], &[0, 1, 2], 3), 1.0);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 4], &[0, 1], 2), 0.5);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0], &[0, 1, 2], 3), 1.0 / 3.0);
    }

    #[test]
    fn recall_counts_exact_ties_only_and_ids_once() {
        let b = base();
        // id 3 is a different point at exactly the k-th true distance (4)
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 3], &[0, 1, 2], 3), 1.0);
        // with truth [0, 1, 2, 4] the k-th distance is 9; id 5 at 10 = kth + 1 is not a hit
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 2, 5], &[0, 1, 2, 4], 4), 0.75);
        // found=[1, 1] against truth=[1, 2]
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[1, 1], &[1, 2], 2), 0.5);
    }
}
