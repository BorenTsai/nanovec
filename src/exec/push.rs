//! Push engine: the scan drives, each operator pushes a chunk (V-03's `Batch`) into its consumer. Notes: src/exec/NOTES.md.
use crate::data::Vecs;
use crate::exec::vectorized::Batch;
use crate::exec::volcano::{push_topk, Cand};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;

pub trait Consumer<'a> {
    fn push(&mut self, chunk: &Batch<'_, 'a>);
    /// End of input: returns the ids the pipeline produced.
    fn finish(&mut self) -> Vec<u32>;
}

pub struct Distance<'a> {
    next: Box<dyn Consumer<'a> + 'a>,
    query: &'a [f32],
    kernel: Kernel,
    dist: Vec<f32>,
}

impl<'a> Consumer<'a> for Distance<'a> {
    fn push(&mut self, chunk: &Batch<'_, 'a>) {
        self.dist.clear();
        self.dist.extend(chunk.rows.chunks_exact(self.query.len()).map(|r| (self.kernel)(self.query, r)));
        self.next.push(&Batch { first_id: chunk.first_id, rows: chunk.rows, dist: &self.dist });
    }
    fn finish(&mut self) -> Vec<u32> {
        self.next.finish()
    }
}

pub struct TopK {
    k: usize,
    heap: BinaryHeap<Cand<()>>,
}

impl<'a> Consumer<'a> for TopK {
    fn push(&mut self, chunk: &Batch<'_, 'a>) {
        for (i, &d) in chunk.dist.iter().enumerate() {
            push_topk(&mut self.heap, self.k, Cand(d, chunk.first_id + i as u32, ()));
        }
    }
    fn finish(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.heap).into_sorted_vec().into_iter().map(|c| c.1).collect()
    }
}

/// Pipeline Distance → TopK for chunks of up to `chunk` rows out of `n`.
pub fn flat<'a>(query: &'a [f32], kernel: Kernel, k: usize, chunk: usize, n: usize) -> Box<dyn Consumer<'a> + 'a> {
    let topk = Box::new(TopK { k, heap: BinaryHeap::with_capacity(k + 1) });
    Box::new(Distance { next: topk, query, kernel, dist: Vec::with_capacity(chunk.min(n)) })
}

/// Flat search: the scan pushes `chunk` rows at a time into Distance → TopK; chunk 1 is tuple-at-a-time push.
pub fn search(base: &Vecs<f32>, query: &[f32], kernel: Kernel, k: usize, chunk: usize) -> Vec<u32> {
    assert!(chunk > 0, "chunk size must be positive");
    assert_eq!(query.len(), base.dim, "query dimension must match the base");
    let (n, d) = (base.n(), base.dim);
    // black_box hides the concrete pipeline from LLVM, so every consumer call stays a vtable call.
    let mut root = std::hint::black_box(flat(query, kernel, k, chunk, n));
    for start in (0..n).step_by(chunk) {
        let end = (start + chunk).min(n);
        root.push(&Batch { first_id: start as u32, rows: &base.data[start * d..end * d], dist: &[] });
    }
    root.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::topk;
    use crate::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar};

    #[test]
    fn flat_matches_brute_force_at_any_chunk_size() {
        // Same data as the volcano/vectorized tests; chunks: 1, a non-divisor of 200, a divisor, n, and > n.
        let data: Vec<f32> = (0..200 * 5).map(|i| ((i * 37) % 11) as f32).collect();
        let base = Vecs { dim: 5, data };
        for q in 0..7 {
            let query: Vec<f32> = (0..5).map(|j| ((q * 13 + j * 7) % 11) as f32).collect();
            for kernel in [l2sq_scalar as Kernel, l2sq_auto, l2sq_neon] {
                for chunk in [1, 7, 50, 200, 1000] {
                    for k in [1, 10, 200, 500] {
                        assert_eq!(search(&base, &query, kernel, k, chunk), topk(&base, &query, k), "chunk={chunk} k={k}");
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "query dimension")]
    fn wrong_query_length_panics() {
        let base = Vecs { dim: 4, data: vec![0.0; 40] };
        search(&base, &[0.0; 2], l2sq_auto, 3, 4);
    }
}
