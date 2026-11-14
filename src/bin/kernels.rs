//! V-01 microbenchmark: ns per distance and GB/s for each kernel, L1-resident block vs streaming from DRAM.
use nanovec::bench::{counter_fields, join, kernel_cell, print_marker, request_p_cores};
use nanovec::data::read_fvecs;
use nanovec::kernels::*;
use std::path::Path;

const KERNELS: [(&str, &str, Kernel); 6] = [
    ("l2sq", "scalar", l2sq_scalar), ("l2sq", "auto", l2sq_auto), ("l2sq", "neon", l2sq_neon),
    ("dot", "scalar", dot_scalar), ("dot", "auto", dot_auto), ("dot", "neon", dot_neon),
];
const STREAM_ROWS: usize = 262_144; // 262,144 SIFT rows = 128 MiB, far beyond L2 (16 MiB) and the SLC
const L1_BYTES: usize = 32 * 1024; // fits the 64 KiB E-core L1d as well as the 128 KiB P-core L1d

fn main() -> std::io::Result<()> {
    let qos = request_p_cores();
    let base = read_fvecs(Path::new("data/sift/sift_base.fvecs"), STREAM_ROWS)?.data;
    println!("qos_user_interactive_rc={qos} stream_mib={} l1_block_kib={}", (base.len() * 4) >> 20, L1_BYTES >> 10);
    print_marker(&base, "start");
    for d in [32, 100, 128, 384, 768] {
        let q: Vec<f32> = base[base.len() - d..].to_vec();
        let stream = &base[..base.len() / d * d];
        let l1 = &base[..L1_BYTES / 4 / d * d];
        for (metric, name, f) in KERNELS {
            for (cond, block) in [("l1", l1), ("stream", stream)] {
                let (passes, ns, cs) = kernel_cell(f, &q, block, d);
                let c = counter_fields(&cs, (block.len() / d * passes) as f64, "dist");
                println!("{metric} {name} d={d} {cond} passes={passes} bytes_per_dist={} ns_per_dist={} {c}", 4 * d, join(&ns));
            }
        }
    }
    print_marker(&base, "end");
    Ok(())
}
