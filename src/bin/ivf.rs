//! V-07: IVF-Flat on a SIFT rung: a same-process control cell, then for nlist in {√n/4, √n, 4√n} one build
//! and an nprobe sweep (NEON, k = 10). Usage: ivf sift <n_base> <n_queries>
use nanovec::bench::{end, join, marker_ns, run_config, run_config_approx, start};
use nanovec::exec::vectorized;
use nanovec::ivf::Ivf;
use nanovec::kernels::l2sq_neon;
use std::time::Instant;

const K: usize = 10;
const ITERS: usize = 10;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = start(&args, K)?;
    let (n, qs) = (r.base.n(), &r.queries);
    // Control: one list holding every row, against the M1 winner, both in cycles per row/touched vector.
    let one = Ivf::build(&r.base, 1, n.min(64), 1, 7, l2sq_neon);
    run_config("control vectorized neon batch=1024", &r, K, |q| vectorized::search(&r.base, q, l2sq_neon, K, 1024));
    run_config_approx(&format!("control ivf neon nlist=1 nprobe=1 scanned_per_query={n}"), &r, K, (n + 1) as f64, |q| {
        one.search(q, l2sq_neon, K, 1)
    });
    let root = (n as f64).sqrt();
    for nlist in [root / 4.0, root, 4.0 * root].map(|x| x.round() as usize) {
        let sample = (64 * nlist).min(n);
        let before = marker_ns(&r.base.data);
        let t = Instant::now();
        let idx = Ivf::build(&r.base, nlist, sample, ITERS, 7, l2sq_neon);
        let build_s = t.elapsed().as_secs_f64();
        let after = marker_ns(&r.base.data);
        let mut lens: Vec<usize> = (0..nlist).map(|l| idx.list_len(l)).collect();
        lens.sort_unstable();
        println!(
            "build nlist={nlist} sample={sample} iters={ITERS} build_s={build_s:.2} index_bytes={} list_min={} list_median={} list_max={} \
             build_marker_before_ns={} build_marker_after_ns={}",
            idx.bytes(), lens[0], lens[nlist / 2], lens[nlist - 1], join(&before), join(&after)
        );
        for nprobe in [1, 2, 4, 8, 16, 32, 64, 128].into_iter().filter(|&p| p <= nlist) {
            let scanned = (0..qs.n()).map(|q| idx.scanned(qs.row(q), l2sq_neon, nprobe)).sum::<usize>() as f64 / qs.n() as f64;
            let label = format!("ivf neon nlist={nlist} nprobe={nprobe} scanned_per_query={scanned:.1}");
            run_config_approx(&label, &r, K, scanned + nlist as f64, |q| idx.search(q, l2sq_neon, K, nprobe));
        }
    }
    end(&r);
    Ok(())
}
