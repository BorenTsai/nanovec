//! V-03: Flat search under the vectorized engine across batch sizes, with volcano in the same process for pairing.
//! Usage: vectorized <n_base> <n_queries>
use nanovec::bench::{load_rung, print_marker, request_p_cores, run_config};
use nanovec::exec::{vectorized, volcano};
use nanovec::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar, Kernel};

const K: usize = 10;
const BATCHES: [usize; 7] = [1, 16, 256, 1024, 4096, 16384, 65536];

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<usize>().expect("usage: vectorized <n_base> <n_queries>"));
    let (n, nq) = (args.next().expect("n_base"), args.next().expect("n_queries"));
    let qos = request_p_cores();
    let r = load_rung(n, nq)?;
    println!("qos_user_interactive_rc={qos} n={n} nq={nq} k={K}");
    print_marker(&r.base.data, "start");
    // Scalar only at batch 1 and 1024: its arithmetic hides the model effect, and a full sweep is slow at 1M.
    let sweeps: [(&str, Kernel, &[usize]); 3] =
        [("scalar", l2sq_scalar, &[1, 1024]), ("auto", l2sq_auto, &BATCHES), ("neon", l2sq_neon, &BATCHES)];
    for (kname, kernel, batches) in sweeps {
        let recall = run_config(&format!("volcano {kname} batch=row"), &r, K, |q| volcano::search(&r.base, q, kernel, K));
        assert_eq!(recall, 1.0, "volcano {kname}: Flat search must be exact");
        for &b in batches {
            let recall = run_config(&format!("vectorized {kname} batch={b}"), &r, K, |q| vectorized::search(&r.base, q, kernel, K, b));
            assert_eq!(recall, 1.0, "vectorized {kname} batch={b}: Flat search must be exact");
        }
    }
    print_marker(&r.base.data, "end");
    Ok(())
}
