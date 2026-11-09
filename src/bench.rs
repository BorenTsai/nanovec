/// Fraction of the true top-k ids that appear in the first k found ids.
pub fn recall_at_k(found: &[u32], truth: &[u32], k: usize) -> f64 {
    assert!(k > 0 && found.len() >= k && truth.len() >= k, "need k > 0 results on both sides");
    let truth = &truth[..k];
    let hits = found[..k].iter().filter(|id| truth.contains(id)).count();
    hits as f64 / k as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recall_counts_overlap_ignoring_order() {
        assert_eq!(recall_at_k(&[3, 2, 1], &[1, 2, 3], 3), 1.0);
        assert_eq!(recall_at_k(&[1, 9, 8, 2], &[1, 2, 3, 4], 2), 0.5);
        assert_eq!(recall_at_k(&[7, 8], &[1, 2], 2), 0.0);
        assert_eq!(recall_at_k(&[1, 2, 3], &[1, 5, 2], 1), 1.0);
    }
}
