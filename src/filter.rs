//! V-20: filter primitives: a predicate over one attribute column into a selection vector or a bitmap, and exact
//! top-k scans of only the matching rows through either. Notes: src/NOTES.md.
use crate::data::{splitmix64, Vecs};
use crate::exec::volcano::{push_topk, Cand};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;

/// `n` seeded timestamps, uniform over u32.
pub fn ts_column(n: usize, seed: u64) -> Vec<u32> {
    let mut x = seed;
    (0..n).map(|_| (splitmix64(&mut x) >> 32) as u32).collect()
}

/// `n` seeded categories, uniform over 0..16.
pub fn category_column(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed;
    (0..n).map(|_| (splitmix64(&mut x) >> 60) as u8).collect()
}

/// Predicate "`ts` is in the `j`-th of `of` equal ranges of u32" as one wrapping compare; j = 0 is `ts < 2^32 / of`.
pub fn window(j: usize, of: usize) -> impl Fn(u32) -> bool + Copy {
    assert!(of >= 2 && j < of, "need of >= 2 and j < of");
    let lo = |i: usize| ((i as u64) << 32).div_ceil(of as u64);
    let (start, width) = (lo(j) as u32, (lo(j + 1) - lo(j)) as u32);
    move |t: u32| t.wrapping_sub(start) < width
}

/// Writes the positions i where `keep(col[i])` to the front of `out` and returns their count; a branch per row.
/// The four primitives stay out of line so `scripts/v20-asm.sh` finds each instance; one call per column pass.
#[inline(never)]
pub fn select_branchy<T: Copy>(col: &[T], keep: impl Fn(T) -> bool, out: &mut [u32]) -> usize {
    assert!(out.len() >= col.len(), "one output slot per row");
    let mut m = 0;
    for (i, &v) in col.iter().enumerate() {
        if keep(v) {
            out[m] = i as u32;
            m += 1;
        }
    }
    m
}

/// `select_branchy` without a data-dependent branch: always write the position, advance only on a match.
#[inline(never)]
pub fn select_branchless<T: Copy>(col: &[T], keep: impl Fn(T) -> bool, out: &mut [u32]) -> usize {
    assert!(out.len() >= col.len(), "one output slot per row");
    let mut m = 0;
    for (i, &v) in col.iter().enumerate() {
        out[m] = i as u32;
        m += keep(v) as usize;
    }
    m
}

/// Sets bit i (bit i % 64 of word i / 64) of `bits` where `keep(col[i])`, under a branch per row.
#[inline(never)]
pub fn bitmap_branchy<T: Copy>(col: &[T], keep: impl Fn(T) -> bool, bits: &mut [u64]) {
    assert_eq!(bits.len(), col.len().div_ceil(64), "one word per 64 rows");
    bits.fill(0);
    for (i, &v) in col.iter().enumerate() {
        if keep(v) {
            bits[i / 64] |= 1 << (i % 64);
        }
    }
}

/// `bitmap_branchy` without a branch: each word is built from 64 compares in a register, then stored.
#[inline(never)]
pub fn bitmap_branchless<T: Copy>(col: &[T], keep: impl Fn(T) -> bool, bits: &mut [u64]) {
    assert_eq!(bits.len(), col.len().div_ceil(64), "one word per 64 rows");
    for (word, rows) in bits.iter_mut().zip(col.chunks(64)) {
        *word = rows.iter().enumerate().fold(0, |acc, (j, &v)| acc | ((keep(v) as u64) << j));
    }
}

/// `base` copied in `key` order (ties keep id order) with each position's original id, as IVF-Flat copies lists.
pub fn cluster_by(base: &Vecs<f32>, key: &[u32]) -> (Vecs<f32>, Vec<u32>) {
    let mut ids: Vec<u32> = (0..base.n() as u32).collect();
    ids.sort_by_key(|&i| key[i as usize]);
    let data = ids.iter().flat_map(|&i| base.row(i as usize)).copied().collect();
    (Vecs { dim: base.dim, data }, ids)
}

/// Exact top-k ids among the rows at positions `sel` of `base`, by (distance, id); `ids` maps a position to its id.
pub fn scan_selvec(base: &Vecs<f32>, ids: &[u32], sel: &[u32], q: &[f32], f: Kernel, k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for &p in sel {
        let p = p as usize;
        push_topk(&mut heap, k, Cand(f(q, base.row(p)), ids[p], ()));
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

/// The same top-k, streaming positions 0..n with a bit test per row and scoring only the rows whose bit is set.
pub fn scan_bitmap(base: &Vecs<f32>, ids: &[u32], bits: &[u64], q: &[f32], f: Kernel, k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for p in 0..base.n() {
        if (bits[p / 64] >> (p % 64)) & 1 == 1 {
            push_topk(&mut heap, k, Cand(f(q, base.row(p)), ids[p], ()));
        }
    }
    heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk_among};
    use crate::kernels::l2sq_neon;

    /// The window holding `t`, by plain arithmetic: floor(t · of / 2^32).
    fn window_of(t: u32, of: usize) -> usize {
        ((t as u64 * of as u64) >> 32) as usize
    }

    #[test]
    fn windows_split_u32_into_equal_ranges() {
        let mut x = 5;
        for of in [2, 3, 10, 100, 1000] {
            // Each window's first value and the one before it, the ends of u32, and random values.
            let edges = (1..of).map(|j| ((j as u64) << 32).div_ceil(of as u64) as u32).flat_map(|b| [b - 1, b]);
            let random: Vec<u32> = (0..500).map(|_| (splitmix64(&mut x) >> 32) as u32).collect();
            for t in edges.chain([0, 1, u32::MAX - 1, u32::MAX]).chain(random) {
                let hits: Vec<usize> = (0..of).filter(|&j| window(j, of)(t)).collect();
                assert_eq!(hits, vec![window_of(t, of)], "t={t} of={of}");
            }
        }
    }

    /// All four primitives equal a plain filter; output buffers start dirty, as they are when reused.
    fn check<T: Copy>(col: &[T], keep: impl Fn(T) -> bool + Copy) {
        let want: Vec<u32> = (0..col.len() as u32).filter(|&i| keep(col[i as usize])).collect();
        let mut words = vec![0u64; col.len().div_ceil(64)];
        want.iter().for_each(|&i| words[i as usize / 64] |= 1 << (i % 64));
        let mut out = vec![u32::MAX; col.len()];
        let m = select_branchy(col, keep, &mut out);
        assert_eq!(&out[..m], want);
        let m = select_branchless(col, keep, &mut out);
        assert_eq!(&out[..m], want);
        let mut bits = vec![!0u64; words.len()];
        bitmap_branchy(col, keep, &mut bits);
        assert_eq!(bits, words);
        bits.fill(!0);
        bitmap_branchless(col, keep, &mut bits);
        assert_eq!(bits, words);
    }

    #[test]
    fn predicates_match_a_plain_filter() {
        let n = 64 * 20 + 37; // a partial last word
        let cat = category_column(n, 2);
        assert!(cat.iter().all(|&c| c < 16) && (0..16).all(|c| cat.contains(&c)));
        check(&cat, |c| c == 3);
        let ts = ts_column(n, 1);
        for of in [2, 10, 100] {
            for j in [0, of / 2, of - 1] {
                check(&ts, window(j, of));
            }
        }
    }

    #[test]
    fn every_filtered_scan_equals_brute_force_over_the_matching_rows() {
        let (n, k) = (3000, 10);
        let ts = ts_column(n, 4);
        let id0: Vec<u32> = (0..n as u32).collect();
        // d = 1: ~23 rows per value, so the k-th distance is almost always tied; d = 16: the usual case.
        for dim in [1, 16] {
            let base = synthetic(n, dim, 3);
            let (cb, cids) = cluster_by(&base, &ts);
            let cts: Vec<u32> = cids.iter().map(|&i| ts[i as usize]).collect();
            assert!(cids.windows(2).all(|w| (ts[w[0] as usize], w[0]) < (ts[w[1] as usize], w[1])));
            assert!((0..n).all(|p| cb.row(p) == base.row(cids[p] as usize)));
            for of in [2, 10, 100, 1000] {
                for j in [0, of / 3, of - 1] {
                    let q = synthetic(1, dim, 7 + j as u64).data;
                    let matching: Vec<u32> = (0..n as u32).filter(|&i| window_of(ts[i as usize], of) == j).collect();
                    let want = topk_among(&base, &matching, &q, k);
                    for (contiguous, b, ids, col) in [(true, &cb, &cids, &cts), (false, &base, &id0, &ts)] {
                        let (mut sel, mut bits) = (vec![0u32; n], vec![0u64; n.div_ceil(64)]);
                        let m = select_branchless(col, window(j, of), &mut sel);
                        bitmap_branchless(col, window(j, of), &mut bits);
                        if contiguous {
                            assert!(sel[..m].windows(2).all(|w| w[1] == w[0] + 1), "a window is one block");
                        }
                        let at = format!("dim={dim} of={of} j={j} contiguous={contiguous}");
                        assert_eq!(scan_selvec(b, ids, &sel[..m], &q, l2sq_neon, k), want, "{at}");
                        assert_eq!(scan_bitmap(b, ids, &bits, &q, l2sq_neon, k), want, "{at}");
                    }
                }
            }
        }
    }
}
