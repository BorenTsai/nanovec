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
const MIN_SECS: f64 = 0.1; // each timed rep runs at least this long
const REPS: usize = 5; // timed reps per cell, in this process

extern "C" {
    fn pthread_set_qos_class_self_np(qos: u32, relpri: i32) -> i32;
}

/// Runs `f(q, row)` over every d-sized row of `block`, `passes` times; returns seconds.
fn time(f: Kernel, q: &[f32], block: &[f32], d: usize, passes: usize) -> f64 {
    let f = black_box(f);
    let t = Instant::now();
    let mut sink = 0.0f32;
    for _ in 0..passes {
        for row in black_box(block).chunks_exact(d) {
            sink += f(q, row);
        }
    }
    black_box(sink);
    t.elapsed().as_secs_f64()
}

/// Times one cell: doubles passes until a rep takes MIN_SECS (also a warm-up), then REPS reps; ns per distance.
fn cell(f: Kernel, q: &[f32], block: &[f32], d: usize) -> (usize, Vec<f64>) {
    let mut passes = 1;
    while time(f, q, block, d, passes) < MIN_SECS {
        passes *= 2;
    }
    let dists = (block.len() / d * passes) as f64;
    (passes, (0..REPS).map(|_| time(f, q, block, d, passes) * 1e9 / dists).collect())
}

fn join(ns: &[f64]) -> String {
    ns.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(",")
}

/// Clock marker: l2sq_scalar on the d=768 L1 block is one dependent fmadd per element, so it tracks core clock.
fn marker(base: &[f32], when: &str) {
    let d = 768;
    let (_, ns) = cell(l2sq_scalar, &base[base.len() - d..], &base[..L1_BYTES / 4 / d * d], d);
    println!("marker {when} ns_per_dist={}", join(&ns));
}

fn main() -> std::io::Result<()> {
    // QOS_CLASS_USER_INTERACTIVE (0x21) asks the scheduler for P-cores.
    let qos = unsafe { pthread_set_qos_class_self_np(0x21, 0) };
    let base = read_fvecs(Path::new("data/sift/sift_base.fvecs"), STREAM_ROWS)?.data;
    println!("qos_user_interactive_rc={qos} stream_mib={} l1_block_kib={}", (base.len() * 4) >> 20, L1_BYTES >> 10);
    marker(&base, "start");
    for d in [32, 100, 128, 384, 768] {
        let q: Vec<f32> = base[base.len() - d..].to_vec();
        let stream = &base[..base.len() / d * d];
        let l1 = &base[..L1_BYTES / 4 / d * d];
        for (metric, name, f) in KERNELS {
            for (cond, block) in [("l1", l1), ("stream", stream)] {
                let (passes, ns) = cell(f, &q, block, d);
                println!("{metric} {name} d={d} {cond} passes={passes} bytes_per_dist={} ns_per_dist={}", 4 * d, join(&ns));
            }
        }
    }
    marker(&base, "end");
    Ok(())
}
