//! V-15: build Flat / IVF-Flat / IVF-PQ / HNSW on half a SIFT rung, stream the rest in 10% steps, tombstone 10/30/50%
//! of the initial rows; drift builds on the rows nearest a far point. Fresh-build controls after insert5 and delete50.
//! Usage: fresh sift <n_base> <n_queries> <random|drift>
use nanovec::bench::{end, recall_at_k, run_config_approx, start, Counters, Rung};
use nanovec::data::{sample_ids, topk_among, Vecs};
use nanovec::hnsw::Hnsw;
use nanovec::ivf::Ivf;
use nanovec::kernels::{l2sq_auto, l2sq_neon};
use nanovec::pq::IvfPq;
use std::time::Instant;

const K: usize = 10;
const EFC: usize = 200;
const RERANK: usize = 40;

struct Indexes {
    flat: Ivf,
    ivf: Ivf,
    pq: IvfPq,
    hnsw: Hnsw,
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

/// HNSW cell labelled with mean hops and distances per query (V-09's counters); `map` turns result ids into rung ids.
fn hnsw_cell(label: &str, r: &Rung, g: &Hnsw, base: &Vecs<f32>, ef: usize, keep: &dyn Fn(u32) -> bool, map: &dyn Fn(u32) -> u32) {
    let qs = &r.queries;
    let st = (0..qs.n()).map(|q| g.search_with(base, qs.row(q), K, ef, keep).1).fold((0, 0), |a, s| (a.0 + s.hops, a.1 + s.dists));
    let (hops, dists) = (st.0 as f64 / qs.n() as f64, st.1 as f64 / qs.n() as f64);
    run_config_approx(&format!("{label} hops_per_query={hops:.1} dists_per_query={dists:.1}"), r, K, dists, |q| {
        g.search_with(base, q, K, ef, keep).0.into_iter().map(map).collect()
    });
}

/// Mean list rows a query scans at `nprobe` (tombstoned rows included: they are still scored).
fn scanned(ivf: &Ivf, r: &Rung, nprobe: usize) -> f64 {
    let qs = &r.queries;
    (0..qs.n()).map(|q| ivf.scanned(qs.row(q), l2sq_neon, nprobe)).sum::<usize>() as f64 / qs.n() as f64
}

/// "min/median/max" rows per list: the skew fixed centroids pick up under inserts.
fn skew(ivf: &Ivf) -> String {
    let mut lens: Vec<usize> = (0..ivf.centroids.n()).map(|l| ivf.list_len(l)).collect();
    lens.sort_unstable();
    format!("{}/{}/{}", lens[0], lens[lens.len() / 2], lens[lens.len() - 1])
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
        let mut rows: Vec<&[f32]> = r.base.data.chunks_exact(d).collect();
        rows.sort_by(|a, b| l2sq_auto(a, &far).total_cmp(&l2sq_auto(b, &far)));
        r.base = Vecs { dim: d, data: rows.concat() };
        stream = (n0 as u32..n as u32).collect();
    }
    let nlist = (n as f64).sqrt().round() as usize;
    let half = Vecs { dim: d, data: r.base.data[..n0 * d].to_vec() };
    let t = Instant::now();
    let mut ix = Indexes {
        flat: Ivf::build(&half, 1, n0.min(64), 1, 7, l2sq_neon),
        ivf: Ivf::build(&half, nlist, (64 * nlist).min(n0), 10, 7, l2sq_neon),
        pq: IvfPq::build(&half, nlist, 16, (64 * 256).min(n0), 10, 7, l2sq_neon),
        hnsw: Hnsw::new(n, 16, 7, l2sq_neon),
    };
    for v in 0..n0 {
        ix.hnsw.insert(&r.base, v as u32, EFC);
    }
    drop(half);
    println!("build order={order} n0={n0} nlist={nlist} pq_m=16 hnsw_m=16 ef_construction={EFC} build_s={:.2}", t.elapsed().as_secs_f64());

    let (mut dead, mut live_n) = (vec![true; n], n0);
    dead[..n0].fill(false);
    let mut ins = dead.iter().map(|&x| !x).collect::<Vec<bool>>();
    let set_gt = |r: &mut Rung, dead: &[bool]| {
        let live: Vec<u32> = (0..n as u32).filter(|&i| !dead[i as usize]).collect();
        let qs = &r.queries;
        r.gt = Vecs { dim: K, data: (0..qs.n()).flat_map(|q| topk_among(&r.base, &live, qs.row(q), K)).collect() };
    };
    set_gt(&mut r, &dead);
    // Fixed settings: the smallest reaching recall 0.95 on the build-time live set.
    let probes = [1, 2, 4, 8, 16, 32, 64, 128];
    let (nprobe, m1) = pick(&probes, |p| recall(&r, |q| ix.ivf.search_with(q, l2sq_neon, K, p, alive(&dead))));
    let pq_probes = [1, 2, 4, 8, 16, 32, 64, 128, 256];
    let (pq_nprobe, m2) = pick(&pq_probes, |p| recall(&r, |q| ix.pq.search_with(&r.base, q, l2sq_neon, K, p, RERANK, alive(&dead))));
    let (ef, m3) = pick(&[10, 20, 40, 80, 160, 320, 640], |e| recall(&r, |q| ix.hnsw.search_with(&r.base, q, K, e, alive(&dead)).0));
    println!("settings ivf_nprobe={nprobe}{m1} pq_nprobe={pq_nprobe}{m2} pq_rerank={RERANK} hnsw_ef={ef}{m3}");

    let query_cells = |r: &Rung, ix: &Indexes, dead: &[bool], ins: &[bool], phase: &str, live_n: usize| {
        let at = format!("order={order} phase={phase} live={live_n} per=query");
        let bytes = [ix.flat.bytes(), ix.ivf.bytes(), ix.pq.bytes(), ix.hnsw.bytes()];
        let used = ix.hnsw.bytes_used(|v| ins[v as usize]);
        println!("bytes {at} flat={} ivf={} ivfpq={} hnsw={} hnsw_bytes_used={used}", bytes[0], bytes[1], bytes[2], bytes[3]);
        println!("lists {at} ivf_min_median_max={} ivfpq_min_median_max={}", skew(&ix.ivf), skew(&ix.pq.ivf));
        run_config_approx(&format!("fresh index=flat {at}"), r, K, 1.0, |q| ix.flat.search_with(q, l2sq_neon, K, 1, alive(dead)));
        let s = scanned(&ix.ivf, r, nprobe);
        run_config_approx(&format!("fresh index=ivf nprobe={nprobe} scanned_per_query={s:.1} {at}"), r, K, s + nlist as f64, |q| {
            ix.ivf.search_with(q, l2sq_neon, K, nprobe, alive(dead))
        });
        let s = scanned(&ix.pq.ivf, r, pq_nprobe);
        let label = format!("fresh index=ivfpq nprobe={pq_nprobe} rerank={RERANK} scanned_per_query={s:.1} {at}");
        run_config_approx(&label, r, K, s + nlist as f64, |q| {
            ix.pq.search_with(&r.base, q, l2sq_neon, K, pq_nprobe, RERANK, alive(dead))
        });
        hnsw_cell(&format!("fresh index=hnsw ef={ef} {at}"), r, &ix.hnsw, &r.base, ef, &alive(dead), &|id| id);
    };
    // Control: every index rebuilt on the live set (IVF centroids retrained; HNSW in a seeded shuffle), same settings.
    let control = |r: &Rung, dead: &[bool], phase: &str| {
        let live: Vec<u32> = (0..n as u32).filter(|&i| !dead[i as usize]).collect();
        let sub = Vecs { dim: d, data: live.iter().flat_map(|&i| r.base.row(i as usize)).copied().collect() };
        let (ivf, m) = (Ivf::build(&sub, nlist, (64 * nlist).min(live.len()), 10, 7, l2sq_neon), live.len());
        let pq = IvfPq::build(&sub, nlist, 16, (64 * 256).min(m), 10, 7, l2sq_neon);
        let mut hnsw = Hnsw::new(m, 16, 7, l2sq_neon);
        for v in sample_ids(m, m, 19) {
            hnsw.insert(&sub, v as u32, EFC);
        }
        let at = format!("order={order} phase={phase} live={m} per=query");
        let (hb, hu) = (hnsw.bytes(), hnsw.bytes_used(|_| true));
        println!("control rebuild bytes {at} ivf={} ivfpq={} hnsw={hb} hnsw_bytes_used={hu}", ivf.bytes(), pq.bytes());
        println!("control rebuild lists {at} ivf_min_median_max={} ivfpq_min_median_max={}", skew(&ivf), skew(&pq.ivf));
        let map = |id: u32| live[id as usize];
        let s = scanned(&ivf, r, nprobe);
        run_config_approx(&format!("control rebuild index=ivf nprobe={nprobe} scanned_per_query={s:.1} {at}"), r, K, s + nlist as f64, |q| {
            ivf.search(q, l2sq_neon, K, nprobe).into_iter().map(map).collect()
        });
        let s = scanned(&pq.ivf, r, pq_nprobe);
        let label = format!("control rebuild index=ivfpq nprobe={pq_nprobe} rerank={RERANK} scanned_per_query={s:.1} {at}");
        run_config_approx(&label, r, K, s + nlist as f64, |q| {
            pq.search(&sub, q, l2sq_neon, K, pq_nprobe, RERANK).into_iter().map(map).collect()
        });
        hnsw_cell(&format!("control rebuild index=hnsw ef={ef} {at}"), r, &hnsw, &sub, ef, &|_| true, &map);
    };
    query_cells(&r, &ix, &dead, &ins, "build", live_n);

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
        timed("flat", &mut |v| _ = ix.flat.insert(v, b.row(v as usize), l2sq_neon));
        timed("ivf", &mut |v| _ = ix.ivf.insert(v, b.row(v as usize), l2sq_neon));
        timed("ivfpq", &mut |v| ix.pq.insert(v, b.row(v as usize), l2sq_neon));
        timed("hnsw", &mut |v| ix.hnsw.insert(b, v, EFC));
        for &v in batch {
            (dead[v as usize], ins[v as usize]) = (false, true);
        }
        live_n += batch.len();
        set_gt(&mut r, &dead);
        query_cells(&r, &ix, &dead, &ins, &format!("insert{step}"), live_n);
    }
    control(&r, &dead, "insert5");

    let del = sample_ids(n0, n0, 17);
    for pct in [10, 30, 50] {
        for &v in &del[..n0 * pct / 100] {
            dead[v] = true;
        }
        live_n = dead.iter().filter(|&&x| !x).count();
        set_gt(&mut r, &dead);
        query_cells(&r, &ix, &dead, &ins, &format!("delete{pct}"), live_n);
    }
    control(&r, &dead, "delete50");
    end(&r);
    Ok(())
}
