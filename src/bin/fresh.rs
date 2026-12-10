//! V-15/V-19/V-27: write path and freshness for Flat / IVF / IVF-PQ / HNSW (workload in src/NOTES.md, "Write path").
//! Usage: fresh sift <n_base> <n_queries> <random|drift|holdout>
use nanovec::bench::{end, mean_recall, once, pick, recall_at_k, run_config_approx, start, time_inserts, Rung};
use nanovec::data::{ground_truth_among, sample_ids, Vecs};
use nanovec::hnsw::{Hnsw, EF_SWEEP};
use nanovec::ivf::{holdout, Ivf};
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

/// Fixed for the run: search settings picked at build time, and which queries are B queries.
struct Settings {
    nlist: usize,
    nprobe: usize,
    pq_nprobe: usize,
    rerank: usize,
    ef: usize,
    /// Most of the query's exact top-K over all rows (the live set after insert5) is streamed rows (V-19).
    b: Vec<bool>,
}

/// How a cell sees its indexes: rows they were built on, tombstone filter, index id → rung id, inserted nodes.
struct View<'a> {
    base: &'a Vecs<f32>,
    keep: &'a dyn Fn(u32) -> bool,
    map: &'a dyn Fn(u32) -> u32,
    ins: &'a dyn Fn(u32) -> bool,
}

fn alive(dead: &[bool]) -> impl Fn(u32) -> bool + '_ {
    move |id| !dead[id as usize]
}

/// List rows query `q` visits at `nprobe`: (iterated, with `keep` true). IVF-Flat scores all; IVF-PQ only kept ones.
fn scan(ivf: &Ivf, q: &[f32], nprobe: usize, keep: &dyn Fn(u32) -> bool) -> (f64, f64) {
    let mut t = (0, 0);
    for l in ivf.probes(q, l2sq_neon, nprobe) {
        let ids = ivf.ids[ivf.offsets[l]..ivf.offsets[l + 1]].iter().chain(&ivf.tails[l].ids);
        t = (t.0 + ivf.list_len(l), t.1 + ids.filter(|&&id| keep(id)).count());
    }
    (t.0 as f64, t.1 as f64)
}

/// Mean of `x(q)` over [all queries, B queries, the rest] (V-19).
fn means(b: &[bool], x: impl Fn(usize) -> f64) -> [f64; 3] {
    let (mut sum, mut cnt) = ([0.0; 3], [0.0; 3]);
    for (q, &bq) in b.iter().enumerate() {
        let v = x(q);
        for g in [0, if bq { 1 } else { 2 }] {
            (sum[g], cnt[g]) = (sum[g] + v, cnt[g] + 1.0);
        }
    }
    [sum[0] / cnt[0], sum[1] / cnt[1], sum[2] / cnt[2]]
}

/// Bytes, list skew and one recall/cost line per index; first, untimed, asserts no result is a tombstone
/// and splits recall and work into B queries and the rest.
fn cells(tag: &str, at: &str, r: &Rung, dead: &[bool], s: &Settings, ix: &Indexes, v: &View) {
    let (hb, hu) = (ix.hnsw.bytes(), ix.hnsw.bytes_used(v.ins));
    let flat_b = ix.flat.as_ref().map_or("-".to_string(), |f| f.bytes().to_string());
    println!("{tag} bytes {at} flat={flat_b} ivf={} ivfpq={} hnsw={hb} hnsw_bytes_used={hu}", ix.ivf.bytes(), ix.pq.bytes());
    println!("{tag} lists {at} ivf_min_median_max={} ivfpq_min_median_max={}", ix.ivf.skew(), ix.pq.ivf.skew());
    let qr = |q: usize| r.queries.row(q);
    let cell = |label: String, touched: f64, f: &dyn Fn(&[f32]) -> Vec<u32>| {
        let [_, rb, rr] = means(&s.b, |q| {
            let ids = f(qr(q));
            assert!(ids.iter().all(|&id| !dead[id as usize]), "{label}: returned a tombstoned id");
            recall_at_k(&r.base, qr(q), &ids, r.gt.row(q), K, r.kernel)
        });
        run_config_approx(&format!("{tag} {label} recall{K}_b={rb:.6} recall{K}_rest={rr:.6} {at}"), r, K, touched, f);
    };
    let mapped = |ids: Vec<u32>| ids.into_iter().map(v.map).collect::<Vec<u32>>();
    if let Some(flat) = &ix.flat {
        cell("index=flat".into(), 1.0, &|q| mapped(flat.search_with(q, l2sq_neon, K, 1, v.keep)));
    }
    let [sc, sb, sr] = means(&s.b, |q| scan(&ix.ivf, qr(q), s.nprobe, v.keep).0);
    cell(format!("index=ivf nprobe={} scanned_per_query={sc:.1} scanned_b={sb:.1} scanned_rest={sr:.1}", s.nprobe), sc + s.nlist as f64, &|q| {
        mapped(ix.ivf.search_with(q, l2sq_neon, K, s.nprobe, v.keep))
    });
    let pq: Vec<(f64, f64)> = (0..s.b.len()).map(|q| scan(&ix.pq.ivf, qr(q), s.pq_nprobe, v.keep)).collect();
    let (sc, [so, ob, or]) = (means(&s.b, |q| pq[q].0)[0], means(&s.b, |q| pq[q].1));
    let label = format!(
        "index=ivfpq nprobe={} rerank={} scanned_per_query={sc:.1} scored_per_query={so:.1} scored_b={ob:.1} scored_rest={or:.1}",
        s.pq_nprobe, s.rerank
    );
    let table = (PQ_M * KSUB * s.pq_nprobe) as f64;
    cell(label, so + s.nlist as f64 + table, &|q| mapped(ix.pq.search_with(v.base, q, l2sq_neon, K, s.pq_nprobe, s.rerank, v.keep)));
    let st: Vec<_> = (0..s.b.len()).map(|q| ix.hnsw.search_with(v.base, qr(q), K, s.ef, v.keep).1).collect();
    let (hops, [dists, db, dr]) = (means(&s.b, |q| st[q].hops as f64)[0], means(&s.b, |q| st[q].dists as f64));
    let label = format!("index=hnsw ef={} hops_per_query={hops:.1} dists_per_query={dists:.1} dists_b={db:.1} dists_rest={dr:.1}", s.ef);
    cell(label, dists, &|q| mapped(ix.hnsw.search_with(v.base, q, K, s.ef, v.keep).0));
}

/// V-27: mean ‖v − c‖ and PQ error ‖v − c − decoded code‖ over [A rows (id < n0), B rows], built and inserted.
fn residuals(ix: &IvfPq, base: &Vecs<f32>, n0: usize) -> [f64; 4] {
    let (m, ds) = (ix.pq.m, ix.pq.dsub);
    let (mut sum, mut cnt) = ([0.0; 4], [0.0; 2]);
    for l in 0..ix.ivf.centroids.n() {
        let (lo, hi, tail) = (ix.ivf.offsets[l], ix.ivf.offsets[l + 1], &ix.ivf.tails[l].ids);
        let built = ix.ivf.ids[lo..hi].iter().zip(ix.codes[lo * m..hi * m].chunks_exact(m));
        for (&id, code) in built.chain(tail.iter().zip(ix.tail_codes[l].chunks_exact(m))) {
            let r: Vec<f32> = base.row(id as usize).iter().zip(ix.ivf.centroids.row(l)).map(|(x, c)| x - c).collect();
            let sub = |j: usize| l2sq_neon(&r[j * ds..(j + 1) * ds], ix.pq.books[j].row(code[j] as usize));
            let (norm, err) = (r.iter().map(|x| x * x).sum::<f32>(), (0..m).map(sub).sum::<f32>());
            let g = (id as usize >= n0) as usize;
            (sum[g], sum[2 + g], cnt[g]) = (sum[g] + norm.sqrt() as f64, sum[2 + g] + err.sqrt() as f64, cnt[g] + 1.0);
        }
    }
    [sum[0] / cnt[0], sum[1] / cnt[1], sum[2] / cnt[0], sum[3] / cnt[1]]
}

/// V-27, untimed, at insert5 (holdout): IVF-PQ over all rows with none, one or both of the fresh index's coarse
/// centroids and PQ codebooks retrained (`IvfPq::build`'s samples and seeds). "both" is the rebuild control's IVF-PQ.
fn retrain(r: &Rung, fresh: &IvfPq, s: &Settings, dead: &[bool], n0: usize) {
    let (n, sample) = (r.base.n(), (64 * KSUB).min(r.base.n()));
    let old = Ivf::with_centroids(&r.base, fresh.ivf.centroids.clone(), l2sq_neon);
    let books = IvfPq::train(&old, PQ_M, sample, 10, 7, l2sq_neon);
    let codebooks = IvfPq::encode(old, books, l2sq_neon);
    let new = Ivf::build(&r.base, s.nlist, (64 * s.nlist).min(n), 10, 7, l2sq_neon);
    let centroids = IvfPq::encode(new, fresh.pq.clone(), l2sq_neon);
    let both = IvfPq::build(&r.base, s.nlist, PQ_M, sample, 10, 7, l2sq_neon);
    let qr = |q: usize| r.queries.row(q);
    for (name, ix) in [("none", fresh), ("codebooks", &codebooks), ("centroids", &centroids), ("both", &both)] {
        let [ra, rb, rr] = means(&s.b, |q| {
            let ids = ix.search_with(&r.base, qr(q), l2sq_neon, K, s.pq_nprobe, s.rerank, alive(dead));
            recall_at_k(&r.base, qr(q), &ids, r.gt.row(q), K, r.kernel)
        });
        let [_, ob, or] = means(&s.b, |q| scan(&ix.ivf, qr(q), s.pq_nprobe, &alive(dead)).1);
        let [na, nb, ea, eb] = residuals(ix, &r.base, n0);
        println!(
            "retrain index=ivfpq retrained={name} nprobe={} rerank={} recall{K}={ra:.6} recall{K}_b={rb:.6} recall{K}_rest={rr:.6} \
             scored_b={ob:.1} scored_rest={or:.1} resid_a={na:.2} resid_b={nb:.2} pq_err_a={ea:.2} pq_err_b={eb:.2} lists={}",
            s.pq_nprobe, s.rerank, ix.ivf.skew()
        );
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let order = args.get(3).expect("usage: fresh sift <n> <nq> <random|drift|holdout>").clone();
    let mut r = start(&args[..3], K)?;
    let (n, d) = (r.base.n(), r.base.dim);
    let mut n0 = n / 2;
    if order == "drift" {
        // Reorder all rows by distance to a far point: build on the nearest half, stream the rest outward.
        let far = vec![1000.0f32; d];
        let key: Vec<f32> = (0..n).map(|i| l2sq_auto(r.base.row(i), &far)).collect();
        let mut perm: Vec<usize> = (0..n).collect();
        perm.sort_by(|&a, &b| key[a].total_cmp(&key[b]));
        r.base = Vecs { dim: d, data: perm.iter().flat_map(|&i| r.base.row(i)).copied().collect() };
    } else if order == "holdout" {
        // V-19: build on 8 of 10 coarse k-means clusters; stream the 2 smallest (held out) in random order.
        (r.base, n0) = holdout(&r.base, 10, 2, 23, l2sq_neon);
    }
    let stream: Vec<u32> = match order.as_str() {
        "drift" => (n0 as u32..n as u32).collect(),
        _ => sample_ids(n - n0, n - n0, 13).into_iter().map(|i| (n0 + i) as u32).collect(),
    };
    // Above 100K (V-15 phase 2): no Flat (user decision: a known linear control, ~0.5 GB and minutes per 1M process),
    // and IVF-PQ re-ranks 160, since 40 caps recall at 0.882 at 1M (results/V-08/n1000000-1_run1.txt).
    let small = n <= 100_000;
    let nlist = (n as f64).sqrt().round() as usize;
    let half = Vecs { dim: d, data: r.base.data[..n0 * d].to_vec() };
    let t = Instant::now();
    let mut ix = Indexes {
        flat: small.then(|| Ivf::build(&half, 1, n0.min(64), 1, 7, l2sq_neon)),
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
    let set_gt = |r: &mut Rung, dead: &[bool]| r.gt = ground_truth_among(&r.base, &live_ids(dead), &r.queries, K);
    set_gt(&mut r, &dead);
    // Fixed settings: the smallest reaching recall 0.95 on the build-time live set.
    let probes = [1, 2, 4, 8, 16, 32, 64, 128];
    let (nprobe, m1) = pick(&probes, |p| mean_recall(&r, K, |q| ix.ivf.search_with(q, l2sq_neon, K, p, alive(&dead))));
    let rerank = if small { 40 } else { 160 };
    let pq_probes = [1, 2, 4, 8, 16, 32, 64, 128, 256];
    let pq_recall = |p| mean_recall(&r, K, |q| ix.pq.search_with(&r.base, q, l2sq_neon, K, p, rerank, alive(&dead)));
    let (pq_nprobe, m2) = pick(&pq_probes, pq_recall);
    let (ef, m3) = pick(&EF_SWEEP, |e| mean_recall(&r, K, |q| ix.hnsw.search_with(&r.base, q, K, e, alive(&dead)).0));
    let fin = ground_truth_among(&r.base, &(0..n as u32).collect::<Vec<u32>>(), &r.queries, K);
    let b: Vec<bool> = (0..fin.n()).map(|q| fin.row(q).iter().filter(|&&id| id as usize >= n0).count() > K / 2).collect();
    let nb = b.iter().filter(|&&x| x).count();
    println!(
        "settings ivf_nprobe={nprobe}{m1} pq_nprobe={pq_nprobe}{m2} pq_rerank={rerank} hnsw_ef={ef}{m3} b_queries={nb} rest_queries={}",
        b.len() - nb
    );
    let s = Settings { nlist, nprobe, pq_nprobe, rerank, ef, b };

    let at = |dead: &[bool], phase: &str| format!("order={order} phase={phase} live={} per=query", dead.iter().filter(|&&x| !x).count());
    let fresh = |r: &Rung, ix: &Indexes, dead: &[bool], ins: &[bool], phase: &str| {
        let v = View { base: &r.base, keep: &alive(dead), map: &|id| id, ins: &|id| ins[id as usize] };
        cells("fresh", &at(dead, phase), r, dead, &s, ix, &v);
    };
    // Control: every index rebuilt on the live set (IVF centroids retrained; HNSW in a seeded shuffle), same settings.
    let control = |r: &Rung, dead: &[bool], phase: &str| {
        let live = live_ids(dead);
        let (sub, m) = (Vecs { dim: d, data: live.iter().flat_map(|&i| r.base.row(i as usize)).copied().collect() }, live.len());
        let (ivf, ivf_s, ivf_c) = once(|| Ivf::build(&sub, nlist, (64 * nlist).min(m), 10, 7, l2sq_neon));
        let (pq, pq_s, pq_c) = once(|| IvfPq::build(&sub, nlist, PQ_M, (64 * KSUB).min(m), 10, 7, l2sq_neon));
        let (hnsw, hnsw_s, hnsw_c) = once(|| {
            let mut g = Hnsw::new(m, 16, 7, l2sq_neon);
            for v in sample_ids(m, m, 19) {
                g.insert(&sub, v as u32, EFC);
            }
            g
        });
        println!(
            "control rebuild build_s order={order} phase={phase} live={m} ivf={ivf_s:.2} ivfpq={pq_s:.2} hnsw={hnsw_s:.2} \
             cycles_ivf={} cycles_ivfpq={} cycles_hnsw={} p_share_ivf={:.3} p_share_ivfpq={:.3} p_share_hnsw={:.3}",
            ivf_c.cycles, pq_c.cycles, hnsw_c.cycles, ivf_c.p_share(), pq_c.p_share(), hnsw_c.p_share()
        );
        let ix = Indexes { flat: None, ivf, pq, hnsw };
        let v = View { base: &sub, keep: &|_| true, map: &|id| live[id as usize], ins: &|_| true };
        cells("control rebuild", &at(dead, phase), r, dead, &s, &ix, &v);
    };
    fresh(&r, &ix, &dead, &ins, "build");

    for step in 1..=5 {
        let batch = &stream[(step - 1) * (n - n0) / 5..step * (n - n0) / 5];
        let (b, tag) = (&r.base, format!("order={order} step={step}"));
        if let Some(flat) = ix.flat.as_mut() {
            time_inserts(&format!("index=flat {tag}"), batch, |v| flat.insert(v, b.row(v as usize), l2sq_neon));
        }
        time_inserts(&format!("index=ivf {tag}"), batch, |v| ix.ivf.insert(v, b.row(v as usize), l2sq_neon));
        time_inserts(&format!("index=ivfpq {tag}"), batch, |v| ix.pq.insert(v, b.row(v as usize), l2sq_neon));
        time_inserts(&format!("index=hnsw {tag}"), batch, |v| ix.hnsw.insert(b, v, EFC));
        for &v in batch {
            (dead[v as usize], ins[v as usize]) = (false, true);
        }
        set_gt(&mut r, &dead);
        fresh(&r, &ix, &dead, &ins, &format!("insert{step}"));
    }
    control(&r, &dead, "insert5");
    if order == "holdout" {
        retrain(&r, &ix.pq, &s, &dead, n0);
    }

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
