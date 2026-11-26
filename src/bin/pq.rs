//! V-08: PQ / IVF-PQ on a SIFT rung: same-process controls (flat; PQ with m = d at nlist = 1), then for
//! m ∈ {8, 16, 32} one IVF-PQ build at nlist = √n and an nprobe × re-rank sweep. Usage: pq sift <n_base> <n_queries>
use nanovec::bench::{end, join, marker_ns, run_config_approx, start};
use nanovec::exec::vectorized;
use nanovec::kernels::l2sq_neon;
use nanovec::pq::{IvfPq, KSUB};
use std::time::Instant;

const K: usize = 10;
const ITERS: usize = 10;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = start(&args, K)?;
    let (b, qs, n, d) = (&r.base, &r.queries, r.base.n(), r.base.dim);
    let pq_sample = (64 * KSUB).min(n);
    run_config_approx("control vectorized neon batch=1024", &r, K, n as f64, |q| vectorized::search(b, q, l2sq_neon, K, 1024));
    let mut builds = vec![(1, d)];
    builds.extend([8, 16, 32].map(|m| (((n as f64).sqrt()).round() as usize, m)));
    for (nlist, m) in builds {
        let before = marker_ns(&b.data);
        let t = Instant::now();
        let idx = IvfPq::build(b, nlist, m, pq_sample, ITERS, 7, l2sq_neon);
        let build_s = t.elapsed().as_secs_f64();
        println!(
            "build nlist={nlist} m={m} pq_sample={pq_sample} iters={ITERS} build_s={build_s:.2} index_bytes={} code_bytes={} \
             float_bytes={} build_marker_before_ns={} build_marker_after_ns={}",
            idx.bytes(), idx.codes.len(), n * d * 4, join(&before), join(&marker_ns(&b.data))
        );
        let control = nlist == 1;
        let (nprobes, reranks): (&[usize], &[usize]) =
            if control { (&[1], &[0]) } else { (&[1, 4, 16, 64], &[0, 10, 40, 160, 640]) };
        for &nprobe in nprobes.iter().filter(|&&p| p <= nlist) {
            let scanned_q = |q: usize| idx.ivf.scanned(qs.row(q), l2sq_neon, nprobe);
            let scanned = (0..qs.n()).map(scanned_q).sum::<usize>() as f64 / qs.n() as f64;
            let table = (m * KSUB * nprobe) as f64;
            for &rr in reranks {
                let label = format!(
                    "{}ivfpq neon nlist={nlist} m={m} nprobe={nprobe} rerank={rr} scanned_per_query={scanned:.1} table_entries={table}",
                    if control { "control " } else { "" }
                );
                let touched = scanned + nlist as f64 + table;
                run_config_approx(&label, &r, K, touched, |q| idx.search(b, q, l2sq_neon, K, nprobe, rr));
            }
        }
    }
    end(&r);
    Ok(())
}
