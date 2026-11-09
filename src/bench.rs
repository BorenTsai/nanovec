/// Tie-aware recall@k: distinct ids among the first k `(id, distance)` results whose
/// distance is within the k-th true distance, divided by k (ann-benchmarks style).
pub fn recall_at_k(found: &[(u32, f32)], kth_true: f32, k: usize) -> f64 {
    assert!(k > 0, "k must be positive");
    // Relative slack for float rounding when the two distances come from different code paths.
    let limit = kth_true + kth_true.abs() * 1e-5;
    let mut hits: Vec<u32> = found.iter().take(k).filter(|r| r.1 <= limit).map(|r| r.0).collect();
    hits.sort_unstable();
    hits.dedup();
    hits.len() as f64 / k as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recall_counts_results_within_kth_true_distance() {
        // truth: ids 1, 2, 3 at distances 1, 4, 9
        assert_eq!(recall_at_k(&[(3, 9.0), (2, 4.0), (1, 1.0)], 9.0, 3), 1.0);
        assert_eq!(recall_at_k(&[(1, 1.0), (9, 50.0)], 4.0, 2), 0.5);
        assert_eq!(recall_at_k(&[(7, 60.0), (8, 70.0)], 4.0, 2), 0.0);
        assert_eq!(recall_at_k(&[(1, 1.0)], 9.0, 3), 1.0 / 3.0);
    }

    #[test]
    fn recall_accepts_ties_and_ignores_repeated_ids() {
        // id 5 is a different point at the same distance as true top-1 id 1
        assert_eq!(recall_at_k(&[(5, 1.0)], 1.0, 1), 1.0);
        // found=[1,1] against truth=[1,2] (distances 0, 1)
        assert_eq!(recall_at_k(&[(1, 0.0), (1, 0.0)], 1.0, 2), 0.5);
    }
}
