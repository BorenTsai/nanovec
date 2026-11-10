//! V-05: morsel-driven vs static-split parallel Flat search, across threads and morsel sizes (NEON kernel).
//! Usage: morsel <n_base> <n_queries>; run under `taskpolicy -c background` to clamp to E-cores.
use nanovec::bench::{load_rung, print_marker, request_p_cores, run_config};
use nanovec::exec::morsel::{search_morsel, search_static};
use nanovec::kernels::l2sq_neon;

const K: usize = 10;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<usize>().expect("usage: morsel <n_base> <n_queries>"));
    let (n, nq) = (args.next().expect("n_base"), args.next().expect("n_queries"));
    let qos = request_p_cores();
    let r = load_rung(n, nq)?;
    println!("qos_user_interactive_rc={qos} n={n} nq={nq} k={K}");
    print_marker(&r.base.data, "start");
    for threads in [1, 2, 4, 8] {
        for m in [1024, 16384] {
            let label = format!("morsel neon threads={threads} morsel={m}");
            assert_eq!(run_config(&label, &r, K, |q| search_morsel(&r.base, q, l2sq_neon, K, threads, m)), 1.0, "{label}");
            let label = format!("static neon threads={threads} chunk={m}");
            assert_eq!(run_config(&label, &r, K, |q| search_static(&r.base, q, l2sq_neon, K, threads, m)), 1.0, "{label}");
        }
    }
    print_marker(&r.base.data, "end");
    Ok(())
}
