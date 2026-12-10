//! IVF-Flat: k-means centroids and posting lists stored as reordered contiguous copies of the vectors.
//! Search probes the `nprobe` nearest lists with a batched kernel scan. Notes: src/NOTES.md.
use crate::data::{sample_ids, Vecs};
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
    /// Rows inserted after the build (V-15), appended per list: contiguous within each tail.
    pub tails: Vec<Tail>,
}

#[derive(Default)]
pub struct Tail {
    pub data: Vec<f32>,
    pub ids: Vec<u32>,
}

/// Index of the nearest row of `cs` to `v` (lowest index on ties).
pub(crate) fn nearest(cs: &Vecs<f32>, v: &[f32], kernel: Kernel) -> usize {
    let mut best = (f32::INFINITY, 0);
    for c in 0..cs.n() {
        let d = kernel(v, cs.row(c));
        if d < best.0 {
            best = (d, c);
        }
    }
    best.1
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

/// V-19: `base` reordered so the `held` smallest of `k` k-means clusters (all rows, 10 rounds; ties: lower
/// cluster) come last, each part in original order; returns it with the count of rows before them.
pub fn holdout(base: &Vecs<f32>, k: usize, held: usize, seed: u64, kernel: Kernel) -> (Vecs<f32>, usize) {
    let cs = kmeans(base, k, 10, seed, kernel);
    let c: Vec<usize> = (0..base.n()).map(|i| nearest(&cs, base.row(i), kernel)).collect();
    let mut size = vec![0usize; k];
    c.iter().for_each(|&l| size[l] += 1);
    let mut by_size: Vec<usize> = (0..k).collect();
    by_size.sort_by_key(|&l| size[l]);
    let (b, a): (Vec<usize>, Vec<usize>) = (0..base.n()).partition(|&i| by_size[..held].contains(&c[i]));
    let data = a.iter().chain(&b).flat_map(|&i| base.row(i)).copied().collect();
    (Vecs { dim: base.dim, data }, a.len())
}

impl Ivf {
    /// Trains on a seeded sample of `sample` base rows, assigns every row, and copies rows list by list.
    pub fn build(base: &Vecs<f32>, nlist: usize, sample: usize, iters: usize, seed: u64, kernel: Kernel) -> Ivf {
        let rows = sample_ids(base.n(), sample, seed);
        let train = Vecs { dim: base.dim, data: rows.iter().flat_map(|&i| base.row(i).to_vec()).collect() };
        Ivf::with_centroids(base, kmeans(&train, nlist, iters, seed ^ 1, kernel), kernel)
    }

    /// `build` with given centroids: assigns every row to its nearest one and copies rows list by list.
    pub fn with_centroids(base: &Vecs<f32>, centroids: Vecs<f32>, kernel: Kernel) -> Ivf {
        let (d, nlist) = (base.dim, centroids.n());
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
        let tails = (0..nlist).map(|_| Tail::default()).collect();
        Ivf { centroids, offsets, data, ids, tails }
    }

    /// Rows in list `l`: built rows plus inserted tail rows.
    pub fn list_len(&self, l: usize) -> usize {
        self.offsets[l + 1] - self.offsets[l] + self.tails[l].ids.len()
    }

    /// "min/median/max" rows per list: the skew fixed centroids pick up under inserts (V-15), or category sizes (V-21).
    pub fn skew(&self) -> String {
        let mut lens: Vec<usize> = (0..self.centroids.n()).map(|l| self.list_len(l)).collect();
        lens.sort_unstable();
        format!("{}/{}/{}", lens[0], lens[lens.len() / 2], lens[lens.len() - 1])
    }

    pub fn bytes(&self) -> usize {
        let tails: usize = self.tails.iter().map(|t| t.data.len() + t.ids.len()).sum();
        4 * (self.centroids.data.len() + self.data.len() + self.ids.len() + tails) + 8 * self.offsets.len()
    }

    /// Inserts row `v` as `id` into the list of its nearest (fixed) centroid.
    pub fn insert(&mut self, id: u32, v: &[f32], kernel: Kernel) {
        let l = nearest(&self.centroids, v, kernel);
        self.tails[l].data.extend_from_slice(v);
        self.tails[l].ids.push(id);
    }

    /// The `nprobe` lists whose centroids are nearest to `q`, as (distance, list) ordered by (distance, list).
    pub fn probe_dists(&self, q: &[f32], kernel: Kernel, nprobe: usize) -> Vec<(f32, usize)> {
        let mut cd: Vec<(f32, usize)> = (0..self.centroids.n()).map(|c| (kernel(q, self.centroids.row(c)), c)).collect();
        let p = nprobe.min(cd.len());
        let cmp = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if p < cd.len() {
            cd.select_nth_unstable_by(p, cmp);
        }
        cd.truncate(p);
        cd.sort_unstable_by(cmp);
        cd
    }

    /// The `nprobe` lists whose centroids are nearest to `q`, ordered by (distance, list).
    pub fn probes(&self, q: &[f32], kernel: Kernel, nprobe: usize) -> Vec<usize> {
        self.probe_dists(q, kernel, nprobe).into_iter().map(|(_, c)| c).collect()
    }

    /// List rows a query scans at `nprobe` (the sum of its probed list lengths).
    pub fn scanned(&self, q: &[f32], kernel: Kernel, nprobe: usize) -> usize {
        self.probes(q, kernel, nprobe).iter().map(|&l| self.list_len(l)).sum()
    }

    /// Mean of `scanned` over all `queries` (the `scanned_per_query` label of V-07, V-08 and V-10).
    pub fn mean_scanned(&self, queries: &Vecs<f32>, kernel: Kernel, nprobe: usize) -> f64 {
        (0..queries.n()).map(|q| self.scanned(queries.row(q), kernel, nprobe)).sum::<usize>() as f64 / queries.n() as f64
    }

    /// Top-k ids (ties by lower id) over the `nprobe` nearest lists.
    pub fn search(&self, q: &[f32], kernel: Kernel, k: usize, nprobe: usize) -> Vec<u32> {
        self.search_with(q, kernel, k, nprobe, |_| true)
    }

    /// `search` over built and inserted rows, skipping ids where `keep` is false (V-15 tombstones).
    pub fn search_with(&self, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, keep: impl Fn(u32) -> bool) -> Vec<u32> {
        assert_eq!(q.len(), self.centroids.dim, "query dimension must match the index");
        let d = q.len();
        let (mut heap, mut dist) = (BinaryHeap::with_capacity(k + 1), Vec::new());
        for l in self.probes(q, kernel, nprobe) {
            let (lo, hi, t) = (self.offsets[l], self.offsets[l + 1], &self.tails[l]);
            for (rows, ids) in [(&self.data[lo * d..hi * d], &self.ids[lo..hi]), (&t.data[..], &t.ids[..])] {
                scan(rows, ids, q, kernel, &keep, k, &mut heap, &mut dist);
            }
        }
        heap.into_sorted_vec().into_iter().map(|c| c.1).collect()
    }
}

/// Scores every row of `rows` as `kernel(q, row)` in BATCH-row distance columns (`dist`, reused) and pushes those
/// whose id passes `keep` into the top-k `heap`. Generic over the row type: IVF-Flat and IVF-SQ8 (V-16) share it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan<T>(
    rows: &[T], ids: &[u32], q: &[T], kernel: Kernel<T>, keep: &impl Fn(u32) -> bool, k: usize,
    heap: &mut BinaryHeap<Cand<()>>, dist: &mut Vec<f32>,
) {
    let d = q.len();
    dist.clear();
    dist.reserve(BATCH);
    for (rs, is) in rows.chunks(BATCH * d).zip(ids.chunks(BATCH)) {
        dist.clear();
        dist.extend(rs.chunks_exact(d).map(|r| kernel(q, r)));
        for (&x, &id) in dist.iter().zip(is).filter(|(_, &id)| keep(id)) {
            push_topk(heap, k, Cand(x, id, ()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk, topk_among};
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
    fn inserts_and_tombstones_match_brute_force_over_the_live_set() {
        // Build on the first half, or on all but V-19's 2 held-out clusters; insert the rest into fixed centroids,
        // tombstone every 7th id. Values 0..6 give many exact ties.
        let raw = Vecs { dim: 4, data: synthetic(300, 4, 5).data.iter().map(|x| x % 7.0).collect() };
        let held = holdout(&raw, 10, 2, 23, l2sq_neon);
        let rows = |b: &Vecs<f32>| {
            let mut r: Vec<Vec<u32>> = (0..b.n()).map(|i| b.row(i).iter().map(|x| x.to_bits()).collect()).collect();
            r.sort();
            r
        };
        assert_eq!(rows(&held.0), rows(&raw), "holdout must reorder the rows, not change them");
        for (base, n0) in [(&raw, 150), (&held.0, held.1)] {
            assert!(0 < n0 && n0 < 300, "n0={n0}");
            let half = Vecs { dim: 4, data: base.data[..n0 * 4].to_vec() };
            let mut idx = Ivf::build(&half, 5, 100, 5, 42, l2sq_neon);
            for v in n0..300 {
                idx.insert(v as u32, base.row(v), l2sq_neon);
            }
            let alive = |id: u32| !id.is_multiple_of(7);
            let live: Vec<u32> = (0..300).filter(|&i| alive(i)).collect();
            for q in 0..6 {
                let query: Vec<f32> = (0..4).map(|j| ((q * 5 + j * 3) % 7) as f32).collect();
                for k in [1, 10, 300] {
                    let got = idx.search_with(&query, l2sq_neon, k, 5, alive);
                    assert_eq!(got, topk_among(base, &live, &query, k), "n0={n0} k={k}");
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
