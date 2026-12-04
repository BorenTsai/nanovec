//! V-20: one thread prices filter primitives with one query: predicates over an attribute column, then exact top-k
//! scans of only the matching rows, contiguous or scattered. Usage: filter sift <n> | filter syn <n> <dim>
use nanovec::bench::{counter_fields, end, join, reps, start};
use nanovec::filter::{
    bitmap_branchless, bitmap_branchy, category_column, cluster_by, scan_bitmap, scan_selvec, select_branchless,
    select_branchy, ts_column, window,
};
use std::hint::black_box;
use std::time::Instant;

const K: usize = 10;
const ONE_IN: [usize; 4] = [2, 10, 100, 1000]; // selectivity 50 / 10 / 1 / 0.1%

/// Times `pass` with `bench::reps` and prints `label` with ns and cycles per row, for `rows` rows per pass.
fn cell(label: &str, rows: usize, mut pass: impl FnMut()) {
    let (passes, ns, cs) = reps(|p| {
        let t = Instant::now();
        for _ in 0..p {
            pass();
        }
        let s = t.elapsed().as_secs_f64();
        (s, s * 1e9 / (p * rows) as f64)
    });
    println!("{label} passes={passes} ns_per_row={} {}", join(&ns), counter_fields(&cs, (passes * rows) as f64, "row"));
}

/// The four predicate primitives over `col`; a row is one column value evaluated.
fn predicates<T: Copy>(label: &str, col: &[T], keep: impl Fn(T) -> bool + Copy) {
    let (n, mut sel, mut bits) = (col.len(), vec![0u32; col.len()], vec![0u64; col.len().div_ceil(64)]);
    cell(&format!("{label} out=selvec kind=branchy"), n, || {
        black_box(select_branchy(col, keep, black_box(&mut sel)));
    });
    cell(&format!("{label} out=selvec kind=branchless"), n, || {
        black_box(select_branchless(col, keep, black_box(&mut sel)));
    });
    cell(&format!("{label} out=bitmap kind=branchy"), n, || bitmap_branchy(col, keep, black_box(&mut bits)));
    cell(&format!("{label} out=bitmap kind=branchless"), n, || bitmap_branchless(col, keep, black_box(&mut bits)));
}

fn main() -> std::io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    args.insert(2, "1".into()); // one query: every pass below covers the same rows whatever the query
    let r = start(&args, K)?;
    let (b, q, n, d, f) = (&r.base, r.queries.row(0), r.base.n(), r.base.dim, black_box(r.kernel));
    let (ts, cat) = (ts_column(n, 21), category_column(n, 22));
    predicates(&format!("predicate col=category selectivity=6.25% n={n}"), &cat, |c| c == 3);
    for w in ONE_IN {
        predicates(&format!("predicate col=ts selectivity={}% n={n}", 100.0 / w as f64), &ts, window(0, w));
    }
    // Contiguous: rows in ts order with an id map, so a window is one block. Scattered: the base as loaded.
    let (cb, cids) = cluster_by(b, &ts);
    let cts: Vec<u32> = cids.iter().map(|&i| ts[i as usize]).collect();
    let id0: Vec<u32> = (0..n as u32).collect();
    let mut buf = vec![0u32; n];
    for w in ONE_IN {
        for (layout, base, ids, col) in [("contiguous", &cb, &cids, &cts), ("scattered", b, &id0, &ts)] {
            // A pass is w queries, one per window, so every row matches once per pass, as V-14's cells read all rows.
            let sels: Vec<Vec<u32>> = (0..w)
                .map(|j| {
                    let m = select_branchless(col, window(j, w), &mut buf);
                    buf[..m].to_vec()
                })
                .collect();
            let bitmaps: Vec<Vec<u64>> = (0..w)
                .map(|j| {
                    let mut bits = vec![0u64; n.div_ceil(64)];
                    bitmap_branchless(col, window(j, w), &mut bits);
                    bits
                })
                .collect();
            let per_query = n as f64 / w as f64;
            let label = format!("layout={layout} selectivity={}% d={d} n={n} matches_per_query={per_query}", 100.0 / w as f64);
            cell(&format!("scan via=selvec {label}"), n, || {
                for s in &sels {
                    black_box(scan_selvec(base, ids, s, q, f, K));
                }
            });
            cell(&format!("scan via=bitmap {label}"), n, || {
                for bits in &bitmaps {
                    black_box(scan_bitmap(base, ids, bits, q, f, K));
                }
            });
        }
    }
    end(&r);
    Ok(())
}
