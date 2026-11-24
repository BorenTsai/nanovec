//! V-07: IVF-Flat on a SIFT rung: for nlist in {√n/4, √n, 4√n}, build once, then sweep nprobe (NEON, k = 10).
//! Usage: ivf <n_base> <n_queries>
use nanovec::bench::{end, join, marker_ns, run_config_approx, start};
use nanovec::ivf::Ivf;
use nanovec::kernels::l2sq_neon;
use std::time::Instant;

const K: usize = 10;
const ITERS: usize = 10;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::iter::once("sift".to_string()).chain(std::env::args().skip(1)).collect();
    let r = start(&args, K)?;
    let n = r.base.n();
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
            let qs = &r.queries;
            let scanned = (0..qs.n())
                .map(|q| idx.probes(qs.row(q), l2sq_neon, nprobe).iter().map(|&l| idx.list_len(l)).sum::<usize>())
                .sum::<usize>() as f64 / qs.n() as f64;
            let label = format!("ivf neon nlist={nlist} nprobe={nprobe} scanned_per_query={scanned:.1} centroids_per_query={nlist}");
            run_config_approx(&label, &r, K, scanned, |q| idx.search(q, l2sq_neon, K, nprobe).0);
        }
    }
    end(&r);
    Ok(())
}
