//! Timing binary for V-02..V-05: each group runs its engines in one process so configs pair up.
//! Usage: engines <v02|v03|v04|v05|v06> <sift|syn> <n_base> <n_queries> [dim]; prefix `taskpolicy -c background` for E-cores.
use nanovec::bench::{end, run_config, start};
use nanovec::data::Vecs;
use nanovec::exec::morsel::{search_morsel, search_static};
use nanovec::exec::volcano::{push_topk, Cand};
use nanovec::exec::{push, vectorized, volcano};
use nanovec::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar, Kernel};
use std::collections::BinaryHeap;

const K: usize = 10;
const SCALAR: (&str, Kernel) = ("scalar", l2sq_scalar);
const AUTO: (&str, Kernel) = ("auto", l2sq_auto);
const NEON: (&str, Kernel) = ("neon", l2sq_neon);
const KERNELS: [(&str, Kernel); 3] = [SCALAR, AUTO, NEON];
const BATCHES: [usize; 7] = [1, 16, 256, 1024, 4096, 16384, 65536];

/// V-02 baseline without operators: the same kernel call and top-k heap in one plain loop.
fn direct(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for i in 0..base.n() {
        push_topk(&mut heap, k, Cand(kernel(q, base.row(i)), i as u32, ()));
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let group = args.first().expect("usage: engines <group> <sift|syn> <n_base> <n_queries> [dim]").clone();
    let r = start(&args[1..], K)?;
    let b = &r.base;
    match group.as_str() {
        "v02" => {
            for (kn, kernel) in KERNELS {
                run_config(&format!("volcano {kn}"), &r, K, |q| volcano::search(b, q, kernel, K));
                run_config(&format!("direct {kn}"), &r, K, |q| direct(b, q, kernel, K));
            }
        }
        "v03" => {
            // Scalar only at batch 1 and 1024: its arithmetic hides the model effect, and a full sweep is slow at 1M.
            for (kn, kernel) in KERNELS {
                run_config(&format!("volcano {kn} batch=row"), &r, K, |q| volcano::search(b, q, kernel, K));
                for &bs in if kn == "scalar" { &[1, 1024][..] } else { &BATCHES[..] } {
                    run_config(&format!("vectorized {kn} batch={bs}"), &r, K, |q| vectorized::search(b, q, kernel, K, bs));
                }
            }
        }
        "v04" => {
            for (kn, kernel) in [AUTO, NEON] {
                run_config(&format!("pull-volcano {kn} chunk=row"), &r, K, |q| volcano::search(b, q, kernel, K));
                for c in [1, 16, 1024, 16384] {
                    run_config(&format!("pull-vectorized {kn} chunk={c}"), &r, K, |q| vectorized::search(b, q, kernel, K, c));
                    run_config(&format!("push {kn} chunk={c}"), &r, K, |q| push::search(b, q, kernel, K, c));
                }
            }
        }
        "v05" => {
            for t in [1, 2, 4, 8] {
                for m in [1024, 16384] {
                    run_config(&format!("morsel neon threads={t} morsel={m}"), &r, K, |q| search_morsel(b, q, l2sq_neon, K, t, m));
                    run_config(&format!("static neon threads={t} chunk={m}"), &r, K, |q| search_static(b, q, l2sq_neon, K, t, m));
                }
            }
        }
        "v06" => {
            // Batch/chunk 1024: flat from 256 up (V-03/V-04). Morsels 1024 at 4 and 8 threads: P-only vs P+E (V-05).
            // Labels carry the dataset, so SIFT d=128 rows can't be mistaken for the synthetic d=128 control.
            let at = format!("set={} d={}", args[1], b.dim);
            for (kn, kernel) in [SCALAR, NEON] {
                run_config(&format!("volcano {kn} {at}"), &r, K, |q| volcano::search(b, q, kernel, K));
                run_config(&format!("vectorized {kn} {at}"), &r, K, |q| vectorized::search(b, q, kernel, K, 1024));
                run_config(&format!("push {kn} {at}"), &r, K, |q| push::search(b, q, kernel, K, 1024));
                for t in [4, 8] {
                    run_config(&format!("morsel{t} {kn} {at}"), &r, K, |q| search_morsel(b, q, kernel, K, t, 1024));
                }
            }
        }
        g => panic!("unknown group {g}"),
    }
    end(&r);
    Ok(())
}
