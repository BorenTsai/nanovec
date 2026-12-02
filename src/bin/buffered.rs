//! V-15 phase 2: HNSW plus a brute-force buffer of B rows vs the same rows inserted (src/NOTES.md, "Write path").
//! Usage: buffered sift <n_base> <n_queries>
use nanovec::bench::{end, run_config_approx, start, Counters, Rung};
use nanovec::data::{sample_ids, topk_among, Vecs};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::{Ivf, Tail};
use nanovec::kernels::l2sq_neon;
use std::time::Instant;

const K: usize = 10;
const M: usize = 16;
const EFC: usize = 200;

/// An empty Flat index (`Ivf` at nlist 1, as fresh's Flat): inserts append to its one tail.
fn empty_flat(d: usize) -> Ivf {
    let centroids = Vecs { dim: d, data: vec![0.0; d] };
    Ivf { centroids, offsets: vec![0, 0], data: Vec::new(), ids: Vec::new(), tails: vec![Tail::default()] }
}

/// Graph top-k at `ef` and the buffer's exact top-k, merged by exact distance (ties by lower id).
fn search_buffered(g: &Hnsw, base: &Vecs<f32>, buf: &Ivf, q: &[f32], k: usize, ef: usize) -> Vec<u32> {
    let mut cands = g.search(base, q, k, ef).0;
    cands.extend(buf.search(q, l2sq_neon, k, 1));
    topk_among(base, &cands, q, k)
}

/// Mean (hops, distances) per query of graph `g` at `ef` (V-09's counters).
fn counters(g: &Hnsw, r: &Rung, ef: usize) -> (f64, f64) {
    let qs = &r.queries;
    let st = (0..qs.n()).map(|q| g.search(&r.base, qs.row(q), K, ef).1).fold((0, 0), |a, s| (a.0 + s.hops, a.1 + s.dists));
    (st.0 as f64 / qs.n() as f64, st.1 as f64 / qs.n() as f64)
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut r = start(&args, K)?;
    let (n, d) = (r.base.n(), r.base.dim);
    let n0 = n / 2;
    // V-09's smallest ef reaching recall 0.95 with M 16 at each rung (architect, phase 2).
    let ef = if n <= 100_000 { 40 } else { 80 };
    // fresh's random-order stream (same seed), so the B rows are fresh's first inserts.
    let stream: Vec<u32> = sample_ids(n - n0, n - n0, 13).into_iter().map(|i| (n0 + i) as u32).collect();
    let t = Instant::now();
    let mut g = Hnsw::new(n, M, 7, l2sq_neon);
    for v in 0..n0 as u32 {
        g.insert(&r.base, v, EFC);
    }
    println!("build n0={n0} hnsw_m={M} ef_construction={EFC} ef={ef} build_s={:.2} reference=clone", t.elapsed().as_secs_f64());
    let mut reference = g.clone();
    let (mut buf, mut live, mut done) = (empty_flat(d), (0..n0 as u32).collect::<Vec<u32>>(), 0);
    for pct in [1, 2, 5, 10] {
        let b = n * pct / 100;
        let batch = &stream[done..b];
        let (c0, t) = (Counters::now(), Instant::now());
        for &v in batch {
            reference.insert(&r.base, v, EFC);
        }
        let (ns, c) = (t.elapsed().as_nanos() as f64, Counters::now().since(c0));
        println!(
            "insert index=reference b={b} count={} ns_per_insert={:.1} cycles_per_insert={:.1} p_share={:.3}",
            batch.len(), ns / batch.len() as f64, c.cycles as f64 / batch.len() as f64, c.p_share()
        );
        for &v in batch {
            buf.insert(v, r.base.row(v as usize), l2sq_neon);
        }
        live.extend_from_slice(batch);
        done = b;
        let qs = &r.queries;
        r.gt = Vecs { dim: K, data: (0..qs.n()).flat_map(|q| topk_among(&r.base, &live, qs.row(q), K)).collect() };
        let at = format!("b={b} live={} per=query", live.len());
        let (hops, dists) = counters(&g, &r, ef);
        let label = format!("buffered ef={ef} hops_per_query={hops:.1} dists_per_query={dists:.1} {at}");
        run_config_approx(&label, &r, K, dists + b as f64, |q| search_buffered(&g, &r.base, &buf, q, K, ef));
        let (hops, dists) = counters(&reference, &r, ef);
        let label = format!("reference ef={ef} hops_per_query={hops:.1} dists_per_query={dists:.1} {at}");
        run_config_approx(&label, &r, K, dists, |q| reference.search(&r.base, q, K, ef).0);
    }
    end(&r);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nanovec::data::synthetic;

    #[test]
    fn buffered_search_with_full_ef_equals_brute_force_over_the_live_set() {
        // Graph on rows 0..200; 150 of rows 200..400, in scrambled order, sit in the buffer; the other 50 aren't live.
        let base = synthetic(400, 16, 3);
        let mut g = Hnsw::new(400, 8, 11, l2sq_neon);
        for v in 0..200 {
            g.insert(&base, v, 64);
        }
        let mut buf = empty_flat(16);
        let ids: Vec<u32> = sample_ids(200, 150, 5).into_iter().map(|i| 200 + i as u32).collect();
        for &v in &ids {
            buf.insert(v, base.row(v as usize), l2sq_neon);
        }
        let live: Vec<u32> = (0..200).chain(ids.iter().copied()).collect();
        for qs in 0..5 {
            let q = synthetic(1, 16, 100 + qs).data;
            for k in [1, 10, live.len()] {
                assert_eq!(search_buffered(&g, &base, &buf, &q, k, 400), topk_among(&base, &live, &q, k), "k={k}");
            }
        }
    }
}
