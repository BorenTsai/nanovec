//! V-12: stream an `mb`-MB buffer of d=128 rows with one thread for `secs` seconds, cycling the kernel list
//! every 5 s window; prints effective GHz (cycles/ns), GB/s and P-core share per window. Usage: stream <mb> <secs> <k>[,<k>..]
use nanovec::bench::{request_p_cores, Counters};
use nanovec::data::synthetic;
use nanovec::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar, Kernel};
use std::hint::black_box;
use std::time::{Duration, Instant};

const D: usize = 128;
const WINDOW: Duration = Duration::from_secs(5);

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: stream <mb> <secs> <kernel>[,<kernel>...]";
    let (mb, secs): (f64, u64) = (a[0].parse().expect(usage), a[1].parse().expect(usage));
    let kernels: Vec<(&str, Kernel)> = a[2]
        .split(',')
        .map(|k| -> (&str, Kernel) {
            match k {
                "scalar" => ("scalar", l2sq_scalar),
                "auto" => ("auto", l2sq_auto),
                "neon" => ("neon", l2sq_neon),
                _ => panic!("{usage}"),
            }
        })
        .collect();
    let rows = ((mb * 1e6) as usize / (4 * D)).max(1);
    let (base, q) = (synthetic(rows, D, 1), synthetic(1, D, 2).data);
    println!("qos_user_interactive_rc={} mb={mb} rows={rows} bytes={} secs={secs}", request_p_cores(), rows * D * 4);
    let t0 = Instant::now();
    for w in 0.. {
        if t0.elapsed().as_secs() >= secs {
            break;
        }
        let (name, f) = kernels[w % kernels.len()];
        let (before, start, mut passes) = (Counters::now(), Instant::now(), 0usize);
        while start.elapsed() < WINDOW {
            let mut sink = 0.0f32;
            for row in black_box(&base.data).chunks_exact(D) {
                sink += f(&q, row);
            }
            black_box(sink);
            passes += 1;
        }
        let (c, ns) = (Counters::now().since(before), start.elapsed().as_nanos() as f64);
        let gbs = (passes * rows * D * 4) as f64 / ns;
        println!(
            "t={:.1} kernel={name} passes={passes} ghz={:.3} gb_per_s={gbs:.2} p_share={:.3}",
            t0.elapsed().as_secs_f64(),
            c.cycles as f64 / ns,
            c.p_share()
        );
    }
}
