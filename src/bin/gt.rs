//! Exact top-100 ground truth for a SIFT1M prefix: `gt <n_base>` writes data/sift/gt_<n>.ivecs;
//! `gt check` compares the saved 1M file with the provided ground truth.
use nanovec::bench::recall_at_k;
use nanovec::data::{ground_truth, l2sq, read_fvecs, read_ivecs, write_ivecs};
use std::path::Path;
use std::time::Instant;

const DIR: &str = "data/sift";
const NQ: usize = 1000;
const K: usize = 100;
const N_FULL: usize = 1_000_000;

fn main() -> std::io::Result<()> {
    let arg = std::env::args().nth(1).expect("usage: gt <n_base> | gt check");
    let dir = Path::new(DIR);
    let n = if arg == "check" { N_FULL } else { arg.parse().expect("n_base must be a number") };
    let t0 = Instant::now();
    let base = read_fvecs(&dir.join("sift_base.fvecs"), n)?;
    let queries = read_fvecs(&dir.join("sift_query.fvecs"), NQ)?;
    assert_eq!(base.n(), n, "base has fewer than {n} vectors");
    assert_eq!((base.dim, queries.dim, queries.n()), (128, 128, NQ));
    let load = t0.elapsed();

    let out = dir.join(format!("gt_{n}.ivecs"));
    if arg != "check" {
        let t1 = Instant::now();
        write_ivecs(&out, &ground_truth(&base, &queries, K))?;
        println!("n={n} nq={NQ} k={K} load_s={:.3} compute_s={:.3} out={}",
            load.as_secs_f64(), t1.elapsed().as_secs_f64(), out.display());
        return Ok(());
    }

    let ours = read_ivecs(&out, NQ)?;
    let given = read_ivecs(&dir.join("sift_groundtruth.ivecs"), NQ)?;
    for v in [&ours, &given] {
        assert_eq!((v.dim, v.n()), (K, NQ));
        assert!(v.data.iter().all(|&id| (id as usize) < n), "id out of range");
    }
    // SIFT coordinates are integers, so these f32 distances are exact and equal distances are true ties.
    let dists = |ids: &[u32], q: usize| -> Vec<(u32, f32)> {
        ids.iter().map(|&id| (id, l2sq(base.row(id as usize), queries.row(q)))).collect()
    };
    let mut recall = [0.0f64; 3];
    let mut diff_pos = 0;
    for q in 0..NQ {
        let (o, g) = (dists(ours.row(q), q), dists(given.row(q), q));
        for (r, k) in recall.iter_mut().zip([1, 10, 100]) {
            *r += recall_at_k(&o, g[k - 1].1, k) / NQ as f64;
        }
        diff_pos += o.iter().zip(&g).filter(|(a, b)| a.1 != b.1).count();
    }
    println!("ours={} vs provided, tie-aware: recall@1={:.6} recall@10={:.6} recall@100={:.6}",
        out.display(), recall[0], recall[1], recall[2]);
    println!("positions_with_different_distance={diff_pos}/{}", NQ * K);
    Ok(())
}
