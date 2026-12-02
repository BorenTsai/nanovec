//! V-15: write path and freshness for Flat / IVF / IVF-PQ / HNSW (workload in src/NOTES.md, "Write path").
//! Usage: fresh sift <n_base> <n_queries> <random|drift>
use nanovec::bench::{end, recall_at_k, run_config_approx, start, Counters, Rung};
use nanovec::data::{sample_ids, topk_among, Vecs};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::{l2sq_auto, l2sq_neon};
use nanovec::pq::{IvfPq, KSUB};
use std::time::Instant;

const K: usize = 10;
const EFC: usize = 200;
const PQ_M: usize = 16;

/// The indexes under test; `flat` is None in a control rebuild and above 100K (flat is exact either way).
struct Indexes {
    flat: Option<Ivf>,
    ivf: Ivf,
    pq: IvfPq,
    hnsw: Hnsw,
}

/// Fixed search settings, picked once at build time.
struct Settings {
    nlist: usize,
    nprobe: usize,
    pq_nprobe: usize,
    rerank: usize,
    ef: usize,
}

/// How a cell sees its indexes: rows they were built on, tombstone filter, index id → rung id, inserted nodes.
struct View<'a> {
    base: &'a Vecs<f32>,
    keep: &'a dyn Fn(u32) -> bool,
    map: &'a dyn Fn(u32) -> u32,
    ins: &'a dyn Fn(u32) -> bool,
}

/// Runs `f` once; returns its result and wall seconds.
fn secs<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let t = Instant::now();
    let x = f();
    (x, t.elapsed().as_secs_f64())
}

/// Mean recall@K of `search` against the rung's current (live-set) ground truth; untimed.
fn recall(r: &Rung, search: impl Fn(&[f32]) -> Vec<u32>) -> f64 {
    let qs = &r.queries;
    (0..qs.n()).map(|q| recall_at_k(&r.base, qs.row(q), &search(qs.row(q)), r.gt.row(q), K)).sum::<f64>() / qs.n() as f64
}

fn alive(dead: &[bool]) -> impl Fn(u32) -> bool + '_ {
    move |id| !dead[id as usize]
}

/// Smallest setting in `opts` whose recall reaches 0.95, as "<setting>"; else "<last>_target_missed".
fn pick(opts: &[usize], rec: impl Fn(usize) -> f64) -> (usize, &'static str) {
    opts.iter().find(|&&o| rec(o) >= 0.95).map_or((*opts.last().unwrap(), "_target_missed"), |&o| (o, ""))
}

/// Mean list rows per query at `nprobe`: (iterated, with `keep` true). IVF-Flat scores all; IVF-PQ only kept ones.
fn scan(ivf: &Ivf, r: &Rung, nprobe: usize, keep: &dyn Fn(u32) -> bool) -> (f64, f64) {
    let (qs, mut t) = (&r.queries, (0, 0));
    for q in 0..qs.n() {
        for l in ivf.probes(qs.row(q), l2sq_neon, nprobe) {
            let ids = ivf.ids[ivf.offsets[l]..ivf.offsets[l + 1]].iter().chain(&ivf.tails[l].ids);
            t = (t.0 + ivf.list_len(l), t.1 + ids.filter(|&&id| keep(id)).count());
        }
    }
    (t.0 as f64 / qs.n() as f64, t.1 as f64 / qs.n() as f64)
}

/// "min/median/max" rows per list: the skew fixed centroids pick up under inserts.
fn skew(ivf: &Ivf) -> String {
    let mut lens: Vec<usize> = (0..ivf.centroids.n()).map(|l| ivf.list_len(l)).collect();
    lens.sort_unstable();
    format!("{}/{}/{}", lens[0], lens[lens.len() / 2], lens[lens.len() - 1])
}

/// Bytes, list skew and one recall/cost line per index; first asserts (untimed) no result is a tombstone.
fn cells(tag: &str, at: &str, r: &Rung, dead: &[bool], s: &Settings, ix: &Indexes, v: &View) {
    let (hb, hu) = (ix.hnsw.bytes(), ix.hnsw.bytes_used(v.ins));
    let flat_b = ix.flat.as_ref().map_or("-".to_string(), |f| f.bytes().to_string());
    println!("{tag} bytes {at} flat={flat_b} ivf={} ivfpq={} hnsw={hb} hnsw_bytes_used={hu}", ix.ivf.bytes(), ix.pq.bytes());
    println!("{tag} lists {at} ivf_min_median_max={} ivfpq_min_median_max={}", skew(&ix.ivf), skew(&ix.pq.ivf));
    let cell = |label: String, touched: f64, f: &dyn Fn(&[f32]) -> Vec<u32>| {
        for q in 0..r.queries.n() {
            assert!(f(r.queries.row(q)).iter().all(|&id| !dead[id as usize]), "{label}: returned a tombstoned id");
        }
        run_config_approx(&format!("{tag} {label} {at}"), r, K, touched, f);
    };
    let mapped = |ids: Vec<u32>| ids.into_iter().map(v.map).collect::<Vec<u32>>();
    if let Some(flat) = &ix.flat {
        cell("index=flat".into(), 1.0, &|q| mapped(flat.search_with(q, l2sq_neon, K, 1, v.keep)));
    }
    let (sc, _) = scan(&ix.ivf, r, s.nprobe, v.keep);
    cell(format!("index=ivf nprobe={} scanned_per_query={sc:.1}", s.nprobe), sc + s.nlist as f64, &|q| {
        mapped(ix.ivf.search_with(q, l2sq_neon, K, s.nprobe, v.keep))
    });
    let ((sc, so), table) = (scan(&ix.pq.ivf, r, s.pq_nprobe, v.keep), (PQ_M * KSUB * s.pq_nprobe) as f64);
    let label = format!("index=ivfpq nprobe={} rerank={} scanned_per_query={sc:.1} scored_per_query={so:.1}", s.pq_nprobe, s.rerank);
    cell(label, so + s.nlist as f64 + table, &|q| mapped(ix.pq.search_with(v.base, q, l2sq_neon, K, s.pq_nprobe, s.rerank, v.keep)));
    let qs = &r.queries;
    let st = (0..qs.n()).map(|q| ix.hnsw.search_with(v.base, qs.row(q), K, s.ef, v.keep).1);
    let st = st.fold((0, 0), |a, x| (a.0 + x.hops, a.1 + x.dists));
    let (hops, dists) = (st.0 as f64 / qs.n() as f64, st.1 as f64 / qs.n() as f64);
    cell(format!("index=hnsw ef={} hops_per_query={hops:.1} dists_per_query={dists:.1}", s.ef), dists, &|q| {
        mapped(ix.hnsw.search_with(v.base, q, K, s.ef, v.keep).0)
    });
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let order = args.get(3).expect("usage: fresh sift <n> <nq> <random|drift>").clone();
    let mut r = start(&args[..3], K)?;
    let (n, d) = (r.base.n(), r.base.dim);
    let n0 = n / 2;
    let mut stream: Vec<u32> = sample_ids(n - n0, n - n0, 13).into_iter().map(|i| (n0 + i) as u32).collect();
    if order == "drift" {
        // Reorder all rows by distance to a far point: build on the nearest half, stream the rest outward.
        let far = vec![1000.0f32; d];
        let key: Vec<f32> = (0..n).map(|i| l2sq_auto(r.base.row(i), &far)).collect();
        let mut perm: Vec<usize> = (0..n).collect();
        perm.sort_by(|&a, &b| key[a].total_cmp(&key[b]));
        r.base = Vecs { dim: d, data: perm.iter().flat_map(|&i| r.base.row(i)).copied().collect() };
        stream = (n0 as u32..n as u32).collect();
    }
    let nlist = (n as f64).sqrt().round() as usize;
    let half = Vecs { dim: d, data: r.base.data[..n0 * d].to_vec() };
    let t = Instant::now();
    let mut ix = Indexes {
        // User decision (V-15 phase 2): no Flat above 100K, a known linear control (~0.5 GB, minutes per 1M process).
        flat: (n <= 100_000).then(|| Ivf::build(&half, 1, n0.min(64), 1, 7, l2sq_neon)),
        ivf: Ivf::build(&half, nlist, (64 * nlist).min(n0), 10, 7, l2sq_neon),
        pq: IvfPq::build(&half, nlist, PQ_M, (64 * KSUB).min(n0), 10, 7, l2sq_neon),
        hnsw: Hnsw::new(n, 16, 7, l2sq_neon),
    };
    for v in 0..n0 {
        ix.hnsw.insert(&r.base, v as u32, EFC);
    }
    drop(half);
    println!("build order={order} n0={n0} nlist={nlist} pq_m={PQ_M} hnsw_m=16 ef_construction={EFC} build_s={:.2}", t.elapsed().as_secs_f64());

    let mut dead = vec![true; n];
    dead[..n0].fill(false);
    let mut ins: Vec<bool> = dead.iter().map(|&x| !x).collect();
    let live_ids = |dead: &[bool]| (0..n as u32).filter(|&i| !dead[i as usize]).collect::<Vec<u32>>();
    let set_gt = |r: &mut Rung, dead: &[bool]| {
        let (live, qs) = (live_ids(dead), &r.queries);
        r.gt = Vecs { dim: K, data: (0..qs.n()).flat_map(|q| topk_among(&r.base, &live, qs.row(q), K)).collect() };
    };
    set_gt(&mut r, &dead);
    // Fixed settings: the smallest reaching recall 0.95 on the build-time live set.
    let probes = [1, 2, 4, 8, 16, 32, 64, 128];
    let (nprobe, m1) = pick(&probes, |p| recall(&r, |q| ix.ivf.search_with(q, l2sq_neon, K, p, alive(&dead))));
    // IVF-PQ re-rank by rung (architect, phase 2): at 1M, 40 caps recall at 0.882 (results/V-08/n1000000-1_run1.txt).
    let rerank = if n <= 100_000 { 40 } else { 160 };
    let pq_probes = [1, 2, 4, 8, 16, 32, 64, 128, 256];
    let (pq_nprobe, m2) = pick(&pq_probes, |p| recall(&r, |q| ix.pq.search_with(&r.base, q, l2sq_neon, K, p, rerank, alive(&dead))));
    let (ef, m3) = pick(&[10, 20, 40, 80, 160, 320, 640], |e| recall(&r, |q| ix.hnsw.search_with(&r.base, q, K, e, alive(&dead)).0));
    println!("settings ivf_nprobe={nprobe}{m1} pq_nprobe={pq_nprobe}{m2} pq_rerank={rerank} hnsw_ef={ef}{m3}");
    let s = Settings { nlist, nprobe, pq_nprobe, rerank, ef };

    let at = |dead: &[bool], phase: &str| format!("order={order} phase={phase} live={} per=query", dead.iter().filter(|&&x| !x).count());
    let fresh = |r: &Rung, ix: &Indexes, dead: &[bool], ins: &[bool], phase: &str| {
        let v = View { base: &r.base, keep: &alive(dead), map: &|id| id, ins: &|id| ins[id as usize] };
        cells("fresh", &at(dead, phase), r, dead, &s, ix, &v);
    };
    // Control: every index rebuilt on the live set (IVF centroids retrained; HNSW in a seeded shuffle), same settings.
    let control = |r: &Rung, dead: &[bool], phase: &str| {
        let live = live_ids(dead);
        let (sub, m) = (Vecs { dim: d, data: live.iter().flat_map(|&i| r.base.row(i as usize)).copied().collect() }, live.len());
        let (ivf, ivf_s) = secs(|| Ivf::build(&sub, nlist, (64 * nlist).min(m), 10, 7, l2sq_neon));
        let (pq, pq_s) = secs(|| IvfPq::build(&sub, nlist, PQ_M, (64 * KSUB).min(m), 10, 7, l2sq_neon));
        let (hnsw, hnsw_s) = secs(|| {
            let mut g = Hnsw::new(m, 16, 7, l2sq_neon);
            for v in sample_ids(m, m, 19) {
                g.insert(&sub, v as u32, EFC);
            }
            g
        });
        println!("control rebuild build_s order={order} phase={phase} live={m} ivf={ivf_s:.2} ivfpq={pq_s:.2} hnsw={hnsw_s:.2}");
        let ix = Indexes { flat: None, ivf, pq, hnsw };
        let v = View { base: &sub, keep: &|_| true, map: &|id| live[id as usize], ins: &|_| true };
        cells("control rebuild", &at(dead, phase), r, dead, &s, &ix, &v);
    };
    fresh(&r, &ix, &dead, &ins, "build");

    for step in 1..=5 {
        let batch = &stream[(step - 1) * (n - n0) / 5..step * (n - n0) / 5];
        let timed = |name: &str, f: &mut dyn FnMut(u32)| {
            let (c0, t) = (Counters::now(), Instant::now());
            for &v in batch {
                f(v);
            }
            let (ns, c) = (t.elapsed().as_nanos() as f64, Counters::now().since(c0));
            println!(
                "insert index={name} order={order} step={step} count={} ns_per_insert={:.1} cycles_per_insert={:.1} p_share={:.3}",
                batch.len(), ns / batch.len() as f64, c.cycles as f64 / batch.len() as f64, c.p_share()
            );
        };
        let b = &r.base;
        if let Some(flat) = ix.flat.as_mut() {
            timed("flat", &mut |v| flat.insert(v, b.row(v as usize), l2sq_neon));
        }
        timed("ivf", &mut |v| ix.ivf.insert(v, b.row(v as usize), l2sq_neon));
        timed("ivfpq", &mut |v| ix.pq.insert(v, b.row(v as usize), l2sq_neon));
        timed("hnsw", &mut |v| ix.hnsw.insert(b, v, EFC));
        for &v in batch {
            (dead[v as usize], ins[v as usize]) = (false, true);
        }
        set_gt(&mut r, &dead);
        fresh(&r, &ix, &dead, &ins, &format!("insert{step}"));
    }
    control(&r, &dead, "insert5");

    let del = sample_ids(n0, n0, 17);
    for pct in [10, 30, 50] {
        for &v in &del[..n0 * pct / 100] {
            dead[v] = true;
        }
        set_gt(&mut r, &dead);
        fresh(&r, &ix, &dead, &ins, &format!("delete{pct}"));
    }
    control(&r, &dead, "delete50");
    end(&r);
    Ok(())
}
