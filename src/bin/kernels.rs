//! V-01 microbenchmark: ns per distance and GB/s for each kernel, L1-resident block vs streaming from DRAM.
use nanovec::data::read_fvecs;
use nanovec::kernels::*;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

type Kernel = fn(&[f32], &[f32]) -> f32;
const KERNELS: [(&str, &str, Kernel); 6] = [
    ("l2sq", "scalar", l2sq_scalar), ("l2sq", "auto", l2sq_auto), ("l2sq", "neon", l2sq_neon),
    ("dot", "scalar", dot_scalar), ("dot", "auto", dot_auto), ("dot", "neon", dot_neon),
];
const STREAM_ROWS: usize = 262_144; // 262,144 SIFT rows = 128 MiB, far beyond L2 (16 MiB) and the SLC
const L1_BYTES: usize = 32 * 1024; // fits the 64 KiB E-core L1d as well as the 128 KiB P-core L1d
const L1_FLOATS: usize = 64 << 20; // floats processed per L1 measurement

extern "C" {
    fn pthread_set_qos_class_self_np(qos: u32, relpri: i32) -> i32;
}

/// Runs `f(q, row)` over every d-sized row of `block`, `reps` times; returns seconds.
fn time(f: Kernel, q: &[f32], block: &[f32], d: usize, reps: usize) -> f64 {
    let f = black_box(f);
    let t = Instant::now();
    let mut sink = 0.0f32;
    for _ in 0..reps {
        for row in black_box(block).chunks_exact(d) {
            sink += f(q, row);
        }
    }
    black_box(sink);
    t.elapsed().as_secs_f64()
}

fn main() -> std::io::Result<()> {
    // QOS_CLASS_USER_INTERACTIVE (0x21) asks the scheduler for P-cores.
    let qos = unsafe { pthread_set_qos_class_self_np(0x21, 0) };
    let base = read_fvecs(Path::new("data/sift/sift_base.fvecs"), STREAM_ROWS)?.data;
    println!("qos_user_interactive_rc={qos} stream_mib={} l1_block_kib={}", (base.len() * 4) >> 20, L1_BYTES >> 10);
    for d in [32, 128, 384, 768] {
        let q: Vec<f32> = base[base.len() - d..].to_vec();
        let stream = &base[..base.len() / d * d];
        let l1 = &base[..L1_BYTES / 4 / d * d];
        for (metric, name, f) in KERNELS {
            for (cond, block, reps) in [("l1", l1, L1_FLOATS / l1.len()), ("stream", stream, 2)] {
                time(f, &q, block, d, 1);
                let s = time(f, &q, block, d, reps);
                let dists = (block.len() / d * reps) as f64;
                let bytes = (block.len() * 4 * reps) as f64;
                println!("{metric} {name} d={d} {cond} ns_per_dist={:.3} gb_per_s={:.2}", s * 1e9 / dists, bytes / s / 1e9);
            }
        }
    }
    Ok(())
}
