//! V-14: one thread scores n rows against one query in three access patterns × kernels × (one-at-a-time | batched).
//! Plus a cache-resident control of the dependent walk (first 2,048 rows). Usage: access sift <n> | access syn <n> <dim>
use nanovec::access::{contiguous, dependent, random, BATCH};
use nanovec::bench::{counter_fields, end, join, reps, start};
use nanovec::data::{sample_ids, Vecs};
use nanovec::kernels::{l2sq_neon, l2sq_scalar, Kernel};
use std::hint::black_box;
use std::time::Instant;

const L2_ROWS: usize = 2048;

fn main() -> std::io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    args.insert(2, "1".into()); // one query is enough: every cell scores the same n rows
    let r = start(&args, 10)?;
    let (b, q, n, d) = (&r.base, r.queries.row(0), r.base.n(), r.base.dim);
    let perm = sample_ids(n, n, 11);
    // Control: the same walk over the first 2,048 rows (1 MB at d=128; 6 MB at d=768, at the edge of L2),
    // so hash + udiv + call + L2 hits without DRAM misses.
    let small = Vecs { dim: d, data: b.data[..L2_ROWS.min(n) * d].to_vec() };
    for (kn, f) in [("scalar", l2sq_scalar as Kernel), ("neon", l2sq_neon)] {
        let cells: [(&str, usize, &dyn Fn() -> f64); 6] = [
            ("contiguous", 1, &|| contiguous(b, q, f, 1)),
            ("contiguous", BATCH, &|| contiguous(b, q, f, BATCH)),
            ("random", 1, &|| random(b, &perm, q, f, 1)),
            ("random", BATCH, &|| random(b, &perm, q, f, BATCH)),
            ("dependent", 1, &|| dependent(b, q, f, 0, n)),
            ("dependent_l2", 1, &|| dependent(&small, q, f, 0, n)),
        ];
        for (pattern, batch, cell) in cells {
            let (passes, ns, cs) = reps(|p| {
                let t = Instant::now();
                for _ in 0..p {
                    black_box(cell());
                }
                let s = t.elapsed().as_secs_f64();
                (s, s * 1e9 / (p * n) as f64)
            });
            let c = counter_fields(&cs, (passes * n) as f64, "row");
            let rows = if pattern == "dependent_l2" { small.n() } else { n };
            println!("{pattern} {kn} batch={batch} d={d} n={n} rows={rows} passes={passes} ns_per_row={} {c}", join(&ns));
        }
    }
    end(&r);
    Ok(())
}
