//! SQ8 (V-16): rows as u8 at unit scale (exact on SIFT, whose components are integers 0–255), an integer NEON
//! L2 kernel, and IVF-SQ8 / HNSW-SQ8 on V-07's lists and V-09's graph. Notes: src/NOTES.md.
use crate::data::Vecs;
use crate::exec::volcano::{push_topk, Cand};
use crate::hnsw::{Hnsw, Stats};
use crate::ivf::{Ivf, Tail, BATCH};
use crate::kernels::Kernel;
use std::arch::aarch64::*;
use std::collections::BinaryHeap;

/// Whether unit-scale SQ8 stores `x` exactly: an integer in 0..=255.
fn is_u8(x: f32) -> bool {
    x.fract() == 0.0 && (0.0..=255.0).contains(&x)
}

/// `v` as u8 at unit scale; panics on any component it cannot store exactly.
pub fn to_u8(v: &[f32]) -> Vec<u8> {
    v.iter().map(|&x| if is_u8(x) { x as u8 } else { panic!("SQ8 at unit scale needs integers 0..=255, got {x}") }).collect()
}

/// Squared L2 of u8 rows, summed exactly in u32, as f32 (exact below 2^24: d ≤ 258 at full range). Per 16 B:
/// |a − b| (UABD), squares widened to u16 (UMULL/UMULL2), pair-sums into u32 lanes (UADALP); 4 accumulators.
pub fn l2sq_u8(a: &[u8], b: &[u8]) -> f32 {
    assert_eq!(a.len(), b.len());
    let n = a.len();
    let (pa, pb) = (a.as_ptr(), b.as_ptr());
    // SAFETY: NEON is mandatory on aarch64, and every load reads indices < n.
    unsafe {
        let mut acc = [vdupq_n_u32(0); 4];
        let mut i = 0;
        while i + 32 <= n {
            for (h, s) in acc.chunks_exact_mut(2).enumerate() {
                let d = vabdq_u8(vld1q_u8(pa.add(i + 16 * h)), vld1q_u8(pb.add(i + 16 * h)));
                s[0] = vpadalq_u16(s[0], vmull_u8(vget_low_u8(d), vget_low_u8(d)));
                s[1] = vpadalq_u16(s[1], vmull_high_u8(d, d));
            }
            i += 32;
        }
        let s = vaddq_u32(vaddq_u32(acc[0], acc[1]), vaddq_u32(acc[2], acc[3]));
        let tail: u32 = a[i..].iter().zip(&b[i..]).map(|(&x, &y)| (x.abs_diff(y) as u32).pow(2)).sum();
        (vaddvq_u32(s) + tail) as f32
    }
}

/// IVF-SQ8: V-07's centroids, lists and probe selection, with every list's rows stored as u8 in list order.
pub struct IvfSq8 {
    /// The source IVF's centroids, offsets and ids, without its f32 rows.
    pub ivf: Ivf,
    /// Row p of the list order (`ivf.ids[p]`) is `rows[p·d..(p+1)·d]`.
    pub rows: Vec<u8>,
}

impl IvfSq8 {
    /// `ivf`'s lists with its rows through `to_u8`; `ivf` must hold no inserted rows (V-15 tails).
    pub fn from_ivf(ivf: &Ivf) -> IvfSq8 {
        assert!(ivf.tails.iter().all(|t| t.ids.is_empty()), "IVF-SQ8 copies built rows only");
        let c = &ivf.centroids;
        let lists = Ivf {
            centroids: Vecs { dim: c.dim, data: c.data.clone() },
            offsets: ivf.offsets.clone(),
            data: Vec::new(),
            ids: ivf.ids.clone(),
            tails: (0..c.n()).map(|_| Tail::default()).collect(),
        };
        IvfSq8 { ivf: lists, rows: to_u8(&ivf.data) }
    }

    pub fn bytes(&self) -> usize {
        self.ivf.bytes() + self.rows.len()
    }

    /// Top-k ids (ties by lower id) over the `nprobe` nearest lists: `Ivf::search_with`'s batched scan on u8 rows.
    pub fn search(&self, q: &[f32], kernel: Kernel, k: usize, nprobe: usize) -> Vec<u32> {
        let (q8, d) = (to_u8(q), q.len());
        let (mut heap, mut dist) = (BinaryHeap::with_capacity(k + 1), Vec::with_capacity(BATCH));
        for l in self.ivf.probes(q, kernel, nprobe) {
            let (lo, hi) = (self.ivf.offsets[l], self.ivf.offsets[l + 1]);
            for (rs, is) in self.rows[lo * d..hi * d].chunks(BATCH * d).zip(self.ivf.ids[lo..hi].chunks(BATCH)) {
                dist.clear();
                dist.extend(rs.chunks_exact(d).map(|r| l2sq_u8(&q8, r)));
                for (&x, &id) in dist.iter().zip(is) {
                    push_topk(&mut heap, k, Cand(x, id, ()));
                }
            }
        }
        heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
    }
}

/// V-09's search on graph `g` with u8 rows (`to_u8` of the base `g` was built on): on integer data both kernels
/// are exact, so the walk, ids and work counters equal `g.search`'s.
pub fn hnsw_search(g: &Hnsw, rows: &Vecs<u8>, q: &[f32], k: usize, ef: usize) -> (Vec<u32>, Stats) {
    g.search_rows(rows, &to_u8(q), l2sq_u8, k, ef, |_| true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{read_fvecs, splitmix64, synthetic};
    use crate::kernels::l2sq_neon;
    use std::path::Path;

    #[test]
    fn l2sq_u8_equals_the_f32_distance_exactly_on_sift_rows() {
        // SIFT rows are integers 0..=255, so both kernels are exact (distances < 2^24 at d = 128).
        let (base, qs) = (read_fvecs(Path::new("data/sift/sift_base.fvecs"), 2000), read_fvecs(Path::new("data/sift/sift_query.fvecs"), 50));
        let (base, qs) = (base.expect("needs data/sift (scripts/get-sift.sh)"), qs.expect("needs data/sift"));
        let (b8, q8) = (Vecs { dim: base.dim, data: to_u8(&base.data) }, Vecs { dim: qs.dim, data: to_u8(&qs.data) });
        for q in 0..qs.n() {
            for i in 0..base.n() {
                assert_eq!(l2sq_u8(q8.row(q), b8.row(i)), l2sq_neon(qs.row(q), base.row(i)), "query {q} row {i}");
            }
        }
    }

    #[test]
    fn l2sq_u8_matches_an_integer_reference_at_any_length() {
        // Full-range bytes; lengths around the 32-byte block exercise the scalar tail; 0 vs 255 at the f32 limit.
        let mut x = 5u64;
        for n in [0, 1, 15, 31, 32, 33, 63, 100, 128, 257] {
            for _ in 0..20 {
                let a: Vec<u8> = (0..n).map(|_| splitmix64(&mut x) as u8).collect();
                let b: Vec<u8> = (0..n).map(|_| splitmix64(&mut x) as u8).collect();
                let want: i64 = a.iter().zip(&b).map(|(&p, &q)| (p as i64 - q as i64).pow(2)).sum();
                assert_eq!(l2sq_u8(&a, &b), want as f32, "n={n}");
            }
        }
        assert_eq!(l2sq_u8(&[0; 258], &[255; 258]), (258 * 255 * 255) as f32);
    }

    #[test]
    fn only_integers_0_to_255_convert() {
        assert!([0.0, 1.0, 128.0, 255.0, -0.0].into_iter().all(is_u8));
        assert!(![0.5, 255.5, 256.0, -1.0, f32::NAN, f32::INFINITY].into_iter().any(is_u8));
        assert_eq!(to_u8(&[0.0, 7.0, 255.0]), [0, 7, 255]);
    }

    /// Integer rows (exact as u8); rows 300..600 repeat 0..300, so equal rows tie exactly and break by id.
    /// d = 40 runs the 32-byte block and the tail.
    fn twins() -> Vecs<f32> {
        let rows = synthetic(300, 40, 4);
        Vecs { dim: 40, data: [&rows.data[..], &rows.data[..]].concat() }
    }

    #[test]
    fn ivf_sq8_returns_the_ivf_flat_ids() {
        let base = twins();
        let ivf = Ivf::build(&base, 7, 600, 5, 3, l2sq_neon);
        let sq = IvfSq8::from_ivf(&ivf);
        for qs in 0..5 {
            let q = synthetic(1, 40, 50 + qs).data;
            let top = ivf.search(&q, l2sq_neon, 10, 7);
            assert!(top.iter().any(|&i| i < 300 && top.contains(&(i + 300))), "q={qs}: no tied twins in the top 10");
            for nprobe in [1, 3, 7] {
                for k in [1, 10, 600] {
                    let want = ivf.search(&q, l2sq_neon, k, nprobe);
                    assert_eq!(sq.search(&q, l2sq_neon, k, nprobe), want, "q={qs} nprobe={nprobe} k={k}");
                }
            }
        }
    }

    #[test]
    fn hnsw_sq8_walks_the_same_graph_to_the_same_ids() {
        // Equal hops and distance counts as well as ids: the u8 walk is the f32 walk.
        let base = twins();
        let base8 = Vecs { dim: base.dim, data: to_u8(&base.data) };
        let g = Hnsw::build(&base, 8, 64, 5, l2sq_neon);
        for qs in 0..5 {
            let q = synthetic(1, 40, 50 + qs).data;
            for ef in [10, 40, 600] {
                for k in [1, 10] {
                    let ((want, st), (got, st8)) = (g.search(&base, &q, k, ef), hnsw_search(&g, &base8, &q, k, ef));
                    assert_eq!((got, st8.hops, st8.dists), (want, st.hops, st.dists), "q={qs} ef={ef} k={k}");
                }
            }
        }
    }
}
