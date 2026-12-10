use crate::data::{ground_truth, normalize, read_fvecs, read_ivecs, synthetic, Vecs};
use crate::kernels::{l2sq_neon, l2sq_scalar, neg_dot_neon, Kernel};
use std::hint::black_box;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

pub const MIN_SECS: f64 = 0.1; // each timed rep runs at least this long
pub const REPS: usize = 5; // timed reps per cell, in one process
const MARKER_FLOATS: usize = 8192; // 32 KiB marker block: fits every core's L1d

/// Tie-aware recall@k: distinct ids among the first k found whose distance is <= the k-th true
/// distance, divided by k. Both sides use `kernel` on `base`, so exact `<=` is consistent.
pub fn recall_at_k(base: &Vecs<f32>, query: &[f32], found: &[u32], truth: &[u32], k: usize, kernel: Kernel) -> f64 {
    assert!(k > 0 && truth.len() >= k, "need k > 0 true neighbours");
    let d = |id: u32| kernel(base.row(id as usize), query);
    let kth = d(truth[k - 1]);
    let mut hits: Vec<u32> = found.iter().take(k).copied().filter(|&id| d(id) <= kth).collect();
    hits.sort_unstable();
    hits.dedup();
    hits.len() as f64 / k as f64
}

extern "C" {
    fn pthread_set_qos_class_self_np(qos: u32, relpri: i32) -> i32;
    fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV6) -> i32;
    fn getpid() -> i32;
}

/// `struct rusage_info_v6` from the macOS SDK's `sys/resource.h`, field for field (see src/NOTES.md).
#[repr(C)]
struct RusageInfoV6 {
    ri_uuid: [u8; 16],
    ri_user_time: u64, ri_system_time: u64, ri_pkg_idle_wkups: u64, ri_interrupt_wkups: u64,
    ri_pageins: u64, ri_wired_size: u64, ri_resident_size: u64, ri_phys_footprint: u64,
    ri_proc_start_abstime: u64, ri_proc_exit_abstime: u64, ri_child_user_time: u64,
    ri_child_system_time: u64, ri_child_pkg_idle_wkups: u64, ri_child_interrupt_wkups: u64,
    ri_child_pageins: u64, ri_child_elapsed_abstime: u64, ri_diskio_bytesread: u64,
    ri_diskio_byteswritten: u64, ri_cpu_time_qos_default: u64, ri_cpu_time_qos_maintenance: u64,
    ri_cpu_time_qos_background: u64, ri_cpu_time_qos_utility: u64, ri_cpu_time_qos_legacy: u64,
    ri_cpu_time_qos_user_initiated: u64, ri_cpu_time_qos_user_interactive: u64,
    ri_billed_system_time: u64, ri_serviced_system_time: u64, ri_logical_writes: u64,
    ri_lifetime_max_phys_footprint: u64, ri_instructions: u64, ri_cycles: u64, ri_billed_energy: u64,
    ri_serviced_energy: u64, ri_interval_max_phys_footprint: u64, ri_runnable_time: u64, ri_flags: u64,
    ri_user_ptime: u64, ri_system_ptime: u64, ri_pinstructions: u64, ri_pcycles: u64, ri_energy_nj: u64,
    ri_penergy_nj: u64, ri_secure_time_in_system: u64, ri_secure_ptime_in_system: u64,
    ri_neural_footprint: u64, ri_lifetime_max_neural_footprint: u64, ri_interval_max_neural_footprint: u64,
    ri_reserved: [u64; 9],
}
const _: () = assert!(std::mem::size_of::<RusageInfoV6>() == 16 + 56 * 8); // header: uuid + 47 fields + 9 reserved

/// Process-wide CPU counters (all threads) from `proc_pid_rusage(getpid(), RUSAGE_INFO_V6)`.
#[derive(Clone, Copy, Debug)]
pub struct Counters {
    pub cycles: u64,
    pub pcycles: u64,
}

impl Counters {
    pub fn now() -> Counters {
        let mut ri = std::mem::MaybeUninit::<RusageInfoV6>::zeroed();
        let rc = unsafe { proc_pid_rusage(getpid(), 6, ri.as_mut_ptr()) };
        assert_eq!(rc, 0, "proc_pid_rusage(RUSAGE_INFO_V6) failed");
        let ri = unsafe { ri.assume_init() };
        Counters { cycles: ri.ri_cycles, pcycles: ri.ri_pcycles }
    }

    /// Counts accumulated since `before`.
    pub fn since(self, before: Counters) -> Counters {
        Counters { cycles: self.cycles - before.cycles, pcycles: self.pcycles - before.pcycles }
    }

    /// Share of cycles spent on P-cores (0 when no cycles were counted).
    pub fn p_share(&self) -> f64 {
        if self.cycles == 0 { 0.0 } else { self.pcycles as f64 / self.cycles as f64 }
    }
}

/// `p_share=…` and `cycles_per_<per>=…` lists for one cell; `work_per_rep` counts `per` units (rows or distances).
pub fn counter_fields(cs: &[Counters], work_per_rep: f64, per: &str) -> String {
    let ps: Vec<f64> = cs.iter().map(Counters::p_share).collect();
    let cyc: Vec<f64> = cs.iter().map(|c| c.cycles as f64 / work_per_rep).collect();
    format!("p_share={} cycles_per_{per}={}", join(&ps), join(&cyc))
}

/// Requests QOS_CLASS_USER_INTERACTIVE (P-cores preferred, not guaranteed); returns the rc.
pub fn request_p_cores() -> i32 {
    unsafe { pthread_set_qos_class_self_np(0x21, 0) }
}

/// Doubles `passes` until `run(passes)` reports MIN_SECS (also a warm-up), then returns REPS results
/// with each rep's counter deltas.
pub fn reps<T>(mut run: impl FnMut(usize) -> (f64, T)) -> (usize, Vec<T>, Vec<Counters>) {
    let mut passes = 1;
    while run(passes).0 < MIN_SECS {
        passes *= 2;
    }
    let (mut out, mut cs) = (Vec::with_capacity(REPS), Vec::with_capacity(REPS));
    for _ in 0..REPS {
        let before = Counters::now();
        out.push(run(passes).1);
        cs.push(Counters::now().since(before));
    }
    (passes, out, cs)
}

/// ns per distance of `f(q, row)` over every d-sized row of `block` (REPS values), the passes used and
/// each rep's counters.
pub fn kernel_cell<T>(f: Kernel<T>, q: &[T], block: &[T], d: usize) -> (usize, Vec<f64>, Vec<Counters>) {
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

/// Times `pass`, which covers `rows` rows, with `reps` and prints `label` with ns and cycles per row (V-14, V-20).
pub fn row_cell(label: &str, rows: usize, mut pass: impl FnMut()) {
    let (passes, ns, cs) = reps(|p| {
        let t = Instant::now();
        for _ in 0..p {
            pass();
        }
        let s = t.elapsed().as_secs_f64();
        (s, s * 1e9 / (p * rows) as f64)
    });
    println!("{label} passes={passes} ns_per_row={} {}", join(&ns), counter_fields(&cs, (passes * rows) as f64, "row"));
}

/// Clock marker: l2sq_scalar on a 32 KiB block at d=768 is one dependent fmadd per element, so it tracks clock.
pub fn marker_ns(data: &[f32]) -> Vec<f64> {
    let d = 768;
    kernel_cell(l2sq_scalar, &data[data.len() - d..], &data[..MARKER_FLOATS / d * d], d).1
}

pub fn print_marker(data: &[f32], when: &str) {
    println!("marker {when} ns_per_dist={}", join(&marker_ns(data)));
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

/// Calls `work(i)` for i = 0, 1, … on `threads` scoped workers (P-cores requested) claiming i from one counter,
/// until i reaches `total` or `until` passes; returns how many calls ran (V-10).
pub fn parallel(threads: usize, total: usize, until: Option<Instant>, work: &(impl Fn(usize) + Sync)) -> usize {
    let next = AtomicUsize::new(0);
    let worker = || {
        request_p_cores();
        let mut done = 0;
        loop {
            let i = next.fetch_add(1, Relaxed);
            if i >= total || until.is_some_and(|u| Instant::now() >= u) {
                return done;
            }
            work(i);
            done += 1;
        }
    };
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(worker)).collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// Value at quantile `p` (0..=1) of `xs`, by sorting a copy.
pub fn quantile(xs: &[f64], p: f64) -> f64 {
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * p).round() as usize]
}

/// One rung: the first n base vectors, the first nq queries and their exact top-100 for that prefix, by `kernel`.
pub struct Rung {
    pub base: Vecs<f32>,
    pub queries: Vecs<f32>,
    pub gt: Vecs<u32>,
    /// The set's distance for search, ground truth and recall alike (`set_kernel`).
    pub kernel: Kernel,
}

/// Squared L2 for SIFT; negated dot for GloVe, whose rows `read_set` normalizes, so it ranks by angle.
pub fn set_kernel(set: &str) -> Kernel {
    if set == "glove" { neg_dot_neon } else { l2sq_neon }
}

/// The first n base and nq query vectors of `set` (sift or glove) from data/<set>/; GloVe rows are normalized.
pub fn read_set(set: &str, n: usize, nq: usize) -> std::io::Result<(Vecs<f32>, Vecs<f32>)> {
    assert!(set == "sift" || set == "glove", "unknown set {set}");
    let dir = Path::new("data").join(set);
    let mut base = read_fvecs(&dir.join(format!("{set}_base.fvecs")), n)?;
    let mut queries = read_fvecs(&dir.join(format!("{set}_query.fvecs")), nq)?;
    if set == "glove" {
        normalize(&mut base);
        normalize(&mut queries);
    }
    Ok((base, queries))
}

pub fn load_set(set: &str, n: usize, nq: usize) -> std::io::Result<Rung> {
    let (base, queries) = read_set(set, n, nq)?;
    let gt = read_ivecs(&Path::new("data").join(set).join(format!("gt_{n}.ivecs")), nq)?;
    assert_eq!((base.n(), queries.n(), gt.n()), (n, nq, nq), "rung files too short");
    Ok(Rung { base, queries, gt, kernel: set_kernel(set) })
}

pub fn load_rung(n: usize, nq: usize) -> std::io::Result<Rung> {
    load_set("sift", n, nq)
}

/// A synthetic rung (seeded integer vectors) with exact top-k ground truth computed by brute force.
pub fn synthetic_rung(n: usize, nq: usize, dim: usize, k: usize) -> Rung {
    let (base, queries) = (synthetic(n, dim, 1), synthetic(nq, dim, 2));
    let gt = ground_truth(&base, &queries, k, l2sq_neon);
    Rung { base, queries, gt, kernel: l2sq_neon }
}

/// Common start of a timing binary: loads `sift <n> <nq>` or `syn <n> <nq> <dim>` from `args` (synthetic
/// ground truth is top-`k`), requests P-cores, prints the header and the start clock marker.
pub fn start(args: &[String], k: usize) -> std::io::Result<Rung> {
    let msg = "glove (angular, -dot) runs only in ivf and hnsw; this binary searches with L2";
    assert_ne!(args.first().map(String::as_str), Some("glove"), "{msg}");
    start_any(args, k)
}

/// `start` that also loads `glove <n> <nq>`, for binaries that search with `Rung::kernel` (ivf, hnsw).
pub fn start_any(args: &[String], k: usize) -> std::io::Result<Rung> {
    let usage = "expected sift|glove <n_base> <n_queries> | syn <n_base> <n_queries> <dim>";
    let num = |i: usize| args.get(i).map(|a| a.parse::<usize>().expect(usage)).expect(usage);
    let (set, n, nq) = (args.first().expect(usage).as_str(), num(1), num(2));
    let qos = request_p_cores();
    let r = match set {
        "sift" | "glove" => load_set(set, n, nq)?,
        "syn" => synthetic_rung(n, nq, num(3), k),
        _ => panic!("{usage}"),
    };
    println!("qos_user_interactive_rc={qos} set={set} n={n} nq={nq} d={}", r.base.dim);
    print_marker(&r.base.data, "start");
    Ok(r)
}

/// Rests 10 s first, so the marker sees the machine's state rather than the workload's after-effects (V-12/V-05).
pub fn end(r: &Rung) {
    std::thread::sleep(std::time::Duration::from_secs(10));
    print_marker(&r.base.data, "end");
}

/// Mean recall@k of `search` over the rung's queries against `r.gt`; untimed.
pub fn mean_recall(r: &Rung, k: usize, mut search: impl FnMut(&[f32]) -> Vec<u32>) -> f64 {
    let (qs, nq) = (&r.queries, r.queries.n());
    (0..nq).map(|q| recall_at_k(&r.base, qs.row(q), &search(qs.row(q)), r.gt.row(q), k, r.kernel)).sum::<f64>() / nq as f64
}

/// Smallest setting in `opts` whose recall reaches 0.95, as "<setting>"; else "<last>_target_missed" (V-15).
pub fn pick(opts: &[usize], rec: impl Fn(usize) -> f64) -> (usize, &'static str) {
    opts.iter().find(|&&o| rec(o) >= 0.95).map_or((*opts.last().unwrap(), "_target_missed"), |&o| (o, ""))
}

/// `start`, then doubling, capped at and ending with `cap`: the sweep and retry schedule (V-21, V-23).
pub fn doubling(start: usize, cap: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(start.clamp(1, cap)), move |&x| (x < cap).then_some((2 * x).min(cap)))
}

/// Which query `q` is: `measure` passes every query as `qs.row(i)`, so the slice's offset in `qs` gives i (V-21).
pub fn query_index(qs: &Vecs<f32>, q: &[f32]) -> usize {
    let (bytes, row) = ((q.as_ptr() as usize).wrapping_sub(qs.data.as_ptr() as usize), std::mem::size_of_val(q));
    let i = bytes / row;
    assert!(q.len() == qs.dim && i < qs.n() && i * row == bytes, "query is not a row of the query set");
    i
}

/// Runs `f` once (a one-shot cost, e.g. a rebuild); returns its result, wall seconds and CPU counters.
pub fn once<T>(f: impl FnOnce() -> T) -> (T, f64, Counters) {
    let (c0, t) = (Counters::now(), Instant::now());
    let x = f();
    (x, t.elapsed().as_secs_f64(), Counters::now().since(c0))
}

/// Times one pass of `insert` over `ids` (one-shot, V-15) and prints an `insert <label> count=…` line.
pub fn time_inserts(label: &str, ids: &[u32], mut insert: impl FnMut(u32)) {
    let ((), s, c) = once(|| ids.iter().for_each(|&v| insert(v)));
    let n = ids.len() as f64;
    println!(
        "insert {label} count={} ns_per_insert={:.1} cycles_per_insert={:.1} p_share={:.3}",
        ids.len(), s * 1e9 / n, c.cycles as f64 / n, c.p_share()
    );
}

/// Measures one exact-search config: asserts recall@k = 1.0, then REPS timed reps; prints one line.
pub fn run_config(label: &str, r: &Rung, k: usize, search: impl FnMut(&[f32]) -> Vec<u32>) {
    let recall = measure(label, r, k, r.base.n() as f64, "row", search);
    assert_eq!(recall, 1.0, "{label}: exact search must have recall 1.0");
}

/// Measures one approximate config that touches `touched` vectors per query on average (every vector a
/// distance is computed for, e.g. centroids + list rows); returns recall@k.
pub fn run_config_approx(label: &str, r: &Rung, k: usize, touched: f64, search: impl FnMut(&[f32]) -> Vec<u32>) -> f64 {
    measure(label, r, k, touched, "touched", search)
}

/// Mean recall@k over all queries, then REPS timed reps; per-`per` costs use `work` units per query.
fn measure(label: &str, r: &Rung, k: usize, work: f64, per: &str, mut search: impl FnMut(&[f32]) -> Vec<u32>) -> f64 {
    let (nq, recall) = (r.queries.n(), mean_recall(r, k, &mut search));
    let (passes, lats, cs) = reps(|p| time_queries(&r.queries, p, &mut search));
    let stat = |f: &dyn Fn(&[f64]) -> f64| join(&lats.iter().map(|l| f(l)).collect::<Vec<_>>());
    println!(
        "{label} n={} passes={passes} recall{k}={recall:.6} ns_per_{per}={} qps={} p50_us={} p99_us={} {}",
        r.base.n(),
        stat(&|l| l.iter().sum::<f64>() / l.len() as f64 / work),
        stat(&|l| l.len() as f64 * 1e9 / l.iter().sum::<f64>()),
        stat(&|l| quantile(l, 0.5) / 1e3),
        stat(&|l| quantile(l, 0.99) / 1e3),
        counter_fields(&cs, passes as f64 * nq as f64 * work, per),
    );
    recall
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_monotonic_and_p_share_is_a_fraction() {
        let a = Counters::now();
        let x: f32 = (0..2_000_000).map(|i| black_box(i as f32).sqrt()).sum();
        black_box(x);
        let b = Counters::now();
        for (lo, hi) in [(a.cycles, b.cycles), (a.pcycles, b.pcycles)] {
            assert!(hi >= lo, "counters must not go backwards");
        }
        let d = b.since(a);
        assert!(d.cycles > 0, "work must show up in the counters: {d:?}");
        assert!(d.pcycles <= d.cycles && (0.0..=1.0).contains(&d.p_share()));
    }

    // 2-d points; query origin -> squared distances: id0 0, id1 1, id2 4, id3 4, id4 9, id5 10
    fn base() -> Vecs<f32> {
        Vecs { dim: 2, data: vec![0., 0., 1., 0., 2., 0., 0., -2., 3., 0., 3., 1.] }
    }

    #[test]
    fn recall_counts_overlap_ignoring_order() {
        let b = base();
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[2, 1, 0], &[0, 1, 2], 3, l2sq_neon), 1.0);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 4], &[0, 1], 2, l2sq_neon), 0.5);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0], &[0, 1, 2], 3, l2sq_neon), 1.0 / 3.0);
    }

    #[test]
    fn recall_counts_exact_ties_only_and_ids_once() {
        let b = base();
        // id 3 is a different point at exactly the k-th true distance (4)
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 3], &[0, 1, 2], 3, l2sq_neon), 1.0);
        // with truth [0, 1, 2, 4] the k-th distance is 9; id 5 at 10 = kth + 1 is not a hit
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 2, 5], &[0, 1, 2, 4], 4, l2sq_neon), 0.75);
        // found=[1, 1] against truth=[1, 2]
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[1, 1], &[1, 2], 2, l2sq_neon), 0.5);
    }

    #[test]
    fn doubling_ends_at_the_cap_and_query_index_finds_rows() {
        assert_eq!(doubling(1, 20).collect::<Vec<_>>(), [1, 2, 4, 8, 16, 20]);
        assert_eq!(doubling(40, 20).collect::<Vec<_>>(), [20]);
        let qs = synthetic(5, 4, 1);
        assert_eq!((0..5).map(|i| query_index(&qs, qs.row(i))).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn parallel_runs_each_query_once_with_the_single_thread_results() {
        use crate::{exec::vectorized, hnsw::Hnsw, ivf::Ivf, kernels::l2sq_neon, pq::IvfPq};
        use std::sync::OnceLock;
        // Integer data with many exact ties; every index shared by 1, 2, 3 and 8 threads.
        let (base, qs) = (synthetic(2000, 16, 3), synthetic(40, 16, 4));
        let check = |name: &str, search: &(dyn Fn(&[f32]) -> Vec<u32> + Sync)| {
            let want: Vec<Vec<u32>> = (0..qs.n()).map(|q| search(qs.row(q))).collect();
            for t in [1, 2, 3, 8] {
                let got: Vec<OnceLock<Vec<u32>>> = (0..qs.n()).map(|_| OnceLock::new()).collect();
                let ran = parallel(t, qs.n(), None, &|i| got[i].set(search(qs.row(i))).unwrap());
                let got: Vec<Vec<u32>> = got.into_iter().map(|g| g.into_inner().expect("query not run")).collect();
                assert_eq!((ran, &got), (qs.n(), &want), "{name} threads={t}");
            }
        };
        check("flat", &|q| vectorized::search(&base, q, l2sq_neon, 10, 64));
        let ivf = Ivf::build(&base, 20, 2000, 5, 7, l2sq_neon);
        check("ivf", &|q| ivf.search(q, l2sq_neon, 10, 4));
        let pq = IvfPq::build(&base, 20, 4, 2000, 5, 7, l2sq_neon);
        check("ivfpq", &|q| pq.search(&base, q, l2sq_neon, 10, 4, 40));
        let mut g = Hnsw::build(&base, 8, 64, 7, l2sq_neon);
        for prefetch in [false, true] {
            g.prefetch = prefetch;
            check(&format!("hnsw prefetch={prefetch}"), &|q| g.search(&base, q, 10, 40).0);
        }
        assert_eq!(parallel(4, usize::MAX, Some(Instant::now()), &|_| panic!("ran past the deadline")), 0);
    }
}
