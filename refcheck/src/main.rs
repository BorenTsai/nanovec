//! V-11 reference check: usearch's HNSW on a SIFT rung with M and efConstruction matched to V-09 and V-09's ef sweep;
//! distances are counted through a custom metric. Usage, from nanovec's root: refcheck <n_base> <n_queries>
use nanovec::bench::{load_rung, mean_recall};
use nanovec::hnsw::EF_SWEEP;
use nanovec::kernels::l2sq_neon;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use usearch::{Index, IndexOptions, MetricKind, ScalarKind};

const K: usize = 10;
const EF_CONSTRUCTION: usize = 200;
static DISTS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    let usage = "usage: refcheck <n_base> <n_queries>";
    let arg = |i: usize| std::env::args().nth(i).expect(usage).parse::<usize>().expect(usage);
    let r = load_rung(arg(1), arg(2)).expect("run from nanovec's root (data/sift)");
    let (n, nq, d) = (r.base.n(), r.queries.n(), r.base.dim);
    println!("usearch={} n={n} nq={nq} d={d} k={K}", usearch::version());
    for m in [16, 32] {
        let opts = IndexOptions {
            dimensions: d,
            metric: MetricKind::L2sq,
            quantization: ScalarKind::F32,
            connectivity: m,
            expansion_add: EF_CONSTRUCTION,
            expansion_search: K,
            multi: false,
        };
        let mut idx = Index::new(&opts).unwrap();
        idx.change_metric::<f32>(Box::new(move |a, b| {
            DISTS.fetch_add(1, Relaxed);
            // SAFETY: usearch passes two vectors of the index's dimension d, stored as f32 (quantization F32).
            let (a, b) = unsafe { (std::slice::from_raw_parts(a, d), std::slice::from_raw_parts(b, d)) };
            l2sq_neon(a, b)
        }));
        idx.reserve(n).unwrap();
        for i in 0..n {
            idx.add(i as u64, r.base.row(i)).unwrap();
        }
        let s = idx.stats();
        println!(
            "build m={} ef_construction={} size={} edges={} max_edges={}",
            idx.connectivity(), idx.expansion_add(), idx.size(), s.edges, s.max_edges
        );
        let mut efs = EF_SWEEP.to_vec();
        if n <= 10_000 {
            efs.push(n); // control: ef ≥ n must give recall 1.0 with ≥ n counted distances (each node once on layer 0)
        }
        for ef in efs {
            idx.change_expansion_search(ef);
            DISTS.store(0, Relaxed);
            let recall = mean_recall(&r, K, |q| idx.search(q, K).unwrap().keys.iter().map(|&key| key as u32).collect());
            let dists = DISTS.load(Relaxed) as f64 / nq as f64;
            let control = if ef == n { "control " } else { "" };
            println!("{control}usearch m={m} ef={ef} recall{K}={recall:.6} dists_per_query={dists:.1}");
        }
    }
}
