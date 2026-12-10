//! V-20: one thread prices filter primitives with one query: predicates over an attribute column, then exact top-k
//! scans of only the matching rows, contiguous or scattered. Usage: filter sift <n> | filter syn <n> <dim>
use nanovec::bench::{end, row_cell, start};
use nanovec::data::sample_ids;
use nanovec::filter::{
    bitmap_branchless, bitmap_branchy, category_column, cluster_by, scan_bitmap, scan_selvec, scan_selvec_touching,
    select_branchless, select_branchy, ts_column, window,
};
use std::hint::black_box;

const K: usize = 10;
const ONE_IN: [usize; 4] = [2, 10, 100, 1000]; // selectivity 50 / 10 / 1 / 0.1%

/// The four predicate primitives over `col`; a row is one column value evaluated.
fn predicates<T: Copy>(label: &str, col: &[T], keep: impl Fn(T) -> bool + Copy) {
    let (n, mut sel, mut bits) = (col.len(), vec![0u32; col.len()], vec![0u64; col.len().div_ceil(64)]);
    let label = format!("{label} matches={}", select_branchless(col, keep, &mut sel));
    row_cell(&format!("{label} out=selvec kind=branchy"), n, || {
        black_box(select_branchy(col, keep, black_box(&mut sel)));
    });
    row_cell(&format!("{label} out=selvec kind=branchless"), n, || {
        black_box(select_branchless(col, keep, black_box(&mut sel)));
    });
    row_cell(&format!("{label} out=bitmap kind=branchy"), n, || bitmap_branchy(col, keep, black_box(&mut bits)));
    row_cell(&format!("{label} out=bitmap kind=branchless"), n, || bitmap_branchless(col, keep, black_box(&mut bits)));
}

fn main() -> std::io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    args.insert(2, "1".into()); // one query: every pass below covers the same rows whatever the query
    let r = start(&args, K)?;
    let (b, q, n, d, f) = (&r.base, r.queries.row(0), r.base.n(), r.base.dim, black_box(r.kernel));
    let (ts, cat) = (ts_column(n, 21), category_column(n, 22));
    predicates(&format!("predicate col=category selectivity=6.25% n={n}"), &cat, |c| c == 3);
    for of in ONE_IN {
        predicates(&format!("predicate col=ts selectivity={}% n={n}", 100.0 / of as f64), &ts, window(0, of, n));
    }
    // Contiguous: rows in ts order with an id map, so a window is one block. Scattered: the base as loaded.
    let (cb, cids, cts) = cluster_by(b, &ts);
    let id0: Vec<u32> = (0..n as u32).collect();
    let mut buf = vec![0u32; n];
    for of in ONE_IN {
        // A pass is one query per window, in a seeded order: every row matches once, and blocks are not swept in order.
        let order = sample_ids(of, of, 23);
        for (layout, base, ids, col) in [("contiguous", &cb, &cids, &cts), ("scattered", b, &id0, &ts)] {
            let sels: Vec<Vec<u32>> = order
                .iter()
                .map(|&j| {
                    let m = select_branchless(col, window(j, of, n), &mut buf);
                    buf[..m].to_vec()
                })
                .collect();
            let bitmaps: Vec<Vec<u64>> = order
                .iter()
                .map(|&j| {
                    let mut bits = vec![0u64; n.div_ceil(64)];
                    bitmap_branchless(col, window(j, of, n), &mut bits);
                    bits
                })
                .collect();
            let per_query = n as f64 / of as f64;
            let label = format!("layout={layout} selectivity={}% d={d} n={n} matches_per_query={per_query}", 100.0 / of as f64);
            row_cell(&format!("scan via=selvec {label}"), n, || {
                for s in &sels {
                    black_box(scan_selvec(base, ids, s, q, f, K));
                }
            });
            row_cell(&format!("scan via=bitmap {label}"), n, || {
                for bits in &bitmaps {
                    black_box(scan_bitmap(base, ids, bits, q, f, K));
                }
            });
            if layout == "scattered" && of <= 10 {
                // Control: does loading the skipped rows, as the bitmap scan's wrong path may, close the gap?
                row_cell(&format!("scan via=selvec_touching {label}"), n, || {
                    for s in &sels {
                        black_box(scan_selvec_touching(base, ids, s, q, f, K));
                    }
                });
            }
        }
    }
    end(&r);
    Ok(())
}
