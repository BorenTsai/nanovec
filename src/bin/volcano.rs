//! V-02: Flat search under the volcano engine vs a direct loop, per kernel. Usage: volcano <n_base> <n_queries>
use nanovec::bench::{join, print_marker, quantile, recall_at_k, reps, request_p_cores, time_queries};
use nanovec::data::{read_fvecs, read_ivecs, Vecs};
use nanovec::exec::volcano::{self, push_topk, Cand};
use nanovec::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar, Kernel};
use std::collections::BinaryHeap;
use std::path::Path;

const K: usize = 10;

/// Baseline without operators: the same kernel call and top-k heap in one plain loop.
fn direct(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for i in 0..base.n() {
        push_topk(&mut heap, k, Cand(kernel(q, base.row(i)), i as u32, ()));
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<usize>().expect("usage: volcano <n_base> <n_queries>"));
    let (n, nq) = (args.next().expect("n_base"), args.next().expect("n_queries"));
    let qos = request_p_cores();
    let dir = Path::new("data/sift");
    let base = read_fvecs(&dir.join("sift_base.fvecs"), n)?;
    let queries = read_fvecs(&dir.join("sift_query.fvecs"), nq)?;
    let gt = read_ivecs(&dir.join(format!("gt_{n}.ivecs")), nq)?;
    assert_eq!((base.n(), queries.n(), gt.n()), (n, nq, nq));
    println!("qos_user_interactive_rc={qos} n={n} nq={nq} k={K}");
    print_marker(&base.data, "start");
    type Engine = fn(&Vecs<f32>, &[f32], Kernel, usize) -> Vec<u32>;
    let engines: [(&str, Engine); 2] = [("volcano", volcano::search), ("direct", direct)];
    for (kname, kernel) in [("scalar", l2sq_scalar as Kernel), ("auto", l2sq_auto), ("neon", l2sq_neon)] {
        for (ename, engine) in engines {
            let recall: f64 = (0..nq)
                .map(|q| recall_at_k(&base, queries.row(q), &engine(&base, queries.row(q), kernel, K), gt.row(q), K))
                .sum::<f64>() / nq as f64;
            assert_eq!(recall, 1.0, "{ename} {kname}: Flat search must be exact");
            let (passes, lats) = reps(|p| time_queries(&queries, p, &mut |q| engine(&base, q, kernel, K)));
            let stat = |f: &dyn Fn(&[f64]) -> f64| join(&lats.iter().map(|l| f(l)).collect::<Vec<_>>());
            println!(
                "{ename} {kname} n={n} passes={passes} recall10={recall:.6} ns_per_row={} qps={} p50_us={} p99_us={}",
                stat(&|l| l.iter().sum::<f64>() / l.len() as f64 / n as f64),
                stat(&|l| l.len() as f64 * 1e9 / l.iter().sum::<f64>()),
                stat(&|l| quantile(l, 0.5) / 1e3),
                stat(&|l| quantile(l, 0.99) / 1e3),
            );
        }
    }
    print_marker(&base.data, "end");
    Ok(())
}
