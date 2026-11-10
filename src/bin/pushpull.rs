//! V-04: pull vs push at matched granularity (rows: volcano vs push chunk 1; batches: vectorized vs push).
//! Usage: pushpull <n_base> <n_queries>
use nanovec::bench::{load_rung, print_marker, request_p_cores, run_config};
use nanovec::exec::{push, vectorized, volcano};
use nanovec::kernels::{l2sq_auto, l2sq_neon, Kernel};

const K: usize = 10;
const CHUNKS: [usize; 4] = [1, 16, 1024, 16384];

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<usize>().expect("usage: pushpull <n_base> <n_queries>"));
    let (n, nq) = (args.next().expect("n_base"), args.next().expect("n_queries"));
    let qos = request_p_cores();
    let r = load_rung(n, nq)?;
    println!("qos_user_interactive_rc={qos} n={n} nq={nq} k={K}");
    print_marker(&r.base.data, "start");
    for (kname, kernel) in [("auto", l2sq_auto as Kernel), ("neon", l2sq_neon)] {
        let check = |label: String, recall: f64| assert_eq!(recall, 1.0, "{label}: Flat search must be exact");
        let label = format!("pull-volcano {kname} chunk=row");
        check(label.clone(), run_config(&label, &r, K, |q| volcano::search(&r.base, q, kernel, K)));
        for c in CHUNKS {
            let label = format!("pull-vectorized {kname} chunk={c}");
            check(label.clone(), run_config(&label, &r, K, |q| vectorized::search(&r.base, q, kernel, K, c)));
            let label = format!("push {kname} chunk={c}");
            check(label.clone(), run_config(&label, &r, K, |q| push::search(&r.base, q, kernel, K, c)));
        }
    }
    print_marker(&r.base.data, "end");
    Ok(())
}
