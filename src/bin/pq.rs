//! V-08/V-17: PQ / IVF-PQ on a SIFT rung (controls: flat, PQ m = d at nlist 1; then m 8/16/32 at nlist √n): table-only
//! cells, then each nprobe × re-rank cell with per-probe (V-08) and per-query (V-17) tables. Usage: pq sift <n> <nq> [pairs]
use nanovec::bench::{end, join, marker_ns, run_config_approx, start};
use nanovec::exec::vectorized;
use nanovec::kernels::{dot_neon, l2sq_neon, Kernel};
use nanovec::pq::{IvfPq, KSUB};
use std::hint::black_box;
use std::time::Instant;

const K: usize = 10;
const ITERS: usize = 10;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `pairs`: only V-17's grid (no flat control; the m = d control without its pair; nprobe 16/64 × rerank 0/160/640).
    let pairs = args.get(3).is_some_and(|a| a == "pairs");
    let r = start(&args, K)?;
    let (b, qs, n, d) = (&r.base, &r.queries, r.base.n(), r.base.dim);
    let pq_sample = (64 * KSUB).min(n);
    if !pairs {
        run_config_approx("control vectorized neon batch=1024", &r, K, n as f64, |q| vectorized::search(b, q, l2sq_neon, K, 1024));
    }
    let mut builds = vec![(1, d)];
    builds.extend([8, 16, 32].map(|m| (((n as f64).sqrt()).round() as usize, m)));
    for (nlist, m) in builds {
        let before = marker_ns(&b.data);
        let t = Instant::now();
        let idx = IvfPq::build(b, nlist, m, pq_sample, ITERS, 7, l2sq_neon);
        let build_s = t.elapsed().as_secs_f64();
        println!(
            "build nlist={nlist} m={m} pq_sample={pq_sample} iters={ITERS} build_s={build_s:.2} index_bytes={} code_bytes={} \
             float_bytes={} term_bytes={} build_marker_before_ns={} build_marker_after_ns={}",
            idx.bytes(), idx.codes.len(), n * d * 4, 4 * idx.terms.len(), join(&before), join(&marker_ns(&b.data))
        );
        // One m×256 table per query and nothing else: l2sq is V-08's per-probe kind, dot is V-17's per-query table.
        let mut tab = Vec::new();
        for (name, kernel) in [("l2sq", l2sq_neon as Kernel), ("dot", dot_neon)] {
            let label = format!("table_only {name}_neon m={m} table_entries={}", m * KSUB);
            run_config_approx(&label, &r, K, (m * KSUB) as f64, |q| {
                idx.pq.table(q, kernel, &mut tab);
                black_box(&tab);
                Vec::new()
            });
        }
        let control = nlist == 1;
        let (nprobes, reranks): (&[usize], &[usize]) = if control {
            (&[1], &[0])
        } else if pairs {
            (&[16, 64], &[0, 160, 640])
        } else {
            (&[1, 4, 16, 64], &[0, 10, 40, 160, 640])
        };
        for &nprobe in nprobes.iter().filter(|&&p| p <= nlist) {
            let scanned_q = |q: usize| idx.ivf.scanned(qs.row(q), l2sq_neon, nprobe);
            let scanned = (0..qs.n()).map(scanned_q).sum::<usize>() as f64 / qs.n() as f64;
            let (per_probe, per_query, fixed) = (m * KSUB * nprobe, m * KSUB, scanned + nlist as f64);
            for &rr in reranks {
                // V-08's cell (one residual table per probe), then its V-17 pair (one table per query).
                let label = |tables: &str, table: usize| {
                    format!(
                        "{}ivfpq neon {tables}nlist={nlist} m={m} nprobe={nprobe} rerank={rr} scanned_per_query={scanned:.1} \
                         table_entries={table}",
                        if control { "control " } else { "" }
                    )
                };
                let per_probe_ids = |q: &[f32]| idx.search(b, q, l2sq_neon, K, nprobe, rr);
                run_config_approx(&label("", per_probe), &r, K, fixed + per_probe as f64, per_probe_ids);
                if !(pairs && control) {
                    let per_query_ids = |q: &[f32]| idx.search_query_table_with(b, q, l2sq_neon, K, nprobe, rr, |_| true);
                    // Untimed: the fraction of queries whose top-k ids equal V-08's exactly.
                    let same = (0..qs.n()).filter(|&q| per_query_ids(qs.row(q)) == per_probe_ids(qs.row(q))).count();
                    let label_q = format!("{} ids_equal={:.4}", label("tables=per_query ", per_query), same as f64 / qs.n() as f64);
                    run_config_approx(&label_q, &r, K, fixed + per_query as f64, per_query_ids);
                }
            }
        }
    }
    end(&r);
    Ok(())
}
