//! Parallel Flat search: workers run V-04's push pipeline over morsels claimed from an atomic counter,
//! or over a static split; thread-local top-k lists are merged at the end. Notes: src/exec/NOTES.md.
use crate::bench::request_p_cores;
use crate::data::Vecs;
use crate::exec::push;
use crate::exec::vectorized::Batch;
use crate::exec::volcano::{push_topk, Cand};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// One worker: pushes every range it gets, `chunk` rows at a time, into its own push pipeline.
fn worker<I>(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, chunk: usize, ranges: I) -> Vec<u32>
where
    I: Iterator<Item = Range<usize>>,
{
    request_p_cores();
    let d = base.dim;
    let mut pipe = std::hint::black_box(push::flat(q, kernel, k, chunk, base.n()));
    for r in ranges {
        for s in r.clone().step_by(chunk) {
            let e = (s + chunk).min(r.end);
            pipe.push(&Batch { first_id: s as u32, rows: &base.data[s * d..e * d], dist: &[] });
        }
    }
    pipe.finish()
}

/// Checks the arguments, runs `work(t)` for t in 0..threads on scoped threads, and returns their lists.
fn run<F>(base: &Vecs<f32>, q: &[f32], threads: usize, size: usize, work: F) -> Vec<Vec<u32>>
where
    F: Fn(usize) -> Vec<u32> + Sync,
{
    assert!(threads > 0 && size > 0, "threads and morsel/chunk size must be positive");
    assert_eq!(q.len(), base.dim, "query dimension must match the base");
    let work = &work;
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads).map(|t| sc.spawn(move || work(t))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Merges per-thread top-k lists by (distance, id).
/// Re-computing ≤ T·k distances is cheaper than carrying them through `finish`.
fn merge(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, lists: Vec<Vec<u32>>) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for id in lists.into_iter().flatten() {
        push_topk(&mut heap, k, Cand(kernel(q, base.row(id as usize)), id, ()));
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

/// Morsel-driven: `threads` workers claim `morsel`-row ranges from a shared counter until the base is done.
pub fn search_morsel(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, threads: usize, morsel: usize) -> Vec<u32> {
    let (n, next) = (base.n(), AtomicUsize::new(0));
    let claim = || {
        let s = next.fetch_add(morsel, Relaxed);
        (s < n).then(|| s..(s + morsel).min(n))
    };
    let lists = run(base, q, threads, morsel, |_| worker(base, q, kernel, k, morsel, std::iter::from_fn(claim)));
    merge(base, q, kernel, k, lists)
}

/// Static split baseline: worker t gets rows n*t/T..n*(t+1)/T, pushed in `chunk`-row pieces like a morsel.
pub fn search_static(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, threads: usize, chunk: usize) -> Vec<u32> {
    let n = base.n();
    let range = |t: usize| n * t / threads..n * (t + 1) / threads;
    let lists = run(base, q, threads, chunk, |t| worker(base, q, kernel, k, chunk, std::iter::once(range(t))));
    merge(base, q, kernel, k, lists)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::topk;
    use crate::kernels::{l2sq_auto, l2sq_neon};

    #[test]
    fn parallel_matches_brute_force_with_ties() {
        // Integer-valued points with many exact ties, so the merge must keep (distance, id) order.
        let data: Vec<f32> = (0..200 * 5).map(|i| ((i * 37) % 11) as f32).collect();
        let base = Vecs { dim: 5, data };
        for q in 0..5 {
            let query: Vec<f32> = (0..5).map(|j| ((q * 13 + j * 7) % 11) as f32).collect();
            for kernel in [l2sq_auto as Kernel, l2sq_neon] {
                for threads in [1, 2, 3, 8] {
                    for size in [1, 7, 64, 1000] {
                        for k in [1, 10, 200, 500] {
                            let want = topk(&base, &query, k);
                            let at = format!("threads={threads} size={size} k={k}");
                            assert_eq!(search_morsel(&base, &query, kernel, k, threads, size), want, "morsel {at}");
                            assert_eq!(search_static(&base, &query, kernel, k, threads, size), want, "static {at}");
                        }
                    }
                }
            }
        }
    }
}
