//! V-16: SQ8 on a SIFT rung: f32 vs u8 NEON kernel cells (d = 128, L1 and streaming), the flat control, then
//! IVF-Flat vs IVF-SQ8 and HNSW vs HNSW-SQ8 at V-07's and V-09's 1M speedup configs, paired. Usage: sq sift <n> <nq>
use nanovec::bench::{counter_fields, end, join, kernel_cell, marker_ns, run_config_approx, start};
use nanovec::data::{read_fvecs, Vecs};
use nanovec::exec::vectorized;
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::{l2sq_neon, Kernel};
use nanovec::sq::{hnsw_search, l2sq_u8, to_u8, IvfSq8};
use std::path::Path;
use std::time::Instant;

const K: usize = 10;
const ITERS: usize = 10;
const STREAM_ROWS: usize = 262_144; // V-01's streaming block: 128 MiB as f32, 32 MiB as u8 (both beyond the 16 MiB L2)
const L1_ROWS: usize = 64; // V-01's L1 block at d = 128: 32 KiB as f32, 8 KiB as u8
const M: usize = 32; // V-09's 1M speedup configs: M 32 at ef 20, 40, 80
const EF_CONSTRUCTION: usize = 200;

/// Untimed: the fraction of queries for which `b` returns exactly `a`'s top-k ids.
fn ids_equal(qs: &Vecs<f32>, a: impl Fn(&[f32]) -> Vec<u32>, b: impl Fn(&[f32]) -> Vec<u32>) -> f64 {
    (0..qs.n()).filter(|&q| a(qs.row(q)) == b(qs.row(q))).count() as f64 / qs.n() as f64
}

/// One V-01 kernel cell (same label fields): ns and cycles per distance of `f` from `q` to every row of `block`.
fn kernel_line<T>(name: &str, f: Kernel<T>, q: &[T], block: &[T], d: usize, bytes: usize, cond: &str) {
    let (passes, ns, cs) = kernel_cell(f, q, block, d);
    let c = counter_fields(&cs, (block.len() / d * passes) as f64, "dist");
    println!("l2sq {name} d={d} {cond} passes={passes} bytes_per_dist={bytes} ns_per_dist={} {c}", join(&ns));
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = start(&args, K)?;
    let (b, qs, n, d) = (&r.base, &r.queries, r.base.n(), r.base.dim);
    // The same SIFT rows as f32 and as u8, queried by their last row, as in V-01.
    let rows = read_fvecs(Path::new("data/sift/sift_base.fvecs"), STREAM_ROWS)?.data;
    let rows8 = to_u8(&rows);
    println!("kernel_blocks f32_rows_mod_128={} u8_rows_mod_128={}", rows.as_ptr() as usize % 128, rows8.as_ptr() as usize % 128);
    for (cond, nrows) in [("l1", L1_ROWS), ("stream", STREAM_ROWS)] {
        kernel_line("neon", l2sq_neon, &rows[rows.len() - d..], &rows[..nrows * d], d, 4 * d, cond);
        kernel_line("u8_neon", l2sq_u8, &rows8[rows8.len() - d..], &rows8[..nrows * d], d, d, cond);
    }
    drop((rows, rows8));
    run_config_approx("control vectorized neon batch=1024", &r, K, n as f64, |q| vectorized::search(b, q, l2sq_neon, K, 1024));

    // IVF-Flat and IVF-SQ8 share one set of lists: V-07's 1M speedup configs (nlist = 4√n; nprobe 32, 64, 128).
    let nlist = (4.0 * (n as f64).sqrt()).round() as usize;
    let sample = (64 * nlist).min(n);
    let (before, t) = (marker_ns(&b.data), Instant::now());
    let ivf = Ivf::build(b, nlist, sample, ITERS, 7, l2sq_neon);
    let build_s = t.elapsed().as_secs_f64();
    let sq = IvfSq8::new(&ivf);
    println!(
        "build index=ivf nlist={nlist} sample={sample} iters={ITERS} build_s={build_s:.2} index_bytes={} sq8_index_bytes={} \
         rows_mod_128={} sq8_rows_mod_128={} build_marker_before_ns={} build_marker_after_ns={}",
        ivf.bytes(), sq.bytes(), ivf.data.as_ptr() as usize % 128, sq.rows.as_ptr() as usize % 128, join(&before), join(&marker_ns(&b.data))
    );
    for nprobe in [32, 64, 128].into_iter().filter(|&p| p <= nlist) {
        let scanned = (0..qs.n()).map(|q| ivf.scanned(qs.row(q), l2sq_neon, nprobe)).sum::<usize>() as f64 / qs.n() as f64;
        let (flat_ids, sq8_ids) = (|q: &[f32]| ivf.search(q, l2sq_neon, K, nprobe), |q: &[f32]| sq.search(q, l2sq_neon, l2sq_u8, K, nprobe));
        let label = format!("nlist={nlist} nprobe={nprobe} scanned_per_query={scanned:.1}");
        run_config_approx(&format!("ivf neon {label}"), &r, K, scanned + nlist as f64, flat_ids);
        let eq = ids_equal(qs, flat_ids, sq8_ids);
        run_config_approx(&format!("ivf sq8 {label} ids_equal={eq:.4}"), &r, K, scanned + nlist as f64, sq8_ids);
    }
    drop(sq);
    drop(ivf);

    // HNSW and HNSW-SQ8 walk one graph, built from the f32 rows: V-09's 1M speedup configs.
    let (before, t) = (marker_ns(&b.data), Instant::now());
    let g = Hnsw::build(b, M, EF_CONSTRUCTION, 7, l2sq_neon);
    let build_s = t.elapsed().as_secs_f64();
    let b8 = Vecs { dim: d, data: to_u8(&b.data) };
    println!(
        "build index=hnsw m={M} ef_construction={EF_CONSTRUCTION} build_s={build_s:.2} adjacency_bytes={} base_bytes={} \
         sq8_base_bytes={} base_rows_mod_128={} sq8_rows_mod_128={} build_marker_before_ns={} build_marker_after_ns={}",
        g.bytes(), 4 * b.data.len(), b8.data.len(), b.data.as_ptr() as usize % 128, b8.data.as_ptr() as usize % 128,
        join(&before), join(&marker_ns(&b.data))
    );
    for ef in [20, 40, 80] {
        let (hops, dists) = g.mean_stats(b, qs, K, ef, |_| true);
        let (f32_ids, sq8_ids) = (|q: &[f32]| g.search(b, q, K, ef).0, |q: &[f32]| hnsw_search(&g, &b8, q, l2sq_u8, K, ef).0);
        run_config_approx(&format!("hnsw neon m={M} ef={ef} hops_per_query={hops:.1} dists_per_query={dists:.1}"), &r, K, dists, f32_ids);
        let st = (0..qs.n()).map(|q| hnsw_search(&g, &b8, qs.row(q), l2sq_u8, K, ef).1).fold((0, 0), |a, s| (a.0 + s.hops, a.1 + s.dists));
        let (hops8, dists8, eq) = (st.0 as f64 / qs.n() as f64, st.1 as f64 / qs.n() as f64, ids_equal(qs, f32_ids, sq8_ids));
        let label = format!("hnsw sq8 m={M} ef={ef} hops_per_query={hops8:.1} dists_per_query={dists8:.1} ids_equal={eq:.4}");
        run_config_approx(&label, &r, K, dists8, sq8_ids);
    }
    end(&r);
    Ok(())
}
