//! Exact top-100 ground truth for a SIFT1M prefix. Usage: gt <n_base>
use nanovec::bench::recall_at_k;
use nanovec::data::{ground_truth, l2sq, read_fvecs, read_ivecs, write_ivecs};
use std::path::Path;
use std::time::Instant;

const DIR: &str = "data/sift";
const NQ: usize = 1000;
const K: usize = 100;

fn main() -> std::io::Result<()> {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).expect("usage: gt <n_base>");
    let dir = Path::new(DIR);
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());

    let t0 = Instant::now();
    let base = read_fvecs(&dir.join("sift_base.fvecs"), n)?;
    let queries = read_fvecs(&dir.join("sift_query.fvecs"), NQ)?;
    assert_eq!(base.n(), n, "base has fewer than {n} vectors");
    assert_eq!((base.dim, queries.dim, queries.n()), (128, 128, NQ));
    let load = t0.elapsed();

    let t1 = Instant::now();
    let gt = ground_truth(&base, &queries, K, threads);
    let compute = t1.elapsed();
    let out = dir.join(format!("gt_{n}.ivecs"));
    write_ivecs(&out, &gt)?;
    println!("n={n} nq={NQ} k={K} threads={threads} load_s={:.3} compute_s={:.3} out={}",
        load.as_secs_f64(), compute.as_secs_f64(), out.display());

    if n == 1_000_000 {
        let given = read_ivecs(&dir.join("sift_groundtruth.ivecs"), NQ)?;
        assert_eq!((given.dim, given.n()), (K, NQ));
        assert!(given.data.iter().all(|&id| (id as usize) < n), "provided id out of range");
        for k in [1, 10, 100] {
            let r: Vec<f64> = (0..NQ).map(|q| recall_at_k(gt.row(q), given.row(q), k)).collect();
            let exact = (0..NQ).filter(|&q| gt.row(q)[..k] == given.row(q)[..k]).count();
            let min = r.iter().cloned().fold(1.0, f64::min);
            println!("vs_provided k={k} mean_recall={:.6} min_recall={min:.2} identical_lists={exact}/{NQ}",
                r.iter().sum::<f64>() / NQ as f64);
        }
        // SIFT coordinates are integers, so f32 squared distances are exact and equal distances are true ties.
        let (mut diff_pos, mut ties, mut other) = (0, 0, 0);
        for q in 0..NQ {
            let (ours, theirs, qv) = (gt.row(q), given.row(q), queries.row(q));
            let d = |id: u32| l2sq(base.row(id as usize), qv);
            diff_pos += (0..K).filter(|&i| d(ours[i]) != d(theirs[i])).count();
            let kth = d(ours[K - 1]);
            for &id in theirs.iter().filter(|id| !ours.contains(id)) {
                if d(id) == kth { ties += 1 } else { other += 1; println!("mismatch q={q} id={id} d={} our_kth={kth}", d(id)) }
            }
        }
        println!("positions_with_different_distance={diff_pos}/{} missing_ids_tied_at_kth={ties} missing_ids_not_tied={other}", NQ * K);
    }
    Ok(())
}
