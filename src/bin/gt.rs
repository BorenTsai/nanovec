//! Exact top-100 ground truth for a prefix of a set (default sift, or glove): `gt [glove] <n_base>` writes
//! data/<set>/gt_<n>.ivecs; `gt [glove] check` compares the saved full-set file with the provided ground truth.
use nanovec::bench::{read_set, recall_at_k, set_kernel};
use nanovec::data::{ground_truth, read_ivecs, write_ivecs};
use std::path::Path;
use std::time::Instant;

const NQ: usize = 1000;
const K: usize = 100;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (set, arg) = match &args[..] {
        [a] => ("sift", a.as_str()),
        [s, a] => (s.as_str(), a.as_str()),
        _ => panic!("usage: gt [glove] <n_base> | gt [glove] check"),
    };
    let n_full = if set == "glove" { 1_183_514 } else { 1_000_000 };
    let n = if arg == "check" { n_full } else { arg.parse().expect("n_base must be a number") };
    let (dir, kernel) = (Path::new("data").join(set), set_kernel(set));
    let t0 = Instant::now();
    let (base, queries) = read_set(set, n, NQ)?;
    assert_eq!(base.n(), n, "base has fewer than {n} vectors");
    assert_eq!((queries.dim, queries.n()), (base.dim, NQ));
    let load = t0.elapsed();

    let out = dir.join(format!("gt_{n}.ivecs"));
    if arg != "check" {
        let t1 = Instant::now();
        write_ivecs(&out, &ground_truth(&base, &queries, K, kernel))?;
        println!("n={n} nq={NQ} k={K} load_s={:.3} compute_s={:.3} out={}",
            load.as_secs_f64(), t1.elapsed().as_secs_f64(), out.display());
        return Ok(());
    }

    let ours = read_ivecs(&out, NQ)?;
    let given = read_ivecs(&dir.join(format!("{set}_groundtruth.ivecs")), NQ)?;
    for v in [&ours, &given] {
        assert_eq!((v.dim, v.n()), (K, NQ));
        assert!(v.data.iter().all(|&id| (id as usize) < n), "id out of range");
    }
    // SIFT's integer coordinates make its f32 distances exact; GloVe's are f32 dot products, so near-ties may round apart.
    // recall[0]: found = ours, truth = provided; recall[1]: the reverse.
    let mut recall = [[0.0f64; 3]; 2];
    let mut diff_pos = 0;
    for q in 0..NQ {
        let (o, g, qv) = (ours.row(q), given.row(q), queries.row(q));
        for (k_i, k) in [1, 10, 100].into_iter().enumerate() {
            recall[0][k_i] += recall_at_k(&base, qv, o, g, k, kernel) / NQ as f64;
            recall[1][k_i] += recall_at_k(&base, qv, g, o, k, kernel) / NQ as f64;
        }
        let d = |id: u32| kernel(base.row(id as usize), qv);
        diff_pos += o.iter().zip(g).filter(|(&a, &b)| d(a) != d(b)).count();
    }
    for (r, dir) in recall.iter().zip(["ours vs provided", "provided vs ours"]) {
        println!("{dir} ({}), tie-aware: recall@1={:.6} recall@10={:.6} recall@100={:.6}", out.display(), r[0], r[1], r[2]);
    }
    println!("positions_with_different_distance={diff_pos}/{}", NQ * K);
    Ok(())
}
