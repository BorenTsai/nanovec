//! V-15 rebuild check: every result id of the V-07/V-08/V-09 search paths on SIFT 10K, same builds as their bins.
//! Copied into examples/ of a main clone and a v15 clone by scripts/v15-rebuild-check.sh; the outputs are diffed.
use nanovec::bench::load_rung;
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::l2sq_neon;
use nanovec::pq::IvfPq;

fn main() -> std::io::Result<()> {
    let (r, k) = (load_rung(10_000, 100)?, 10);
    let (b, qs, n) = (&r.base, &r.queries, r.base.n());
    let show = |label: String, f: &dyn Fn(&[f32]) -> Vec<u32>| {
        for q in 0..qs.n() {
            println!("{label} q={q} ids={:?}", f(qs.row(q)));
        }
    };
    for nlist in [25, 100, 400] {
        let idx = Ivf::build(b, nlist, (64 * nlist).min(n), 10, 7, l2sq_neon);
        for nprobe in [1, 8, nlist] {
            show(format!("ivf nlist={nlist} nprobe={nprobe}"), &|q| idx.search(q, l2sq_neon, k, nprobe));
        }
    }
    for m in [8, 16] {
        let idx = IvfPq::build(b, 100, m, (64 * 256).min(n), 10, 7, l2sq_neon);
        for (nprobe, rr) in [(1, 0), (4, 40), (16, 160), (100, 0)] {
            show(format!("ivfpq nlist=100 m={m} nprobe={nprobe} rerank={rr}"), &|q| idx.search(b, q, l2sq_neon, k, nprobe, rr));
        }
    }
    for m in [8, 16] {
        let g = Hnsw::build(b, m, 200, 7, l2sq_neon);
        for ef in [10, 80, 640] {
            show(format!("hnsw m={m} ef={ef}"), &|q| g.search(b, q, k, ef).0);
        }
    }
    Ok(())
}
