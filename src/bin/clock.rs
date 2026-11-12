//! V-12: marker ns over time while T threads stay busy for S seconds, then during rest (a probe every 10 s).
use nanovec::bench::{join, kernel_cell, request_p_cores};
use nanovec::kernels::l2sq_scalar;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|s| s.parse().expect("usage: clock <threads> <busy_s> <rest_s>")).collect();
    let (threads, busy, rest) = (a[0] as usize, a[1], a[2]);
    println!("qos_user_interactive_rc={} threads={threads} busy_s={busy} rest_s={rest}", request_p_cores());
    let block: Vec<f32> = (0..8192).map(|i| (i % 97) as f32).collect();
    let probe = || kernel_cell(l2sq_scalar, &block[..768], &block[..768 * 10], 768).1;
    let (t0, stop) = (Instant::now(), AtomicBool::new(false));
    std::thread::scope(|s| {
        for _ in 1..threads {
            s.spawn(|| { request_p_cores(); while !stop.load(Relaxed) { probe(); } });
        }
        while t0.elapsed().as_secs() < busy {
            println!("busy t={:.1} ns={}", t0.elapsed().as_secs_f64(), join(&probe()));
        }
        stop.store(true, Relaxed);
    });
    while t0.elapsed().as_secs() < busy + rest {
        std::thread::sleep(Duration::from_secs(10));
        println!("rest t={:.1} ns={}", t0.elapsed().as_secs_f64(), join(&probe()));
    }
}
