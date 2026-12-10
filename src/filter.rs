//! Filter primitives (V-20: predicates into selection vectors or bitmaps; exact top-k over the matches), V-21's
//! capped in-filter HNSW search and V-22's attribute indexes. Notes: src/NOTES.md.
use crate::data::{sample_ids, splitmix64, Vecs};
use crate::exec::volcano::{push_topk, Cand};
use crate::hnsw::Hnsw;
use crate::kernels::Kernel;
use std::collections::BinaryHeap;
use std::hint::black_box;

/// A graph distance costs ~8 streamed rows (V-09 ~300 cycles, V-14 36), so n/8 HNSW distances ≈ one flat scan (V-21).
pub const GRAPH_ROW: usize = 8;

/// HNSW in-filter (V-21): V-15's `keep` search, cut at `budget` distances; a cut query gives up and returns no ids (a
/// miss). Returns the ids and the distances.
#[allow(clippy::too_many_arguments)]
pub fn hnsw_in(
    g: &Hnsw, base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, ef: usize, budget: usize,
    keep: impl Fn(u32) -> bool,
) -> (Vec<u32>, usize) {
    let (ids, st) = g.search_rows(base, q, kernel, k, ef, budget, keep);
    (if st.dists >= budget { Vec::new() } else { ids }, st.dists)
}

/// Seeded timestamps, a permutation of 0..n: row `sample_ids(n, n, seed)[t]` gets t, so `ts < m` matches m rows.
pub fn ts_column(n: usize, seed: u64) -> Vec<u32> {
    let mut ts = vec![0u32; n];
    for (t, i) in sample_ids(n, n, seed).into_iter().enumerate() {
        ts[i] = t as u32;
    }
    ts
}

/// `n` seeded categories, uniform over 0..16.
pub fn category_column(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed;
    (0..n).map(|_| (splitmix64(&mut x) >> 60) as u8).collect()
}

/// The `j`-th of `of` equal ranges of 0..n as (start, end), start = ⌈j·n / of⌉; j = 0 is `ts < ⌈n / of⌉`.
pub fn window_range(j: usize, of: usize, n: usize) -> (u32, u32) {
    assert!(j < of, "need j < of");
    let lo = |i: usize| (i * n).div_ceil(of) as u32;
    (lo(j), lo(j + 1))
}

/// Predicate "`ts` is in `window_range(j, of, n)`" as one wrapping compare.
pub fn window(j: usize, of: usize, n: usize) -> impl Fn(u32) -> bool + Copy {
    let (start, end) = window_range(j, of, n);
    let width = end - start;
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

/// Writes the positions of the set bits of `bits` to the front of `out`, ascending, and returns their count (V-22).
pub fn select_bits(bits: &[u64], out: &mut [u32]) -> usize {
    let mut m = 0;
    for (w, &word) in bits.iter().enumerate() {
        let mut x = word;
        while x != 0 {
            out[m] = (64 * w) as u32 + x.trailing_zeros();
            m += 1;
            x &= x - 1;
        }
    }
    m
}

/// V-22: posting lists of a column with `values` values: list v holds the ids of the rows equal to v, ascending.
pub fn posting_lists(col: &[u8], values: usize) -> Vec<Vec<u32>> {
    let mut lists = vec![Vec::new(); values];
    for (i, &v) in col.iter().enumerate() {
        lists[v as usize].push(i as u32);
    }
    lists
}

/// V-22: one bitmap per value of `col`, laid out as `bitmap_*` write them: bit i of bitmap v is set where col[i] = v.
pub fn value_bitmaps(col: &[u8], values: usize) -> Vec<Vec<u64>> {
    let mut bits = vec![vec![0u64; col.len().div_ceil(64)]; values];
    for (i, &v) in col.iter().enumerate() {
        bits[v as usize][i / 64] |= 1 << (i % 64);
    }
    bits
}

/// V-22: a sorted index on a u32 column: the row ids in key order (ties in id order) and their keys.
#[derive(Clone)]
pub struct Sorted {
    pub keys: Vec<u32>,
    pub ids: Vec<u32>,
}

impl Sorted {
    pub fn build(col: &[u32]) -> Sorted {
        let mut ids: Vec<u32> = (0..col.len() as u32).collect();
        ids.sort_by_key(|&i| col[i as usize]);
        let keys = ids.iter().map(|&i| col[i as usize]).collect();
        Sorted { keys, ids }
    }

    /// The ids of the rows with lo ≤ key < hi, in key order: one run, found by two binary searches.
    pub fn run(&self, lo: u32, hi: u32) -> &[u32] {
        &self.ids[self.keys.partition_point(|&k| k < lo)..self.keys.partition_point(|&k| k < hi)]
    }

    /// `run` as a predicate writes it: copied to the front of `out` and sorted by id; returns the count.
    pub fn select(&self, lo: u32, hi: u32, out: &mut [u32]) -> usize {
        let run = self.run(lo, hi);
        out[..run.len()].copy_from_slice(run);
        out[..run.len()].sort_unstable();
        run.len()
    }

    /// Adds row `id` with key `k` after the rows with an equal key, shifting the tail of both arrays.
    pub fn insert(&mut self, k: u32, id: u32) {
        let p = self.keys.partition_point(|&x| x <= k);
        self.keys.insert(p, k);
        self.ids.insert(p, id);
    }
}

/// `base` copied in `key` order (ties keep id order), as IVF-Flat copies lists; returns rows, ids and keys in that order.
pub fn cluster_by(base: &Vecs<f32>, key: &[u32]) -> (Vecs<f32>, Vec<u32>, Vec<u32>) {
    assert_eq!(key.len(), base.n(), "one key per row");
    let Sorted { keys, ids } = Sorted::build(key);
    let data = ids.iter().flat_map(|&i| base.row(i as usize)).copied().collect();
    (Vecs { dim: base.dim, data }, ids, keys)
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

/// Control for `scan_bitmap`: `scan_selvec` that also loads the first value of every row skipped before a match,
/// as a mispredicted bit test's wrong path may.
pub fn scan_selvec_touching(base: &Vecs<f32>, ids: &[u32], sel: &[u32], q: &[f32], f: Kernel, k: usize) -> Vec<u32> {
    let (mut heap, mut next) = (BinaryHeap::with_capacity(k + 1), 0);
    for &p in sel {
        let p = p as usize;
        for s in next..p {
            black_box(base.data[s * base.dim]);
        }
        next = p + 1;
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

    /// The window holding `t`, by plain arithmetic: ⌊t · of / n⌋.
    fn window_of(t: u32, of: usize, n: usize) -> usize {
        t as usize * of / n
    }

    #[test]
    fn ts_is_a_permutation_and_windows_split_it_exactly() {
        for n in [1037, 3000] {
            let ts = ts_column(n, 5);
            let mut sorted = ts.clone();
            sorted.sort_unstable();
            assert!(sorted.iter().enumerate().all(|(i, &t)| t as usize == i), "a permutation of 0..n");
            assert_ne!(ts, sorted, "shuffled");
            for of in [1, 2, 3, 10, 100, 1000] {
                let mut size = vec![0usize; of];
                for &t in &ts {
                    let hits: Vec<usize> = (0..of).filter(|&j| window(j, of, n)(t)).collect();
                    assert_eq!(hits, vec![window_of(t, of, n)], "t={t} of={of} n={n}");
                    size[hits[0]] += 1;
                }
                // Equal ranges: n / of rows each when of divides n, else n / of or one more.
                let exact = n % of == 0;
                assert!(size.iter().all(|&s| s == n / of || (!exact && s == n / of + 1)), "of={of} n={n}");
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
                check(&ts, window(j, of, n));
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
            let (cb, cids, cts) = cluster_by(&base, &ts);
            assert!(cids.iter().zip(&cts).all(|(&i, &t)| ts[i as usize] == t) && cts.is_sorted());
            assert!(cids.windows(2).all(|w| (ts[w[0] as usize], w[0]) < (ts[w[1] as usize], w[1])));
            assert!((0..n).all(|p| cb.row(p) == base.row(cids[p] as usize)));
            for of in [2, 10, 100, 1000] {
                for j in [0, of / 3, of - 1] {
                    let q = synthetic(1, dim, 7 + j as u64).data;
                    let matching: Vec<u32> = (0..n as u32).filter(|&i| window_of(ts[i as usize], of, n) == j).collect();
                    let want = topk_among(&base, &matching, &q, k);
                    for (contiguous, b, ids, col) in [(true, &cb, &cids, &cts), (false, &base, &id0, &ts)] {
                        let (mut sel, mut bits) = (vec![0u32; n], vec![0u64; n.div_ceil(64)]);
                        let m = select_branchless(col, window(j, of, n), &mut sel);
                        bitmap_branchless(col, window(j, of, n), &mut bits);
                        if contiguous {
                            assert!(sel[..m].windows(2).all(|w| w[1] == w[0] + 1), "a window is one block");
                        }
                        let at = format!("dim={dim} of={of} j={j} contiguous={contiguous}");
                        assert_eq!(scan_selvec(b, ids, &sel[..m], &q, l2sq_neon, k), want, "{at}");
                        assert_eq!(scan_selvec_touching(b, ids, &sel[..m], &q, l2sq_neon, k), want, "{at}");
                        assert_eq!(scan_bitmap(b, ids, &bits, &q, l2sq_neon, k), want, "{at}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_index_selects_exactly_the_predicate_matches_in_id_order() {
        let n = 64 * 30 + 21; // a partial last word
        let (cat, ts) = (category_column(n, 2), ts_column(n, 1));
        let (mut want, mut out) = (vec![0u32; n], vec![u32::MAX; n]);
        let (lists, bits) = (posting_lists(&cat, 16), value_bitmaps(&cat, 16));
        for v in 0..16u8 {
            let m = select_branchless(&cat, |c| c == v, &mut want);
            assert_eq!(lists[v as usize], want[..m], "posting v={v}");
            out.fill(u32::MAX);
            assert_eq!(select_bits(&bits[v as usize], &mut out), m, "bitmap v={v}");
            assert_eq!(out[..m], want[..m], "bitmap v={v}");
        }
        // Ranges over a permutation (ts) and over a column with ties (the categories as u32 keys).
        let cat32: Vec<u32> = cat.iter().map(|&c| c as u32).collect();
        let (by_ts, by_cat) = (Sorted::build(&ts), Sorted::build(&cat32));
        for of in [1, 2, 10, 100, 1000] {
            for j in [0, of / 2, of - 1] {
                let (lo, hi) = window_range(j, of, n);
                let m = select_branchless(&ts, window(j, of, n), &mut want);
                assert_eq!(hi - lo, m as u32, "of={of} j={j}");
                out.fill(u32::MAX);
                assert_eq!(by_ts.select(lo, hi, &mut out), m, "of={of} j={j}");
                assert_eq!(out[..m], want[..m], "of={of} j={j}");
            }
        }
        for (lo, hi) in [(3, 4), (0, 16), (5, 9), (7, 7)] {
            let m = select_branchless(&cat32, |c| lo <= c && c < hi, &mut want);
            assert!(hi - lo != 1 || by_cat.run(lo, hi).is_sorted(), "ties keep id order");
            assert_eq!(by_cat.select(lo, hi, &mut out), m);
            assert_eq!(out[..m], want[..m], "lo={lo} hi={hi}");
        }
    }

    #[test]
    fn sorted_inserts_equal_a_build_and_runs_scan_like_selection_vectors() {
        // Keys with ties: the second half inserted in id order lands where a stable build puts it.
        let n = 2000;
        let key: Vec<u32> = category_column(n, 3).iter().map(|&c| c as u32 * 7).collect();
        let mut s = Sorted::build(&key[..n / 2]);
        (n / 2..n).for_each(|i| s.insert(key[i], i as u32));
        let whole = Sorted::build(&key);
        assert!(s.keys == whole.keys && s.ids == whole.ids);
        // A run is in key order, not id order; the top-k by (distance, id) does not depend on the order.
        let (ts, id0) = (ts_column(n, 4), (0..n as u32).collect::<Vec<u32>>());
        let by_ts = Sorted::build(&ts);
        for dim in [1, 16] {
            let base = synthetic(n, dim, 3);
            for of in [2, 10, 100] {
                let (lo, hi) = window_range(1, of, n);
                let (run, q) = (by_ts.run(lo, hi), synthetic(1, dim, 9).data);
                assert!(!run.is_sorted(), "of={of}: a run in id order would not test the order");
                let matching: Vec<u32> = (0..n as u32).filter(|&i| window(1, of, n)(ts[i as usize])).collect();
                assert_eq!(scan_selvec(&base, &id0, run, &q, l2sq_neon, 10), topk_among(&base, &matching, &q, 10));
            }
        }
    }
}
