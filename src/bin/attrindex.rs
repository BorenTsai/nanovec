//! V-22: one thread prices attribute indexes against V-20's column scan: finding a filter's matches, pre-filter end
//! to end (find + exact scan), build, memory and insert. Usage: attrindex sift <n> | attrindex syn <n> <dim>
use nanovec::bench::{end, row_cell, start, Rung};
use nanovec::data::{sample_ids, splitmix64};
use nanovec::filter::{
    category_column, posting_lists, scan_selvec, select_bits, select_branchless, select_branchy, ts_column,
    value_bitmaps, window, window_range, Sorted,
};
use std::hint::black_box;

const K: usize = 10;
const CATS: usize = 16;
const ONE_IN: [usize; 5] = [2, 10, 100, 1000, 10000]; // V-21's selectivities 50 / 10 / 1 / 0.1 / 0.01%
const INSERTS: usize = 1000; // sorted-index inserts per pass, into one fresh clone

/// Times `find` (it writes a query's selection vector to `buf` and returns its length) alone, then followed by V-20's
/// exact scan of those rows in the base as loaded. A pass is `queries`, whose matches cover the n rows once.
fn find_and_scan(
    label: &str, r: &Rung, id0: &[u32], queries: &[usize], buf: &mut [u32], find: impl Fn(usize, &mut [u32]) -> usize,
) {
    let (b, q, n, f) = (&r.base, r.queries.row(0), r.base.n(), black_box(r.kernel));
    row_cell(&format!("find {label}"), n, || {
        for &j in queries {
            black_box(find(j, black_box(&mut *buf)));
        }
    });
    row_cell(&format!("prefilter {label} d={}", b.dim), n, || {
        for &j in queries {
            let m = find(j, buf);
            black_box(scan_selvec(b, id0, &buf[..m], q, f, K));
        }
    });
}

fn main() -> std::io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    args.insert(2, "1".into()); // one query: every pass below covers the same rows whatever the query
    let r = start(&args, K)?;
    let (b, q, n, d, f) = (&r.base, r.queries.row(0), r.base.n(), r.base.dim, black_box(r.kernel));
    let (ts, cat) = (ts_column(n, 21), category_column(n, 22)); // V-20's attributes
    let id0: Vec<u32> = (0..n as u32).collect(); // V-20's scattered layout: the base as loaded
    let (mut lists, mut bitmaps, sorted) = (posting_lists(&cat, CATS), value_bitmaps(&cat, CATS), Sorted::build(&ts));
    let posting_bytes: usize = lists.iter().map(|l| 4 * l.capacity()).sum();
    let sorted_bytes = 4 * (sorted.keys.capacity() + sorted.ids.capacity());
    let bitmap_bytes: usize = bitmaps.iter().map(|w| 8 * w.capacity()).sum();
    for (index, col, bytes) in
        [("posting", "category", posting_bytes), ("bitmaps", "category", bitmap_bytes), ("sorted", "ts", sorted_bytes)]
    {
        println!("memory index={index} col={col} n={n} bytes={bytes} bytes_per_row={:.3}", bytes as f64 / n as f64);
    }
    let mut buf = vec![0u32; n];

    // category = v (6.25% each): a pass is one query per value, in a seeded order. A posting list is a selvec.
    let vals = sample_ids(CATS, CATS, 23);
    let label = format!("col=category selectivity=6.25% n={n} matches_per_query={}", n as f64 / CATS as f64);
    let eq = |v: usize| move |c: u8| c as usize == v;
    find_and_scan(&format!("via=column kind=branchy {label}"), &r, &id0, &vals, &mut buf, |v, out| {
        select_branchy(&cat, eq(v), out)
    });
    find_and_scan(&format!("via=column kind=branchless {label}"), &r, &id0, &vals, &mut buf, |v, out| {
        select_branchless(&cat, eq(v), out)
    });
    find_and_scan(&format!("via=bitmap {label}"), &r, &id0, &vals, &mut buf, |v, out| select_bits(&bitmaps[v], out));
    row_cell(&format!("prefilter via=posting {label} d={d}"), n, || {
        for &v in &vals {
            black_box(scan_selvec(b, &id0, &lists[v], q, f, K));
        }
    });

    // ts in a window: a pass is one query per window, in a seeded order, as in V-20.
    for of in ONE_IN {
        let order = sample_ids(of, of, 23);
        let (pct, per_query) = (100.0 / of as f64, n as f64 / of as f64);
        let label = format!("col=ts selectivity={pct}% n={n} matches_per_query={per_query}");
        if n / of < K {
            println!("skip {label}: fewer matching rows than k, as in V-21");
            continue;
        }
        find_and_scan(&format!("via=column kind=branchy {label}"), &r, &id0, &order, &mut buf, |j, out| {
            select_branchy(&ts, window(j, of, n), out)
        });
        find_and_scan(&format!("via=column kind=branchless {label}"), &r, &id0, &order, &mut buf, |j, out| {
            select_branchless(&ts, window(j, of, n), out)
        });
        find_and_scan(&format!("via=sorted {label}"), &r, &id0, &order, &mut buf, |j, out| {
            let (lo, hi) = window_range(j, of, n);
            sorted.select(lo, hi, out)
        });
        // The run itself, in ts order: no copy and no sort, but the scan visits the rows in random id order.
        row_cell(&format!("prefilter via=sorted_run {label} d={d}"), n, || {
            for &j in &order {
                let (lo, hi) = window_range(j, of, n);
                black_box(scan_selvec(b, &id0, sorted.run(lo, hi), q, f, K));
            }
        });
    }

    // Builds from the column; a posting-list or bitmap build is n inserts in id order (bitmaps allocated first).
    row_cell(&format!("index_build index=posting col=category n={n}"), n, || {
        black_box(posting_lists(black_box(&cat), CATS));
    });
    row_cell(&format!("index_build index=bitmaps col=category n={n}"), n, || {
        black_box(value_bitmaps(black_box(&cat), CATS));
    });
    row_cell(&format!("index_build index=sorted col=ts n={n}"), n, || {
        black_box(Sorted::build(black_box(&ts)));
    });

    // Inserts of rows n..2n: appended to the posting lists (then truncated back), or set in bitmaps grown ahead.
    let new_cat = category_column(n, 24);
    let lens: Vec<usize> = lists.iter().map(Vec::len).collect();
    row_cell(&format!("insert index=posting col=category n={n}"), n, || {
        for (i, &c) in new_cat.iter().enumerate() {
            lists[c as usize].push((n + i) as u32);
        }
        black_box(&mut lists);
        lists.iter_mut().zip(&lens).for_each(|(l, &len)| l.truncate(len));
    });
    bitmaps.iter_mut().for_each(|w| w.resize((2 * n).div_ceil(64), 0));
    row_cell(&format!("insert index=bitmaps col=category n={n}"), n, || {
        for (i, &c) in new_cat.iter().enumerate() {
            let id = n + i;
            bitmaps[c as usize][id / 64] |= 1 << (id % 64);
        }
        black_box(&mut bitmaps);
    });
    // Seeded ts in 0..n, so each insert shifts the tail of both arrays, about half of them.
    let mut x = 25;
    let new_ts: Vec<u32> = (0..INSERTS).map(|_| (splitmix64(&mut x) % n as u64) as u32).collect();
    row_cell(&format!("insert index=sorted col=ts n={n} inserts_per_clone={INSERTS}"), INSERTS, || {
        let mut s = sorted.clone();
        for (i, &t) in new_ts.iter().enumerate() {
            s.insert(t, (n + i) as u32);
        }
        black_box(s);
    });
    end(&r);
    Ok(())
}
