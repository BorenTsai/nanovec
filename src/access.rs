//! V-14: score n base rows against one query in three access patterns; each returns the f64 sum of distances.
//! Contiguous and random come one-at-a-time or batched (1024 ids, then a distance column). Notes: src/NOTES.md.
use crate::data::{splitmix64, Vecs};
use crate::kernels::Kernel;

pub const BATCH: usize = 1024;

/// Rows 0..n in order, one kernel call at a time (`batch` = 1) or as distance columns of `batch` rows.
pub fn contiguous(base: &Vecs<f32>, q: &[f32], f: Kernel, batch: usize) -> f64 {
    score(base, q, f, batch, |i| i)
}

/// Rows in the order of `ids` (addresses known in advance); the same loop as `contiguous`, rows from `ids[i]`.
pub fn random(base: &Vecs<f32>, ids: &[usize], q: &[f32], f: Kernel, batch: usize) -> f64 {
    assert_eq!(ids.len(), base.n(), "one id per base row");
    score(base, q, f, batch, |i| ids[i])
}

/// Shared loop: visit i = 0..n, row `row_of(i)`, in distance columns of `batch` rows; returns the f64 sum.
fn score(base: &Vecs<f32>, q: &[f32], f: Kernel, batch: usize, row_of: impl Fn(usize) -> usize) -> f64 {
    let (n, mut dist, mut sum) = (base.n(), Vec::with_capacity(batch), 0.0f64);
    for s in (0..n).step_by(batch) {
        dist.clear();
        dist.extend((s..(s + batch).min(n)).map(|i| f(q, base.row(row_of(i)))));
        sum += dist.iter().map(|&d| d as f64).sum::<f64>();
    }
    sum
}

/// The row visited at `step` after `row` scored `d`: depends on the result, so no overlap is possible.
/// `step` is mixed in so the walk is not a fixed map of `row` alone, which would cycle within ~√n rows.
fn next_row(row: usize, d: f32, step: usize, n: usize) -> usize {
    let mut x = row as u64 ^ (d.to_bits() as u64) << 32 ^ step as u64;
    (splitmix64(&mut x) % n as u64) as usize
}

/// `steps` dependent visits over `base` starting at `start`; returns the f64 sum of distances.
pub fn dependent(base: &Vecs<f32>, q: &[f32], f: Kernel, start: usize, steps: usize) -> f64 {
    let (mut row, mut sum) = (start, 0.0f64);
    for step in 0..steps {
        let d = f(q, base.row(row));
        sum += d as f64;
        row = next_row(row, d, step, base.n());
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{sample_ids, synthetic};
    use crate::kernels::{l2sq_neon, l2sq_scalar};

    #[test]
    fn contiguous_and_random_sum_exactly_the_same() {
        // Integer data: every distance is an exact integer, so the f64 sum is order-independent.
        let base = synthetic(3000, 128, 5);
        let q = synthetic(1, 128, 6).data;
        let perm = sample_ids(3000, 3000, 9);
        let want = contiguous(&base, &q, l2sq_scalar, 1);
        for f in [l2sq_scalar as Kernel, l2sq_neon] {
            for batch in [1, BATCH] {
                assert_eq!(contiguous(&base, &q, f, batch), want);
                assert_eq!(random(&base, &perm, &q, f, batch), want);
            }
        }
    }

    #[test]
    fn dependent_walk_matches_a_plain_reference_loop() {
        let base = synthetic(500, 32, 1);
        let q = synthetic(1, 32, 2).data;
        let (mut row, mut sum, mut seq) = (7usize, 0.0f64, Vec::new());
        for step in 0..1000 {
            seq.push(row);
            let d: f32 = base.row(row).iter().zip(&q).map(|(a, b)| (a - b) * (a - b)).sum();
            sum += d as f64;
            let mut x = row as u64 ^ (d.to_bits() as u64) << 32 ^ step as u64;
            row = (splitmix64(&mut x) % 500) as usize;
        }
        assert_eq!(dependent(&base, &q, l2sq_neon, 7, 1000), sum);
        // 1000 uniform steps over 500 rows visit ~432 distinct rows; a walk that cycles would visit ~30.
        assert!(seq.iter().collect::<std::collections::HashSet<_>>().len() > 300, "the walk must not cycle");
    }
}
