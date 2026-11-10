//! V-02: Flat search under the volcano engine vs a direct loop, per kernel. Usage: volcano <n_base> <n_queries>
use nanovec::bench::{load_rung, print_marker, request_p_cores, run_config};
use nanovec::data::Vecs;
use nanovec::exec::volcano::{self, push_topk, Cand};
use nanovec::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar, Kernel};
use std::collections::BinaryHeap;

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
    let r = load_rung(n, nq)?;
    println!("qos_user_interactive_rc={qos} n={n} nq={nq} k={K}");
    print_marker(&r.base.data, "start");
    type Engine = fn(&Vecs<f32>, &[f32], Kernel, usize) -> Vec<u32>;
    let engines: [(&str, Engine); 2] = [("volcano", volcano::search), ("direct", direct)];
    for (kname, kernel) in [("scalar", l2sq_scalar as Kernel), ("auto", l2sq_auto), ("neon", l2sq_neon)] {
        for (ename, engine) in engines {
            let recall = run_config(&format!("{ename} {kname}"), &r, K, |q| engine(&r.base, q, kernel, K));
            assert_eq!(recall, 1.0, "{ename} {kname}: Flat search must be exact");
        }
    }
    print_marker(&r.base.data, "end");
    Ok(())
}
