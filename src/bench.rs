use crate::data::Vecs;
use crate::kernels::l2sq_auto;

/// Tie-aware recall@k: distinct ids among the first k found whose distance is <= the k-th true
/// distance, divided by k. Both sides use `l2sq_auto` on `base`, so exact `<=` is consistent.
pub fn recall_at_k(base: &Vecs<f32>, query: &[f32], found: &[u32], truth: &[u32], k: usize) -> f64 {
    assert!(k > 0 && truth.len() >= k, "need k > 0 true neighbours");
    let d = |id: u32| l2sq_auto(base.row(id as usize), query);
    let kth = d(truth[k - 1]);
    let mut hits: Vec<u32> = found.iter().take(k).copied().filter(|&id| d(id) <= kth).collect();
    hits.sort_unstable();
    hits.dedup();
    hits.len() as f64 / k as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2-d points; query origin -> squared distances: id0 0, id1 1, id2 4, id3 4, id4 9, id5 10
    fn base() -> Vecs<f32> {
        Vecs { dim: 2, data: vec![0., 0., 1., 0., 2., 0., 0., -2., 3., 0., 3., 1.] }
    }

    #[test]
    fn recall_counts_overlap_ignoring_order() {
        let b = base();
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[2, 1, 0], &[0, 1, 2], 3), 1.0);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 4], &[0, 1], 2), 0.5);
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0], &[0, 1, 2], 3), 1.0 / 3.0);
    }

    #[test]
    fn recall_counts_exact_ties_only_and_ids_once() {
        let b = base();
        // id 3 is a different point at exactly the k-th true distance (4)
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 3], &[0, 1, 2], 3), 1.0);
        // with truth [0, 1, 2, 4] the k-th distance is 9; id 5 at 10 = kth + 1 is not a hit
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[0, 1, 2, 5], &[0, 1, 2, 4], 4), 0.75);
        // found=[1, 1] against truth=[1, 2]
        assert_eq!(recall_at_k(&b, &[0.0, 0.0], &[1, 1], &[1, 2], 2), 0.5);
    }
}
