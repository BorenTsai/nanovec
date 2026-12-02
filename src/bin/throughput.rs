//! V-10: queries per second of one index at its 1M configs for recall 0.95 and 0.99, shared read-only by T threads.
//! Usage: throughput sift <n> <nq> <flat|ivf|ivfpq|hnsw> <threads>[,<threads>..] [secs]; secs: sustained 5 s windows.
use nanovec::bench::{counter_fields, end, join, mean_recall, parallel, reps, start, Counters, Rung};
use nanovec::exec::vectorized;
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::l2sq_neon;
use nanovec::pq::{IvfPq, KSUB};
use std::hint::black_box;
use std::time::{Duration, Instant};

const K: usize = 10;
const ITERS: usize = 10;
const WINDOW: Duration = Duration::from_secs(5);
const REST: Duration = Duration::from_secs(120); // before each sustained run: enough after 300 s of load (V-12)

/// REPS reps at `t` threads after `bench::reps`' warm-up; prints QPS, GB/s and per-thread GHz per rep.
fn burst(at: &str, t: usize, nq: usize, bytes: f64, work: &(impl Fn(usize) + Sync)) {
    let (passes, secs, cs) = reps(|p| {
        let start = Instant::now();
        parallel(t, p * nq, None, work);
        let s = start.elapsed().as_secs_f64();
        (s, s)
    });
    let qps: Vec<f64> = secs.iter().map(|s| (passes * nq) as f64 / s).collect();
    let gbs: Vec<f64> = qps.iter().map(|q| q * bytes / 1e9).collect();
    let ghz: Vec<f64> = cs.iter().zip(&secs).map(|(c, s)| c.cycles as f64 / (s * 1e9 * t as f64)).collect();
    let counters = counter_fields(&cs, (passes * nq) as f64, "query");
    println!("{at} passes={passes} qps={} gb_per_s={} ghz_per_thread={} {counters}", join(&qps), join(&gbs), join(&ghz));
}

/// After REST, `secs` of 5 s windows at `t` threads; one line per window in V-12's stream format, so
/// `scripts/v12-stream-minutes.py` reads it (`kernel` = this cell, `ghz` = per-thread GHz).
fn sustained(at: &str, t: usize, secs: u64, bytes: f64, work: &(impl Fn(usize) + Sync)) {
    std::thread::sleep(REST);
    let (t0, cell) = (Instant::now(), at.replace(' ', "/").replace('=', ":"));
    while t0.elapsed().as_secs() < secs {
        let (before, start) = (Counters::now(), Instant::now());
        let done = parallel(t, usize::MAX, Some(start + WINDOW), work);
        let (c, s) = (Counters::now().since(before), start.elapsed().as_secs_f64());
        println!(
            "t={:.1} kernel={cell} queries={done} qps={:.1} gb_per_s={:.2} ghz={:.3} p_share={:.3}",
            t0.elapsed().as_secs_f64(),
            done as f64 / s,
            done as f64 * bytes / s / 1e9,
            c.cycles as f64 / (s * 1e9 * t as f64),
            c.p_share()
        );
    }
}

/// Recall over all queries, then burst runs (sustained with `secs`) at each thread count in `ts`, query i on row
/// i mod nq. `bytes` is the index data one query reads, for GB/s.
fn cell(r: &Rung, ts: &[usize], secs: Option<u64>, label: &str, bytes: f64, search: impl Fn(&[f32]) -> Vec<u32> + Sync) {
    let (qs, nq, recall) = (&r.queries, r.queries.n(), mean_recall(r, K, &search));
    let work = |i: usize| {
        black_box(search(black_box(qs.row(i % nq))));
    };
    for &t in ts {
        let at = format!("{label} threads={t} recall{K}={recall:.6}");
        match secs {
            None => burst(&at, t, nq, bytes, &work),
            Some(s) => sustained(&at, t, s, bytes, &work),
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: throughput sift <n> <nq> <flat|ivf|ivfpq|hnsw> <threads>[,<threads>..] [secs]";
    assert!(args.len() >= 5 && args[0] == "sift", "{usage}");
    let ts: Vec<usize> = args[4].split(',').map(|t| t.parse().expect(usage)).collect();
    let secs: Option<u64> = args.get(5).map(|s| s.parse().expect(usage));
    let r = start(&args[..3], K)?;
    let (b, qs, n) = (&r.base, &r.queries, r.base.n());
    let row = (4 * b.dim) as f64;
    let mean = |f: &dyn Fn(&[f32]) -> f64| (0..qs.n()).map(|q| f(qs.row(q))).sum::<f64>() / qs.n() as f64;
    match args[3].as_str() {
        "flat" => {
            let search = |q: &[f32]| vectorized::search(b, q, l2sq_neon, K, 1024);
            cell(&r, &ts, secs, "flat vectorized neon batch=1024", n as f64 * row, search);
        }
        "ivf" => {
            let (nlist, t) = ((4.0 * (n as f64).sqrt()).round() as usize, Instant::now()); // V-07's 4√n
            let idx = Ivf::build(b, nlist, (64 * nlist).min(n), ITERS, 7, l2sq_neon);
            println!("build ivf nlist={nlist} build_s={:.2} index_bytes={}", t.elapsed().as_secs_f64(), idx.bytes());
            for nprobe in [64, 128] {
                let scanned = mean(&|q| idx.scanned(q, l2sq_neon, nprobe) as f64);
                let label = format!("ivf neon nlist={nlist} nprobe={nprobe} scanned_per_query={scanned:.1}");
                let bytes = scanned * (row + 4.0) + nlist as f64 * row;
                cell(&r, &ts, secs, &label, bytes, |q| idx.search(q, l2sq_neon, K, nprobe));
            }
        }
        "ivfpq" => {
            let nlist = (n as f64).sqrt().round() as usize; // V-08's √n
            for (m, nprobe, rerank) in [(8, 64, 640), (16, 64, 640)] {
                let t = Instant::now();
                let idx = IvfPq::build(b, nlist, m, (64 * KSUB).min(n), ITERS, 7, l2sq_neon);
                println!("build ivfpq nlist={nlist} m={m} build_s={:.2} index_bytes={}", t.elapsed().as_secs_f64(), idx.bytes());
                let scanned = mean(&|q| idx.ivf.scanned(q, l2sq_neon, nprobe) as f64);
                let label = format!("ivfpq neon nlist={nlist} m={m} nprobe={nprobe} rerank={rerank} scanned_per_query={scanned:.1}");
                let bytes = scanned * (m + 4) as f64 + (nlist + rerank) as f64 * row;
                cell(&r, &ts, secs, &label, bytes, |q| idx.search(b, q, l2sq_neon, K, nprobe, rerank));
            }
        }
        "hnsw" => {
            let t = Instant::now();
            let mut g = Hnsw::build(b, 32, 200, 7, l2sq_neon); // V-09's M = 32, efConstruction 200
            println!("build hnsw m=32 ef_construction=200 build_s={:.2} adjacency_bytes={}", t.elapsed().as_secs_f64(), g.bytes());
            let prefetches: &[bool] = if secs.is_some() { &[true] } else { &[false, true] }; // sustained: on only (architect)
            for ef in [40, 80] {
                for &prefetch in prefetches {
                    g.prefetch = prefetch;
                    let (hops, dists) = g.mean_stats(b, qs, K, ef, |_| true);
                    let label = format!("hnsw neon m=32 ef={ef} prefetch={} hops_per_query={hops:.1} dists_per_query={dists:.1}", prefetch as u8);
                    cell(&r, &ts, secs, &label, dists * row, |q| g.search(b, q, K, ef).0);
                }
            }
        }
        _ => panic!("{usage}"),
    }
    end(&r);
    Ok(())
}
