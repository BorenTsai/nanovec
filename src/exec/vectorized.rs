//! Vectorized (pull, one batch per `next_batch()` call) engine with boxed operators. Notes: src/exec/NOTES.md.
use crate::data::Vecs;
use crate::exec::volcano::{push_topk, Cand};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;

/// Rows `first_id..` as one contiguous block of the base, plus a distance column (empty until computed).
/// `dist` borrows the producing operator's buffer and is valid until its next `next_batch()`.
pub struct Batch<'b, 'a> {
    pub first_id: u32,
    pub rows: &'a [f32],
    pub dist: &'b [f32],
}

pub trait BatchOperator<'a> {
    fn next_batch(&mut self) -> Option<Batch<'_, 'a>>;
}

pub struct Scan<'a> {
    base: &'a Vecs<f32>,
    next: usize,
    batch: usize,
}

impl<'a> BatchOperator<'a> for Scan<'a> {
    fn next_batch(&mut self) -> Option<Batch<'_, 'a>> {
        let (n, d) = (self.base.n(), self.base.dim);
        if self.next == n {
            return None;
        }
        let end = (self.next + self.batch).min(n);
        let b = Batch { first_id: self.next as u32, rows: &self.base.data[self.next * d..end * d], dist: &[] };
        self.next = end;
        Some(b)
    }
}

pub struct Distance<'a> {
    child: Box<dyn BatchOperator<'a> + 'a>,
    query: &'a [f32],
    kernel: Kernel,
    dist: Vec<f32>,
}

impl<'a> BatchOperator<'a> for Distance<'a> {
    fn next_batch(&mut self) -> Option<Batch<'_, 'a>> {
        let (first_id, rows) = self.child.next_batch().map(|b| (b.first_id, b.rows))?;
        self.dist.clear();
        self.dist.extend(rows.chunks_exact(self.query.len()).map(|r| (self.kernel)(self.query, r)));
        Some(Batch { first_id, rows, dist: &self.dist })
    }
}

/// Plan Distance(Scan); the distance buffer holds at most `batch.min(n)` floats.
pub fn flat<'a>(base: &'a Vecs<f32>, query: &'a [f32], kernel: Kernel, batch: usize) -> Box<dyn BatchOperator<'a> + 'a> {
    let scan = Box::new(Scan { base, next: 0, batch });
    Box::new(Distance { child: scan, query, kernel, dist: Vec::with_capacity(batch.min(base.n())) })
}

/// Flat search TopK(Distance(Scan)); TopK is the sink, folding each distance column into a k-heap.
pub fn search(base: &Vecs<f32>, query: &[f32], kernel: Kernel, k: usize, batch: usize) -> Vec<u32> {
    assert!(batch > 0, "batch size must be positive");
    assert_eq!(query.len(), base.dim, "query dimension must match the base");
    // black_box hides the concrete plan from LLVM, so every operator call stays a vtable call.
    let mut plan = std::hint::black_box(flat(base, query, kernel, batch));
    let mut heap = BinaryHeap::with_capacity(k + 1);
    while let Some(b) = plan.next_batch() {
        for (i, &d) in b.dist.iter().enumerate() {
            push_topk(&mut heap, k, Cand(d, b.first_id + i as u32, ()));
        }
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::topk;
    use crate::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar};

    #[test]
    fn flat_matches_brute_force_at_any_batch_size() {
        // 200 integer-valued 5-d points (many exact ties); batch sizes: 1, divisors, a non-divisor, and > n.
        let data: Vec<f32> = (0..200 * 5).map(|i| ((i * 37) % 11) as f32).collect();
        let base = Vecs { dim: 5, data };
        for q in 0..7 {
            let query: Vec<f32> = (0..5).map(|j| ((q * 13 + j * 7) % 11) as f32).collect();
            for kernel in [l2sq_scalar as Kernel, l2sq_auto, l2sq_neon] {
                for batch in [1, 7, 50, 200, 1000] {
                    for k in [1, 10, 200, 500] {
                        assert_eq!(search(&base, &query, kernel, k, batch), topk(&base, &query, k), "batch={batch} k={k}");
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
