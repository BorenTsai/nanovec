//! IVF-Flat: k-means centroids and posting lists stored as reordered contiguous copies of the vectors.
//! Search probes the `nprobe` nearest lists with a batched kernel scan. Notes: src/NOTES.md.
use crate::data::{splitmix64, Vecs};
use crate::exec::volcano::{push_topk, Cand};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;

const BATCH: usize = 1024; // rows per distance-column batch (V-03/V-06 winner)

pub struct Ivf {
    pub centroids: Vecs<f32>,
    /// List l is rows `offsets[l]..offsets[l + 1]` of `data` / `ids`.
    pub offsets: Vec<usize>,
    pub data: Vec<f32>,
    pub ids: Vec<u32>,
}

/// Index of the nearest row of `cs` to `v` (lowest index on ties).
fn nearest(cs: &Vecs<f32>, v: &[f32], kernel: Kernel) -> usize {
    let mut best = (f32::INFINITY, 0);
    for c in 0..cs.n() {
        let d = kernel(v, cs.row(c));
        if d < best.0 {
            best = (d, c);
        }
    }
    best.1
}

/// First `s` indices of a seeded shuffle of 0..n (partial Fisher-Yates).
fn sample_ids(n: usize, s: usize, seed: u64) -> Vec<usize> {
    let (mut idx, mut x): (Vec<usize>, u64) = ((0..n).collect(), seed);
    for i in 0..s.min(n) {
        let j = i + (splitmix64(&mut x) % (n - i) as u64) as usize;
        idx.swap(i, j);
    }
    idx.truncate(s.min(n));
    idx
}

/// Lloyd's k-means on `sample`: seeded init from `nlist` sample rows, `iters` rounds; empty clusters keep their centroid.
pub fn kmeans(sample: &Vecs<f32>, nlist: usize, iters: usize, seed: u64, kernel: Kernel) -> Vecs<f32> {
    assert!(nlist > 0 && nlist <= sample.n(), "need 0 < nlist <= sample size");
    let d = sample.dim;
    let init = sample_ids(sample.n(), nlist, seed);
    let mut cs = Vecs { dim: d, data: init.iter().flat_map(|&i| sample.row(i).to_vec()).collect() };
    for _ in 0..iters {
        let (mut sum, mut count) = (vec![0.0f64; nlist * d], vec![0usize; nlist]);
        for i in 0..sample.n() {
            let c = nearest(&cs, sample.row(i), kernel);
            count[c] += 1;
            for (s, &x) in sum[c * d..(c + 1) * d].iter_mut().zip(sample.row(i)) {
                *s += x as f64;
            }
        }
        for c in (0..nlist).filter(|&c| count[c] > 0) {
            for j in 0..d {
                cs.data[c * d + j] = (sum[c * d + j] / count[c] as f64) as f32;
            }
        }
    }
    cs
}

impl Ivf {
    /// Trains on a seeded sample of `sample` base rows, assigns every row, and copies rows list by list.
    pub fn build(base: &Vecs<f32>, nlist: usize, sample: usize, iters: usize, seed: u64, kernel: Kernel) -> Ivf {
        let d = base.dim;
        let rows = sample_ids(base.n(), sample, seed);
        let train = Vecs { dim: d, data: rows.iter().flat_map(|&i| base.row(i).to_vec()).collect() };
        let centroids = kmeans(&train, nlist, iters, seed ^ 1, kernel);
        let assign: Vec<usize> = (0..base.n()).map(|i| nearest(&centroids, base.row(i), kernel)).collect();
        let mut offsets = vec![0usize; nlist + 1];
        for &c in &assign {
            offsets[c + 1] += 1;
        }
        for c in 0..nlist {
            offsets[c + 1] += offsets[c];
        }
        // Stable counting sort: ids stay ascending within each list.
        let (mut next, mut data, mut ids) = (offsets.clone(), vec![0.0f32; base.data.len()], vec![0u32; base.n()]);
        for (i, &c) in assign.iter().enumerate() {
            let p = next[c];
            next[c] += 1;
            data[p * d..(p + 1) * d].copy_from_slice(base.row(i));
            ids[p] = i as u32;
        }
        Ivf { centroids, offsets, data, ids }
    }

    pub fn list_len(&self, l: usize) -> usize {
        self.offsets[l + 1] - self.offsets[l]
    }

    pub fn bytes(&self) -> usize {
        4 * (self.centroids.data.len() + self.data.len() + self.ids.len()) + 8 * self.offsets.len()
    }

    /// The `nprobe` lists whose centroids are nearest to `q`, ordered by (distance, list).
    pub fn probes(&self, q: &[f32], kernel: Kernel, nprobe: usize) -> Vec<usize> {
        let mut cd: Vec<(f32, usize)> = (0..self.centroids.n()).map(|c| (kernel(q, self.centroids.row(c)), c)).collect();
        let p = nprobe.min(cd.len());
        let cmp = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if p < cd.len() {
            cd.select_nth_unstable_by(p, cmp);
        }
        cd.truncate(p);
        cd.sort_unstable_by(cmp);
        cd.into_iter().map(|(_, c)| c).collect()
    }

    /// List rows a query scans at `nprobe` (the sum of its probed list lengths).
    pub fn scanned(&self, q: &[f32], kernel: Kernel, nprobe: usize) -> usize {
        self.probes(q, kernel, nprobe).iter().map(|&l| self.list_len(l)).sum()
    }

    /// Top-k ids (ties by lower id) over the `nprobe` nearest lists.
    pub fn search(&self, q: &[f32], kernel: Kernel, k: usize, nprobe: usize) -> Vec<u32> {
        assert_eq!(q.len(), self.centroids.dim, "query dimension must match the index");
        let d = q.len();
        let (mut heap, mut dist) = (BinaryHeap::with_capacity(k + 1), Vec::with_capacity(BATCH));
        for l in self.probes(q, kernel, nprobe) {
            let (lo, hi) = (self.offsets[l], self.offsets[l + 1]);
            for s in (lo..hi).step_by(BATCH) {
                let e = (s + BATCH).min(hi);
                dist.clear();
                dist.extend(self.data[s * d..e * d].chunks_exact(d).map(|r| kernel(q, r)));
                for (i, &x) in dist.iter().enumerate() {
                    push_topk(&mut heap, k, Cand(x, self.ids[s + i], ()));
                }
            }
        }
        heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk};
    use crate::kernels::{l2sq_neon, l2sq_scalar};

    #[test]
    fn all_lists_probed_equals_brute_force() {
        // Integer data with many exact ties; ties must break by original id like data::topk.
        let base = Vecs { dim: 4, data: (0..300 * 4).map(|i| ((i * 37) % 7) as f32).collect() };
        for nlist in [1, 3, 17] {
            let idx = Ivf::build(&base, nlist, 100, 5, 42, l2sq_neon);
            assert_eq!(idx.ids.len(), 300);
            for q in 0..6 {
                let query: Vec<f32> = (0..4).map(|j| ((q * 5 + j * 3) % 7) as f32).collect();
                for k in [1, 10, 300] {
                    assert_eq!(idx.search(&query, l2sq_neon, k, nlist), topk(&base, &query, k), "nlist={nlist} k={k}");
                    assert_eq!(idx.scanned(&query, l2sq_neon, nlist), 300);
                }
            }
        }
    }

    #[test]
    fn kmeans_recovers_hand_made_clusters() {
        // Four tight blobs (radius <= 4) around far-apart corners; every centroid must land near one corner.
        let corners = [[0.0, 0.0], [1000.0, 0.0], [0.0, 1000.0], [1000.0, 1000.0]];
        let jitter = synthetic(400, 2, 9);
        let data: Vec<f32> = (0..400).flat_map(|i| {
            let c = corners[i % 4];
            [c[0] + jitter.row(i)[0] / 32.0, c[1] + jitter.row(i)[1] / 32.0]
        }).collect();
        let cs = kmeans(&Vecs { dim: 2, data }, 4, 10, 3, l2sq_scalar);
        let mut hit = [false; 4];
        for c in 0..4 {
            let near: Vec<usize> = (0..4).filter(|&k| l2sq_scalar(cs.row(c), &corners[k]) < 25.0).collect();
            assert_eq!(near.len(), 1, "centroid {c} = {:?} is not at a corner", cs.row(c));
            hit[near[0]] = true;
        }
        assert_eq!(hit, [true; 4], "every cluster must get its own centroid");
    }
}
