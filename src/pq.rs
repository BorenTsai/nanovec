//! Product quantization: m subspaces × up to 256 k-means centroids (8-bit codes), searched by ADC tables;
//! IVF-PQ encodes residuals in V-07's lists and re-ranks the top R by exact distance. Notes: src/NOTES.md.
use crate::data::{sample_ids, Vecs};
use crate::exec::volcano::{push_topk, Cand};
use crate::ivf::{kmeans, nearest, Ivf};
use crate::kernels::{dot_neon, Kernel};
use std::collections::BinaryHeap;

pub const KSUB: usize = 256;

#[derive(Clone)]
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
    fn decode(&self, code: &[u8]) -> Vec<f32> {
        code.iter().enumerate().flat_map(|(j, &c)| self.books[j].row(c as usize).to_vec()).collect()
    }

    /// ‖r̂‖² + 2⟨c, r̂⟩ for r̂ = decode(code), summed per subspace from the codebooks with no allocation:
    /// a code's precomputed term for per-query tables (V-17).
    fn term(&self, c: &[f32], code: &[u8]) -> f32 {
        let s = self.dsub;
        let sub = |j: usize, b: &[f32]| dot_neon(b, b) + 2.0 * dot_neon(&c[j * s..(j + 1) * s], b);
        code.iter().enumerate().map(|(j, &k)| sub(j, self.books[j].row(k as usize))).sum()
    }

    /// Entry j·KSUB + c is `kernel`(subspace j of `q`, centroid c): the squared distance for V-08's ADC tables,
    /// the inner product with `dot_neon` for V-17's per-query table.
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
    /// Row p's `Pq::term` with its list centroid (V-17).
    pub terms: Vec<f32>,
    /// Codes of rows inserted after the build (V-15), per list; their ids are in `ivf.tails[l].ids`.
    pub tail_codes: Vec<Vec<u8>>,
    /// Terms of the inserted rows, per list, in `tail_codes` order.
    pub tail_terms: Vec<Vec<f32>>,
}

/// Top-k ids from the ADC heap: in (ADC, id) order if `rerank` is 0, else re-scored exactly from `base` by original id.
fn finish(base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, rerank: usize, heap: BinaryHeap<Cand<()>>) -> Vec<u32> {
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

/// The list of each built row of `ivf`, in list order.
fn list_of(ivf: &Ivf) -> Vec<usize> {
    (0..ivf.centroids.n()).flat_map(|l| std::iter::repeat_n(l, ivf.offsets[l + 1] - ivf.offsets[l])).collect()
}

/// Row p of `ivf`'s float copy minus the centroid of its list `l`.
fn residual(ivf: &Ivf, l: usize, p: usize) -> Vec<f32> {
    let d = ivf.centroids.dim;
    ivf.data[p * d..(p + 1) * d].iter().zip(ivf.centroids.row(l)).map(|(x, c)| x - c).collect()
}

impl IvfPq {
    /// Builds the IVF lists, trains PQ on `pq_sample` residuals, encodes every row (code and V-17 term), then frees
    /// the float copy.
    pub fn build(base: &Vecs<f32>, nlist: usize, m: usize, pq_sample: usize, iters: usize, seed: u64, kernel: Kernel) -> IvfPq {
        let mut ivf = Ivf::build(base, nlist, (64 * nlist).min(base.n()), iters, seed, kernel);
        if nlist == 1 {
            ivf.centroids.data.fill(0.0); // m = d control: plain PQ
        }
        let pq = IvfPq::train(&ivf, m, pq_sample, iters, seed, kernel);
        IvfPq::encode(ivf, pq, kernel)
    }

    /// `build`'s PQ: trained on the residuals of `pq_sample` seeded rows of `ivf`'s float copy (list order).
    pub fn train(ivf: &Ivf, m: usize, pq_sample: usize, iters: usize, seed: u64, kernel: Kernel) -> Pq {
        let of = list_of(ivf);
        let rows = sample_ids(of.len(), pq_sample, seed ^ 2);
        let train = Vecs { dim: ivf.centroids.dim, data: rows.iter().flat_map(|&p| residual(ivf, of[p], p)).collect() };
        Pq::train(&train, m, iters, seed ^ 3, kernel)
    }

    /// Encodes every row of `ivf`'s float copy with `pq` (code and V-17 term), then frees the copy.
    pub fn encode(mut ivf: Ivf, pq: Pq, kernel: Kernel) -> IvfPq {
        let (of, nlist) = (list_of(&ivf), ivf.centroids.n());
        let mut codes = Vec::with_capacity(of.len() * pq.m);
        for (p, &l) in of.iter().enumerate() {
            codes.extend(pq.encode(&residual(&ivf, l, p), kernel));
        }
        ivf.data = Vec::new();
        let terms = codes.chunks_exact(pq.m).zip(&of).map(|(code, &l)| pq.term(ivf.centroids.row(l), code)).collect();
        IvfPq { tail_codes: vec![Vec::new(); nlist], tail_terms: vec![Vec::new(); nlist], ivf, pq, codes, terms }
    }

    /// Inserts row `v` as `id`: nearest fixed centroid, residual encoded (code and term) with the fixed codebooks.
    pub fn insert(&mut self, id: u32, v: &[f32], kernel: Kernel) {
        let l = nearest(&self.ivf.centroids, v, kernel);
        let r: Vec<f32> = v.iter().zip(self.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
        let code = self.pq.encode(&r, kernel);
        self.tail_terms[l].push(self.pq.term(self.ivf.centroids.row(l), &code));
        self.tail_codes[l].extend(code);
        self.ivf.tails[l].ids.push(id);
    }

    pub fn bytes(&self) -> usize {
        let books: usize = self.pq.books.iter().map(|b| b.data.len() * 4).sum();
        let tails: usize = self.tail_codes.iter().map(|t| t.len()).sum::<usize>()
            + 4 * self.ivf.tails.iter().zip(&self.tail_terms).map(|(t, s)| t.ids.len() + s.len()).sum::<usize>();
        let rows = self.codes.len() + 4 * (self.terms.len() + self.ivf.ids.len());
        rows + books + tails + 4 * self.ivf.centroids.data.len() + 8 * self.ivf.offsets.len()
    }

    /// Top-k ids: ADC over the `nprobe` nearest lists keeps the best `rerank` (or k if 0), then if `rerank` > 0
    /// re-scores them exactly from `base` by original id. Ties break by lower id.
    pub fn search(&self, base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, rerank: usize) -> Vec<u32> {
        self.search_with(base, q, kernel, k, nprobe, rerank, |_| true)
    }

    /// `search` over built and inserted codes; ids where `keep` is false (V-15 tombstones) are skipped before ADC.
    #[allow(clippy::too_many_arguments)]
    pub fn search_with(
        &self, base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, rerank: usize,
        keep: impl Fn(u32) -> bool,
    ) -> Vec<u32> {
        let (m, cap) = (self.pq.m, if rerank > 0 { rerank } else { k });
        let (mut heap, mut table) = (BinaryHeap::with_capacity(cap + 1), Vec::new());
        for l in self.ivf.probes(q, kernel, nprobe) {
            let qr: Vec<f32> = q.iter().zip(self.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
            self.pq.table(&qr, kernel, &mut table);
            let (lo, hi) = (self.ivf.offsets[l], self.ivf.offsets[l + 1]);
            let lists = [(&self.codes[lo * m..hi * m], &self.ivf.ids[lo..hi]), (&self.tail_codes[l][..], &self.ivf.tails[l].ids[..])];
            for (codes, ids) in lists {
                for (code, &id) in codes.chunks_exact(m).zip(ids).filter(|(_, &id)| keep(id)) {
                    push_topk(&mut heap, cap, Cand(adc(&table, code), id, ()));
                }
            }
        }
        finish(base, q, kernel, k, rerank, heap)
    }

    /// `search_with` from one ⟨q, codeword⟩ table per query shared by every probe (V-17): a code scores
    /// ‖q − c‖² + term − 2⟨q, r̂⟩, V-08's ADC up to float rounding.
    #[allow(clippy::too_many_arguments)]
    pub fn search_query_table_with(
        &self, base: &Vecs<f32>, q: &[f32], kernel: Kernel, k: usize, nprobe: usize, rerank: usize,
        keep: impl Fn(u32) -> bool,
    ) -> Vec<u32> {
        let (m, cap) = (self.pq.m, if rerank > 0 { rerank } else { k });
        let (mut heap, mut table) = (BinaryHeap::with_capacity(cap + 1), Vec::new());
        self.pq.table(q, dot_neon, &mut table);
        for (cd, l) in self.ivf.probe_dists(q, kernel, nprobe) {
            let (lo, hi) = (self.ivf.offsets[l], self.ivf.offsets[l + 1]);
            let lists = [
                (&self.codes[lo * m..hi * m], &self.terms[lo..hi], &self.ivf.ids[lo..hi]),
                (&self.tail_codes[l][..], &self.tail_terms[l][..], &self.ivf.tails[l].ids[..]),
            ];
            for (codes, terms, ids) in lists {
                for ((code, &t), &id) in codes.chunks_exact(m).zip(terms).zip(ids).filter(|(_, &id)| keep(id)) {
                    push_topk(&mut heap, cap, Cand(cd + t - 2.0 * adc(&table, code), id, ()));
                }
            }
        }
        finish(base, q, kernel, k, rerank, heap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{synthetic, topk, topk_among};
    use crate::ivf::holdout;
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
                let got = idx.search_query_table_with(&base, &query, l2sq_neon, k, 1, 0, |_| true);
                assert_eq!(got, topk(&base, &query, k), "per-query table, k={k}");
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
    fn per_query_terms_reproduce_the_per_probe_adc() {
        // ‖q − c‖² + term − 2⟨q, r̂⟩ must equal each list's own residual-table ADC, for built and inserted codes.
        let base = synthetic(400, 32, 6);
        let mut idx = IvfPq::build(&Vecs { dim: 32, data: base.data[..200 * 32].to_vec() }, 5, 8, 200, 4, 2, l2sq_scalar);
        for v in 200..400 {
            idx.insert(v as u32, base.row(v), l2sq_scalar);
        }
        let m = idx.pq.m;
        let (mut ip, mut res) = (Vec::new(), Vec::new());
        for qs in 0..3 {
            let q = synthetic(1, 32, 30 + qs).data;
            idx.pq.table(&q, dot_neon, &mut ip);
            for (cd, l) in idx.ivf.probe_dists(&q, l2sq_neon, 5) {
                let qr: Vec<f32> = q.iter().zip(idx.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
                idx.pq.table(&qr, l2sq_neon, &mut res);
                let (lo, hi) = (idx.ivf.offsets[l], idx.ivf.offsets[l + 1]);
                let built = idx.codes[lo * m..hi * m].chunks_exact(m).zip(&idx.terms[lo..hi]);
                for (code, &t) in built.chain(idx.tail_codes[l].chunks_exact(m).zip(&idx.tail_terms[l])) {
                    let (a, b) = (adc(&res, code), cd + t - 2.0 * adc(&ip, code));
                    assert!((a - b).abs() <= 1e-5 * a.max(1.0), "list {l}: per-probe {a} vs per-query {b}");
                }
            }
        }
    }

    #[test]
    fn per_query_table_search_returns_the_per_probe_ids() {
        // Rows 300..600 repeat rows 0..300: equal codes in one list tie exactly, broken by id. Rows 450.. are inserted.
        let rows = synthetic(300, 32, 8);
        let base = Vecs { dim: 32, data: [&rows.data[..], &rows.data[..]].concat() };
        let mut idx = IvfPq::build(&Vecs { dim: 32, data: base.data[..450 * 32].to_vec() }, 6, 8, 450, 4, 5, l2sq_scalar);
        for v in 450..600 {
            idx.insert(v as u32, base.row(v), l2sq_scalar);
        }
        let alive = |id: u32| id % 7 != 3; // twins i and i + 300 differ mod 7, so a tie can lose one side
        for qs in 0..4 {
            let q = synthetic(1, 32, 20 + qs).data;
            let top = idx.search(&base, &q, l2sq_neon, 10, 6, 0);
            assert!(top.iter().any(|&i| i < 300 && top.contains(&(i + 300))), "q={qs}: no tied twins in the top 10");
            for nprobe in [1, 3, 6] {
                for k in [1, 10] {
                    for rerank in [0, 40, 600] {
                        let at = format!("q={qs} nprobe={nprobe} k={k} rerank={rerank}");
                        let want = idx.search(&base, &q, l2sq_neon, k, nprobe, rerank);
                        assert_eq!(idx.search_query_table_with(&base, &q, l2sq_neon, k, nprobe, rerank, |_| true), want, "{at}");
                        let want = idx.search_with(&base, &q, l2sq_neon, k, nprobe, rerank, alive);
                        let got = idx.search_query_table_with(&base, &q, l2sq_neon, k, nprobe, rerank, alive);
                        assert_eq!(got, want, "{at} tombstones");
                    }
                }
            }
        }
    }

    #[test]
    fn inserted_codes_are_found_and_tombstones_never_returned() {
        // Build on half (or all but V-19's 2 held-out clusters), insert the rest with fixed codebooks; full re-rank
        // over all lists equals the live brute force.
        let raw = synthetic(400, 16, 6);
        let held = holdout(&raw, 10, 2, 23, l2sq_neon);
        for (base, n0) in [(&raw, 200), (&held.0, held.1)] {
            assert!(0 < n0 && n0 < 400, "n0={n0}");
            let half = Vecs { dim: 16, data: base.data[..n0 * 16].to_vec() };
            let mut idx = IvfPq::build(&half, 5, 4, 200, 4, 2, l2sq_scalar);
            for v in n0..400 {
                idx.insert(v as u32, base.row(v), l2sq_scalar);
            }
            let alive = |id: u32| !id.is_multiple_of(3);
            let live: Vec<u32> = (0..400).filter(|&i| alive(i)).collect();
            for qs in 0..5 {
                let q = synthetic(1, 16, 7 + qs).data;
                for k in [1, 10, live.len()] {
                    let want = topk_among(base, &live, &q, k);
                    assert_eq!(idx.search_with(base, &q, l2sq_neon, k, 5, 400, alive), want, "n0={n0} k={k}");
                    assert!(idx.search_with(base, &q, l2sq_neon, k, 5, 0, alive).iter().all(|&id| alive(id)));
                }
            }
        }
    }

    #[test]
    fn re_encoding_with_nothing_retrained_equals_the_fresh_index() {
        // V-27's controls: nothing retrained gives the fresh lists, codes, terms and results; codebooks only keep the fresh
        // lists, centroids only give a full build's; exhaustive settings equal brute force.
        let (base, n0) = holdout(&synthetic(400, 16, 6), 10, 2, 23, l2sq_neon);
        assert!(0 < n0 && n0 < 400, "n0={n0}");
        let mut fresh = IvfPq::build(&Vecs { dim: 16, data: base.data[..n0 * 16].to_vec() }, 5, 4, 200, 4, 2, l2sq_scalar);
        for v in n0..400 {
            fresh.insert(v as u32, base.row(v), l2sq_scalar);
        }
        let old = || Ivf::with_centroids(&base, fresh.ivf.centroids.clone(), l2sq_scalar);
        let same = IvfPq::encode(old(), fresh.pq.clone(), l2sq_scalar);
        let rows = |x: &IvfPq, l: usize| {
            let (m, lo, hi) = (x.pq.m, x.ivf.offsets[l], x.ivf.offsets[l + 1]);
            let built = x.ivf.ids[lo..hi].iter().zip(x.codes[lo * m..hi * m].chunks_exact(m)).zip(&x.terms[lo..hi]);
            let tail = x.ivf.tails[l].ids.iter().zip(x.tail_codes[l].chunks_exact(m)).zip(&x.tail_terms[l]);
            let mut r: Vec<(u32, Vec<u8>, u32)> = built.chain(tail).map(|((&id, c), t)| (id, c.to_vec(), t.to_bits())).collect();
            r.sort();
            r
        };
        assert!((0..5).all(|l| rows(&same, l) == rows(&fresh, l)), "lists, codes or terms differ");
        let books = IvfPq::train(&old(), 4, 400, 4, 2, l2sq_scalar);
        let codebooks = IvfPq::encode(old(), books, l2sq_scalar);
        let centroids = IvfPq::encode(Ivf::build(&base, 5, 320, 4, 2, l2sq_scalar), fresh.pq.clone(), l2sq_scalar);
        let all = IvfPq::build(&base, 5, 4, 400, 4, 2, l2sq_scalar);
        let ids = |x: &IvfPq, l| rows(x, l).into_iter().map(|r| r.0).collect::<Vec<_>>();
        assert!((0..5).all(|l| ids(&codebooks, l) == ids(&fresh, l)), "codebooks only: lists differ from the fresh index's");
        assert!((0..5).all(|l| ids(&centroids, l) == ids(&all, l)), "centroids only: lists differ from a full build's");
        assert!((0..5).any(|l| ids(&all, l) != ids(&fresh, l)), "retrained centroids must move some rows");
        for qs in 0..5 {
            let q = synthetic(1, 16, 7 + qs).data;
            for (nprobe, rerank) in [(1, 0), (3, 0), (5, 0), (3, 20), (5, 400)] {
                let want = fresh.search(&base, &q, l2sq_neon, 10, nprobe, rerank);
                assert_eq!(same.search(&base, &q, l2sq_neon, 10, nprobe, rerank), want, "q={qs} nprobe={nprobe} rerank={rerank}");
            }
            for x in [&codebooks, &centroids] {
                assert_eq!(x.search(&base, &q, l2sq_neon, 10, 5, 400), topk(&base, &q, 10), "q={qs}");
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
