//! Product quantization: m subspaces × up to 256 k-means centroids (8-bit codes), searched by ADC tables;
//! IVF-PQ encodes residuals in V-07's lists and re-ranks the top R by exact distance. Notes: src/NOTES.md.
use crate::data::{sample_ids, Vecs};
use crate::exec::volcano::{push_topk, Cand};
use crate::ivf::{kmeans, nearest, Ivf};
use crate::kernels::Kernel;
use std::collections::BinaryHeap;

pub const KSUB: usize = 256;

pub struct Pq {
    pub m: usize,
    pub dsub: usize,
    /// Codebook j holds up to KSUB centroids of subspace j (dims j·dsub..(j+1)·dsub).
    pub books: Vec<Vecs<f32>>,
}

impl Pq {
    /// One k-means per subspace on the rows of `train` (min(KSUB, rows) centroids each).
    pub fn train(train: &Vecs<f32>, m: usize, iters: usize, seed: u64, kernel: Kernel) -> Pq {
        assert!(m > 0 && train.dim.is_multiple_of(m), "m must divide d");
        let (dsub, k) = (train.dim / m, KSUB.min(train.n()));
        let books = (0..m)
            .map(|j| {
                let sub: Vec<f32> =
                    (0..train.n()).flat_map(|i| train.row(i)[j * dsub..(j + 1) * dsub].to_vec()).collect();
                kmeans(&Vecs { dim: dsub, data: sub }, k, iters, seed + j as u64, kernel)
            })
            .collect();
        Pq { m, dsub, books }
    }

    pub fn encode(&self, v: &[f32], kernel: Kernel) -> Vec<u8> {
        (0..self.m).map(|j| nearest(&self.books[j], &v[j * self.dsub..(j + 1) * self.dsub], kernel) as u8).collect()
    }

    #[cfg(test)]
    pub fn decode(&self, code: &[u8]) -> Vec<f32> {
        code.iter().enumerate().flat_map(|(j, &c)| self.books[j].row(c as usize).to_vec()).collect()
    }

    /// ADC table: entry j·KSUB + c is the squared distance from subspace j of `q` to centroid c.
    pub fn table(&self, q: &[f32], kernel: Kernel, out: &mut Vec<f32>) {
        out.clear();
        out.resize(self.m * KSUB, f32::INFINITY);
        for (j, book) in self.books.iter().enumerate() {
            for c in 0..book.n() {
                out[j * KSUB + c] = kernel(&q[j * self.dsub..(j + 1) * self.dsub], book.row(c));
            }
        }
    }
}

/// Asymmetric distance of one code: m table lookups summed.
pub fn adc(table: &[f32], code: &[u8]) -> f32 {
    code.iter().enumerate().map(|(j, &c)| table[j * KSUB + c as usize]).sum()
}

/// IVF-PQ: V-07's centroids, lists and probe selection; each list holds PQ codes of residuals (v − centroid).
/// With nlist = 1 the centroid is zero, so this is plain PQ over all n codes.
pub struct IvfPq {
    pub ivf: Ivf,
    pub pq: Pq,
    /// Row p of the list order (`ivf.ids[p]`) has code `codes[p·m..(p+1)·m]`.
    pub codes: Vec<u8>,
}

impl IvfPq {
    /// Builds the IVF lists, trains PQ on `pq_sample` residuals, encodes every row, then frees the float copy.
    pub fn build(base: &Vecs<f32>, nlist: usize, m: usize, pq_sample: usize, iters: usize, seed: u64, kernel: Kernel) -> IvfPq {
        let d = base.dim;
        let mut ivf = Ivf::build(base, nlist, (64 * nlist).min(base.n()), iters, seed, kernel);
        if nlist == 1 {
            ivf.centroids.data.fill(0.0); // m = d control: plain PQ
        }
        let list_of: Vec<usize> = (0..nlist).flat_map(|l| std::iter::repeat_n(l, ivf.list_len(l))).collect();
        let residual = |p: usize| -> Vec<f32> {
            ivf.data[p * d..(p + 1) * d].iter().zip(ivf.centroids.row(list_of[p])).map(|(x, c)| x - c).collect()
        };
        let rows = sample_ids(base.n(), pq_sample, seed ^ 2);
        let train = Vecs { dim: d, data: rows.iter().flat_map(|&p| residual(p)).collect() };
        let pq = Pq::train(&train, m, iters, seed ^ 3, kernel);
        let mut codes = Vec::with_capacity(base.n() * m);
        for p in 0..base.n() {
            codes.extend(pq.encode(&residual(p), kernel));
        }
        ivf.data = Vec::new();
        IvfPq { ivf, pq, codes }
    }

    pub fn bytes(&self) -> usize {
        let books: usize = self.pq.books.iter().map(|b| b.data.len() * 4).sum();
        self.codes.len() + books + 4 * (self.ivf.centroids.data.len() + self.ivf.ids.len()) + 8 * self.ivf.offsets.len()
    }

    /// Top-k ids: ADC over the `nprobe` nearest lists keeps the best `rerank` (or k if 0), then if `rerank` > 0
    /// re-scores them exactly from `base` by original id. Ties break by lower id.
    pub fn search(&self, base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, rerank: usize) -> Vec<u32> {
        let (m, keep) = (self.pq.m, if rerank > 0 { rerank } else { k });
        let (mut heap, mut table) = (BinaryHeap::with_capacity(keep + 1), Vec::new());
        for l in self.ivf.probes(q, kernel, nprobe) {
            let qr: Vec<f32> = q.iter().zip(self.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
            self.pq.table(&qr, kernel, &mut table);
            for p in self.ivf.offsets[l]..self.ivf.offsets[l + 1] {
                push_topk(&mut heap, keep, Cand(adc(&table, &self.codes[p * m..(p + 1) * m]), self.ivf.ids[p], ()));
            }
        }
        let cands = heap.into_sorted_vec();
        if rerank == 0 {
            return cands.into_iter().map(|c| c.1).collect();
        }
        let mut exact = BinaryHeap::with_capacity(k + 1);
        for c in cands {
            push_topk(&mut exact, k, Cand(kernel(q, base.row(c.1 as usize)), c.1, ()));
        }
        exact.into_sorted_vec().into_iter().map(|c| c.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk};
    use crate::kernels::{l2sq_neon, l2sq_scalar};

    #[test]
    fn one_dim_subspaces_on_small_integers_are_exact() {
        // 64 rows, values 0..7: every value is a training row, so every 1-dim codebook holds every value exactly.
        let base = Vecs { dim: 8, data: (0..64 * 8).map(|i| ((i * 37 + i / 8) % 8) as f32).collect() };
        let idx = IvfPq::build(&base, 1, 8, 64, 5, 3, l2sq_scalar);
        let mut table = Vec::new();
        for q in 0..5 {
            let query: Vec<f32> = (0..8).map(|j| ((q * 3 + j * 5) % 8) as f32).collect();
            idx.pq.table(&query, l2sq_scalar, &mut table);
            for p in 0..64 {
                let id = idx.ivf.ids[p] as usize;
                assert_eq!(adc(&table, &idx.codes[p * 8..(p + 1) * 8]), l2sq_scalar(&query, base.row(id)), "row {id}");
            }
            for k in [1, 10, 64] {
                assert_eq!(idx.search(&base, &query, l2sq_neon, k, 1, 0), topk(&base, &query, k), "ADC only, k={k}");
            }
        }
    }

    #[test]
    fn adc_equals_exact_distance_to_the_decoded_vector() {
        // m=4 (dsub 8): a code's ADC distance must equal the exact distance from the residual query to decode(code).
        let base = synthetic(500, 32, 4);
        let idx = IvfPq::build(&base, 4, 4, 500, 4, 9, l2sq_scalar);
        let q = synthetic(1, 32, 5).data;
        let mut table = Vec::new();
        for l in 0..4 {
            let qr: Vec<f32> = q.iter().zip(idx.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
            idx.pq.table(&qr, l2sq_scalar, &mut table);
            for p in idx.ivf.offsets[l]..idx.ivf.offsets[l + 1] {
                let code = &idx.codes[p * 4..(p + 1) * 4];
                let dec = idx.pq.decode(code);
                let (a, e) = (adc(&table, code), l2sq_scalar(&qr, &dec));
                assert!((a - e).abs() <= 1e-4 * e.max(1.0), "p={p}: adc {a} vs exact-to-decoded {e}");
            }
        }
    }

    #[test]
    fn adc_search_matches_an_independent_per_list_reference() {
        // nlist > 1: each probed list must use its own residual table; rank by (adc, id), take the top k.
        let base = synthetic(600, 32, 8);
        let idx = IvfPq::build(&base, 6, 8, 600, 4, 5, l2sq_scalar);
        for qseed in 0..4 {
            let q = synthetic(1, 32, 20 + qseed).data;
            for nprobe in [1, 3, 6] {
                let mut all: Vec<(f32, u32)> = Vec::new();
                for l in idx.ivf.probes(&q, l2sq_neon, nprobe) {
                    let qr: Vec<f32> = q.iter().zip(idx.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
                    let mut table = Vec::new();
                    idx.pq.table(&qr, l2sq_neon, &mut table);
                    for p in idx.ivf.offsets[l]..idx.ivf.offsets[l + 1] {
                        all.push((adc(&table, &idx.codes[p * 8..(p + 1) * 8]), idx.ivf.ids[p]));
                    }
                }
                all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let want: Vec<u32> = all.iter().take(10).map(|x| x.1).collect();
                assert_eq!(idx.search(&base, &q, l2sq_neon, 10, nprobe, 0), want, "q={qseed} nprobe={nprobe}");
            }
        }
    }

    #[test]
    fn rerank_with_every_candidate_equals_brute_force() {
        let base = synthetic(400, 16, 6);
        let idx = IvfPq::build(&base, 5, 4, 400, 4, 2, l2sq_scalar);
        let q = synthetic(1, 16, 7).data;
        assert_eq!(idx.search(&base, &q, l2sq_neon, 10, 5, 400), topk(&base, &q, 10));
    }
}
