//! V-12/V-13: marker ns over time while T threads stay busy for S seconds, then during rest (a probe every 10 s).
//! Every busy thread prints its own marker ns; p_share is process-wide (all threads) per sample.
use nanovec::bench::{join, kernel_cell, request_p_cores};
use nanovec::kernels::l2sq_scalar;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|s| s.parse().expect("usage: clock <threads> <busy_s> <rest_s>")).collect();
    let (threads, busy, rest) = (a[0] as usize, a[1], a[2]);
    println!("qos_user_interactive_rc={} threads={threads} busy_s={busy} rest_s={rest}", request_p_cores());
    let block: Vec<f32> = (0..8192).map(|i| (i % 97) as f32).collect();
    let probe = |phase: &str, thread: usize, t0: Instant| {
        let (_, ns, cs) = kernel_cell(l2sq_scalar, &block[..768], &block[..768 * 10], 768);
        let ps: Vec<f64> = cs.iter().map(|c| c.p_share()).collect();
        println!("{phase} t={:.1} thread={thread} ns={} p_share={}", t0.elapsed().as_secs_f64(), join(&ns), join(&ps));
    };
    let (t0, stop) = (Instant::now(), AtomicBool::new(false));
    std::thread::scope(|s| {
        for i in 1..threads {
            let (probe, stop) = (&probe, &stop);
            s.spawn(move || {
                request_p_cores();
                while !stop.load(Relaxed) {
                    probe("busy", i, t0);
                }
            });
        }
        while t0.elapsed().as_secs() < busy {
            probe("busy", 0, t0);
        }
        stop.store(true, Relaxed);
    });
    while t0.elapsed().as_secs() < busy + rest {
        std::thread::sleep(Duration::from_secs(10));
        probe("rest", 0, t0);
    }
}
