//! V-09: HNSW on a SIFT rung: a same-process flat control, then for M ∈ {8, 16, 32} one build (efConstruction 200)
//! and an ef_search sweep; at 10K also an ef ≥ n control. Usage: hnsw sift <n_base> <n_queries>
use nanovec::bench::{end, join, marker_ns, run_config_approx, start};
use nanovec::exec::vectorized;
use nanovec::hnsw::Hnsw;
use nanovec::kernels::l2sq_neon;
use std::time::Instant;

const K: usize = 10;
const EF_CONSTRUCTION: usize = 200;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = start(&args, K)?;
    let (b, qs, n) = (&r.base, &r.queries, r.base.n());
    let flat = |q: &[f32]| vectorized::search(b, q, l2sq_neon, K, 1024);
    run_config_approx("control vectorized neon batch=1024", &r, K, n as f64, flat);
    for m in [8, 16, 32] {
        let before = marker_ns(&b.data);
        let t = Instant::now();
        let g = Hnsw::build(b, m, EF_CONSTRUCTION, 7, l2sq_neon);
        let build_s = t.elapsed().as_secs_f64();
        println!(
            "build m={m} ef_construction={EF_CONSTRUCTION} build_s={build_s:.2} adjacency_bytes={} layers={} \
             base_bytes={} build_marker_before_ns={} build_marker_after_ns={}",
            g.bytes(), g.layer_count(), b.data.len() * 4, join(&before), join(&marker_ns(&b.data))
        );
        let mut efs = vec![10, 20, 40, 80, 160, 320, 640];
        if n <= 10_000 {
            efs.push(n); // control: ef ≥ n must give recall 1.0 with ~n distances (each node once on layer 0)
        }
        for ef in efs {
            let stats = (0..qs.n()).map(|q| g.search(b, qs.row(q), K, ef).1);
            let total = stats.fold((0, 0), |a, s| (a.0 + s.hops, a.1 + s.dists));
            let (hops, dists) = (total.0 as f64 / qs.n() as f64, total.1 as f64 / qs.n() as f64);
            let label = format!(
                "{}hnsw neon m={m} ef={ef} hops_per_query={hops:.1} dists_per_query={dists:.1}",
                if ef == n { "control " } else { "" }
            );
            run_config_approx(&label, &r, K, dists, |q| g.search(b, q, K, ef).0);
        }
    }
    end(&r);
    Ok(())
}
