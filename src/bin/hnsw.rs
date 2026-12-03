//! V-09: HNSW on a rung: a same-process flat control, then for M ∈ {8, 16, 32} one build (efConstruction 200)
//! and an ef_search sweep; at 10K also an ef ≥ n control. V-11's `edge` adds ef 1280. Usage: hnsw sift|glove <n> <nq> [edge]
use nanovec::bench::{end, join, marker_ns, run_config_approx, start_any};
use nanovec::exec::vectorized;
use nanovec::hnsw::{Hnsw, EF_SWEEP};
use std::time::Instant;

const K: usize = 10;
const EF_CONSTRUCTION: usize = 200;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let edge = args.get(3).is_some_and(|a| a == "edge");
    let r = start_any(&args, K)?;
    let (b, qs, n) = (&r.base, &r.queries, r.base.n());
    let flat = |q: &[f32]| vectorized::search(b, q, r.kernel, K, 1024);
    run_config_approx("control vectorized neon batch=1024", &r, K, n as f64, flat);
    for m in [8, 16, 32] {
        let before = marker_ns(&b.data);
        let t = Instant::now();
        let g = Hnsw::build(b, m, EF_CONSTRUCTION, 7, r.kernel);
        let build_s = t.elapsed().as_secs_f64();
        println!(
            "build m={m} ef_construction={EF_CONSTRUCTION} build_s={build_s:.2} adjacency_bytes={} layers={} \
             base_bytes={} build_marker_before_ns={} build_marker_after_ns={}",
            g.bytes(), g.layer_count(), b.data.len() * 4, join(&before), join(&marker_ns(&b.data))
        );
        let mut efs = EF_SWEEP.to_vec();
        if edge {
            efs.push(1280);
        }
        if n <= 10_000 {
            efs.push(n); // control: ef ≥ n must give recall 1.0 with ~n distances (each node once on layer 0)
        }
        for ef in efs {
            let (hops, dists) = g.mean_stats(b, qs, K, ef, |_| true);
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
