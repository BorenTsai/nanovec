//! Distance kernels in three versions: scalar, auto-vectorized, explicit NEON. Notes: src/NOTES.md.
use std::arch::aarch64::*;

/// A distance kernel over rows of T: f32 everywhere, u8 for SQ8 (V-16).
pub type Kernel<T = f32> = fn(&[T], &[T]) -> f32;

/// One in-order accumulator: without fast-math LLVM may not reorder the sum, so it stays scalar.
pub fn l2sq_scalar(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let mut s = 0.0f32;
    for i in 0..a.len() {
        let d = a[i] - b[i];
        s = d.mul_add(d, s);
    }
    s
}

pub fn dot_scalar(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let mut s = 0.0f32;
    for i in 0..a.len() {
        s = a[i].mul_add(b[i], s);
    }
    s
}

const LANES: usize = 16;

/// 16 independent partial sums give LLVM a reordering it is allowed to vectorize (4 x float32x4).
pub fn l2sq_auto(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let mut acc = [0.0f32; LANES];
    let (ca, cb) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
    let (ra, rb) = (ca.remainder(), cb.remainder());
    for (x, y) in ca.zip(cb) {
        for j in 0..LANES {
            let d = x[j] - y[j];
            acc[j] = d.mul_add(d, acc[j]);
        }
    }
    acc.iter().sum::<f32>() + l2sq_scalar(ra, rb)
}

pub fn dot_auto(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let mut acc = [0.0f32; LANES];
    let (ca, cb) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
    let (ra, rb) = (ca.remainder(), cb.remainder());
    for (x, y) in ca.zip(cb) {
        for j in 0..LANES {
            acc[j] = x[j].mul_add(y[j], acc[j]);
        }
    }
    acc.iter().sum::<f32>() + dot_scalar(ra, rb)
}

/// Same shape as the auto version, written with intrinsics: 4 float32x4 accumulators, 4-wide loop, scalar tail.
pub fn l2sq_neon(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let n = a.len();
    let (pa, pb) = (a.as_ptr(), b.as_ptr());
    // SAFETY: NEON is mandatory on aarch64, and every load reads indices < n.
    unsafe {
        let mut acc = [vdupq_n_f32(0.0); 4];
        let mut i = 0;
        while i + 16 <= n {
            for (j, s) in acc.iter_mut().enumerate() {
                let d = vsubq_f32(vld1q_f32(pa.add(i + 4 * j)), vld1q_f32(pb.add(i + 4 * j)));
                *s = vfmaq_f32(*s, d, d);
            }
            i += 16;
        }
        while i + 4 <= n {
            let d = vsubq_f32(vld1q_f32(pa.add(i)), vld1q_f32(pb.add(i)));
            acc[0] = vfmaq_f32(acc[0], d, d);
            i += 4;
        }
        let s = vaddq_f32(vaddq_f32(acc[0], acc[1]), vaddq_f32(acc[2], acc[3]));
        vaddvq_f32(s) + l2sq_scalar(&a[i..], &b[i..])
    }
}

pub fn dot_neon(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let n = a.len();
    let (pa, pb) = (a.as_ptr(), b.as_ptr());
    // SAFETY: NEON is mandatory on aarch64, and every load reads indices < n.
    unsafe {
        let mut acc = [vdupq_n_f32(0.0); 4];
        let mut i = 0;
        while i + 16 <= n {
            for (j, s) in acc.iter_mut().enumerate() {
                *s = vfmaq_f32(*s, vld1q_f32(pa.add(i + 4 * j)), vld1q_f32(pb.add(i + 4 * j)));
            }
            i += 16;
        }
        while i + 4 <= n {
            acc[0] = vfmaq_f32(acc[0], vld1q_f32(pa.add(i)), vld1q_f32(pb.add(i)));
            i += 4;
        }
        let s = vaddq_f32(vaddq_f32(acc[0], acc[1]), vaddq_f32(acc[2], acc[3]));
        vaddvq_f32(s) + dot_scalar(&a[i..], &b[i..])
    }
}

/// Negated dot product as a distance (smaller is nearer): on unit vectors it ranks by angle, like cosine distance.
pub fn neg_dot_neon(a: &[f32], b: &[f32]) -> f32 {
    -dot_neon(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Non-dyadic values (synthetic integers scaled by 0.1) so kernels really round differently.
    fn vec(seed: u64, n: usize) -> Vec<f32> {
        crate::data::synthetic(1, n, seed).data.iter().map(|x| x * 0.1 - 6.3).collect()
    }

    #[test]
    fn all_versions_agree() {
        for d in [1, 3, 7, 8, 23, 32, 100, 128, 384, 768] {
            for seed in 0..20 {
                let (a, b) = (vec(2 * seed, d), vec(2 * seed + 1, d));
                let (l, p) = (l2sq_scalar(&a, &b), dot_scalar(&a, &b));
                // Summation order differs; the error bound grows with d and with the sum of |terms|.
                let tol_l = 1e-5 * l.abs().max(1.0) * (d as f32).sqrt();
                let mag: f32 = a.iter().zip(&b).map(|(x, y)| (x * y).abs()).sum();
                let tol_p = 1e-5 * mag.max(1.0) * (d as f32).sqrt();
                for v in [l2sq_auto(&a, &b), l2sq_neon(&a, &b)] {
                    assert!((v - l).abs() <= tol_l, "l2sq d={d} seed={seed}: {v} vs {l}");
                }
                for v in [dot_auto(&a, &b), dot_neon(&a, &b)] {
                    assert!((v - p).abs() <= tol_p, "dot d={d} seed={seed}: {v} vs {p}");
                }
            }
        }
    }

    #[test]
    fn exact_on_small_integers() {
        // Integer values keep every partial sum exact, so all versions must match bit for bit.
        for d in [1, 3, 7, 8, 23, 32, 100, 128, 384, 768] {
            let a: Vec<f32> = (0..d).map(|i| (i % 7) as f32).collect();
            let b: Vec<f32> = (0..d).map(|i| (i % 5) as f32 - 2.0).collect();
            let l = l2sq_scalar(&a, &b);
            assert_eq!(l, a.iter().zip(&b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>());
            assert_eq!((l2sq_auto(&a, &b), l2sq_neon(&a, &b)), (l, l));
            let p = dot_scalar(&a, &b);
            assert_eq!((dot_auto(&a, &b), dot_neon(&a, &b)), (p, p));
        }
    }
}
