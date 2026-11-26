//! Volcano (pull, one row per `next()` call) engine with boxed operators. Notes: src/exec/NOTES.md.
use crate::data::Vecs;
use crate::kernels::Kernel;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// One vector flowing through the plan; borrows the base, so no per-row allocation.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub id: u32,
    pub vec: &'a [f32],
    pub dist: f32,
}

pub trait Operator<'a> {
    fn next(&mut self) -> Option<Row<'a>>;
}

pub struct Scan<'a> {
    base: &'a Vecs<f32>,
    i: usize,
}

impl<'a> Operator<'a> for Scan<'a> {
    fn next(&mut self) -> Option<Row<'a>> {
        if self.i == self.base.n() {
            return None;
        }
        let row = Row { id: self.i as u32, vec: self.base.row(self.i), dist: f32::NAN };
        self.i += 1;
        Some(row)
    }
}

pub struct Distance<'a> {
    child: Box<dyn Operator<'a> + 'a>,
    query: &'a [f32],
    kernel: Kernel,
}

impl<'a> Operator<'a> for Distance<'a> {
    fn next(&mut self) -> Option<Row<'a>> {
        let mut row = self.child.next()?;
        row.dist = (self.kernel)(self.query, row.vec);
        Some(row)
    }
}

/// Candidate ordered by (distance, id) only, so ties break by lower id like the ground truth.
#[derive(Clone, Copy)]
pub struct Cand<T>(pub f32, pub u32, pub T);
impl<T> PartialEq for Cand<T> {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl<T> Eq for Cand<T> {}
impl<T> Ord for Cand<T> {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(self.1.cmp(&o.1))
    }
}
impl<T> PartialOrd for Cand<T> {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Keeps the k smallest candidates in a max-heap.
#[inline]
pub fn push_topk<T>(heap: &mut BinaryHeap<Cand<T>>, k: usize, c: Cand<T>) {
    if heap.len() < k {
        heap.push(c);
    } else if heap.peek().is_some_and(|top| c < *top) {
        heap.pop();
        heap.push(c);
    }
}

/// Blocking operator: drains its child on the first `next()`, then emits the k nearest in order.
pub struct TopK<'a> {
    child: Box<dyn Operator<'a> + 'a>,
    k: usize,
    out: Option<std::vec::IntoIter<Cand<Row<'a>>>>,
}

impl<'a> Operator<'a> for TopK<'a> {
    fn next(&mut self) -> Option<Row<'a>> {
        if self.out.is_none() {
            let mut heap = BinaryHeap::with_capacity(self.k + 1);
            while let Some(r) = self.child.next() {
                push_topk(&mut heap, self.k, Cand(r.dist, r.id, r));
            }
            self.out = Some(heap.into_sorted_vec().into_iter());
        }
        self.out.as_mut()?.next().map(|c| c.2)
    }
}

/// Flat search plan: TopK(Distance(Scan)).
pub fn flat<'a>(base: &'a Vecs<f32>, query: &'a [f32], kernel: Kernel, k: usize) -> Box<dyn Operator<'a> + 'a> {
    let scan = Box::new(Scan { base, i: 0 });
    let dist = Box::new(Distance { child: scan, query, kernel });
    Box::new(TopK { child: dist, k, out: None })
}

/// Runs the flat plan and returns the ids of the k nearest rows.
pub fn search(base: &Vecs<f32>, query: &[f32], kernel: Kernel, k: usize) -> Vec<u32> {
    // black_box hides the concrete plan from LLVM, so every operator call stays a vtable call.
    let mut plan = std::hint::black_box(flat(base, query, kernel, k));
    std::iter::from_fn(|| plan.next()).map(|r| r.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::topk;
    use crate::kernels::{l2sq_auto, l2sq_neon, l2sq_scalar};

    #[test]
    fn flat_matches_brute_force() {
        // 200 deterministic 5-d points with integer coordinates (so many exact ties), 7 queries.
        let data: Vec<f32> = (0..200 * 5).map(|i| ((i * 37) % 11) as f32).collect();
        let base = Vecs { dim: 5, data };
        for q in 0..7 {
            let query: Vec<f32> = (0..5).map(|j| ((q * 13 + j * 7) % 11) as f32).collect();
            for kernel in [l2sq_scalar as Kernel, l2sq_auto, l2sq_neon] {
                for k in [1, 10, 200, 500] {
                    assert_eq!(search(&base, &query, kernel, k), topk(&base, &query, k));
                }
            }
        }
    }
}
