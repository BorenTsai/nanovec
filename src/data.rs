//! Dataset I/O (texmex fvecs/ivecs) and exact brute-force ground truth.
use crate::kernels::{l2sq_auto, Kernel};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::Path;

const MAX_DIM: usize = 4096;

/// Row-major vectors: `data.len() == n * dim`.
#[derive(Clone)]
pub struct Vecs<T> {
    pub dim: usize,
    pub data: Vec<T>,
}

impl<T> Vecs<T> {
    pub fn n(&self) -> usize {
        self.data.len().checked_div(self.dim).unwrap_or(0)
    }
    pub fn row(&self, i: usize) -> &[T] {
        &self.data[i * self.dim..(i + 1) * self.dim]
    }
}

fn bad(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Reads the first `max_rows` rows of a texmex file: each row is `dim: i32 LE` then `dim` 4-byte LE values.
fn read_vecs<T>(path: &Path, max_rows: usize, conv: fn([u8; 4]) -> T) -> io::Result<Vecs<T>> {
    let file = File::open(path)?;
    let len = file.metadata()?.len();
    let mut r = BufReader::with_capacity(1 << 20, file);
    let head = r.fill_buf()?;
    if head.len() < 4 {
        return Err(bad(format!("{}: shorter than one header", path.display())));
    }
    let dim = i32::from_le_bytes(head[..4].try_into().unwrap());
    if dim <= 0 || dim as usize > MAX_DIM {
        return Err(bad(format!("{}: bad dim {dim}", path.display())));
    }
    let dim = dim as usize;
    let row_bytes = 4 * (dim as u64 + 1);
    if len % row_bytes != 0 {
        return Err(bad(format!("{}: length {len} not a multiple of row size {row_bytes}", path.display())));
    }
    let n = max_rows.min((len / row_bytes) as usize);
    let mut data = Vec::with_capacity(n * dim);
    let (mut word, mut buf) = ([0u8; 4], vec![0u8; 4 * dim]);
    for i in 0..n {
        r.read_exact(&mut word)?;
        if i32::from_le_bytes(word) != dim as i32 {
            return Err(bad(format!("{}: row {i} dim differs from {dim}", path.display())));
        }
        r.read_exact(&mut buf)?;
        data.extend(buf.chunks_exact(4).map(|c| conv(c.try_into().unwrap())));
    }
    Ok(Vecs { dim, data })
}

/// Reads up to `max_rows` f32 vectors; rejects non-finite values.
pub fn read_fvecs(path: &Path, max_rows: usize) -> io::Result<Vecs<f32>> {
    let v = read_vecs(path, max_rows, f32::from_le_bytes)?;
    if let Some(i) = v.data.iter().position(|x| !x.is_finite()) {
        return Err(bad(format!("{}: non-finite value at row {}", path.display(), i / v.dim)));
    }
    Ok(v)
}

/// Reads up to `max_rows` id lists; rejects negative ids.
pub fn read_ivecs(path: &Path, max_rows: usize) -> io::Result<Vecs<u32>> {
    let v = read_vecs(path, max_rows, i32::from_le_bytes)?;
    if v.data.iter().any(|&x| x < 0) {
        return Err(bad(format!("{}: negative id", path.display())));
    }
    Ok(Vecs { dim: v.dim, data: v.data.into_iter().map(|x| x as u32).collect() })
}

pub fn write_ivecs(path: &Path, v: &Vecs<u32>) -> io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    for i in 0..v.n() {
        w.write_all(&(v.dim as i32).to_le_bytes())?;
        for &x in v.row(i) {
            w.write_all(&(x as i32).to_le_bytes())?;
        }
    }
    w.flush()
}

/// Exact top-k ids for one query, ordered by (distance, id) so ties are deterministic.
pub fn topk(base: &Vecs<f32>, q: &[f32], k: usize) -> Vec<u32> {
    topk_among(base, &(0..base.n() as u32).collect::<Vec<u32>>(), q, k)
}

/// Exact top-k ids among the rows `ids` only (the live set, V-15), ordered by (distance, id).
pub fn topk_among(base: &Vecs<f32>, ids: &[u32], q: &[f32], k: usize) -> Vec<u32> {
    topk_by(l2sq_auto, base, ids, q, k)
}

/// `topk_among` with `kernel` as the distance.
fn topk_by(kernel: Kernel, base: &Vecs<f32>, ids: &[u32], q: &[f32], k: usize) -> Vec<u32> {
    let mut d: Vec<(f32, u32)> = ids.iter().map(|&i| (kernel(base.row(i as usize), q), i)).collect();
    let (k, cmp) = (k.min(d.len()), |a: &(f32, u32), b: &(f32, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    if k < d.len() {
        d.select_nth_unstable_by(k, cmp);
        d.truncate(k);
    }
    d.sort_unstable_by(cmp);
    d.into_iter().map(|(_, i)| i).collect()
}

/// Exact top-k among the rows `ids` for every query (live-set ground truth, V-15); `dim` is `min(k, ids.len())`.
pub fn ground_truth_among(base: &Vecs<f32>, ids: &[u32], queries: &Vecs<f32>, k: usize) -> Vecs<u32> {
    let data = (0..queries.n()).flat_map(|q| topk_among(base, ids, queries.row(q), k)).collect();
    Vecs { dim: k.min(ids.len()), data }
}

/// Exact top-k by `kernel` for every query; `dim` of the result is `min(k, base.n())`.
pub fn ground_truth(base: &Vecs<f32>, queries: &Vecs<f32>, k: usize, kernel: Kernel) -> Vecs<u32> {
    let ids: Vec<u32> = (0..base.n() as u32).collect();
    let data = (0..queries.n()).flat_map(|q| topk_by(kernel, base, &ids, queries.row(q), k)).collect();
    Vecs { dim: k.min(base.n()), data }
}

/// Scales every nonzero row to unit L2 norm (computed in f64), so a dot product of two rows is their cosine.
pub fn normalize(v: &mut Vecs<f32>) {
    for row in v.data.chunks_exact_mut(v.dim) {
        let norm = row.iter().map(|&x| x as f64 * x as f64).sum::<f64>().sqrt();
        if norm > 0.0 {
            row.iter_mut().for_each(|x| *x = (*x as f64 / norm) as f32);
        }
    }
}

/// `n` seeded pseudo-random vectors with integer coordinates 0..=127 (splitmix64), so every
/// squared distance up to d = 768 is an integer below 2^24 and every kernel computes it exactly.
pub fn synthetic(n: usize, dim: usize, seed: u64) -> Vecs<f32> {
    let mut x = seed;
    let data = (0..n * dim).map(|_| (splitmix64(&mut x) >> 57) as f32).collect();
    Vecs { dim, data }
}

/// First `s` indices of a seeded shuffle of 0..n (partial Fisher-Yates over a splitmix64 stream).
pub fn sample_ids(n: usize, s: usize, seed: u64) -> Vec<usize> {
    let (mut idx, mut x): (Vec<usize>, u64) = ((0..n).collect(), seed);
    for i in 0..s.min(n) {
        let j = i + (splitmix64(&mut x) % (n - i) as u64) as usize;
        idx.swap(i, j);
    }
    idx.truncate(s.min(n));
    idx
}

/// Next value of a splitmix64 stream with state `x`.
pub fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernels::neg_dot_neon;

    #[test]
    fn topk_on_hand_made_points() {
        // 1-d points; query 2 -> squared distances 4, 9, 0, 1, 9, 64 (ids 1 and 4 tie)
        let base = Vecs { dim: 1, data: vec![0.0, 5.0, 2.0, 3.0, -1.0, 10.0] };
        let q = Vecs { dim: 1, data: vec![2.0, 10.0] };
        assert_eq!(topk(&base, &q.data[..1], 5), vec![2, 3, 0, 1, 4]);
        let gt = ground_truth(&base, &q, 3, l2sq_auto);
        assert_eq!(gt.row(0), &[2, 3, 0]);
        assert_eq!(gt.row(1), &[5, 1, 3]);
        assert_eq!(topk(&base, &[0.0], 99), vec![0, 4, 2, 3, 1, 5]);
    }

    #[test]
    fn synthetic_is_deterministic_and_ground_truth_is_exact() {
        let (a, b) = (synthetic(300, 7, 42), synthetic(300, 7, 42));
        assert_eq!(a.data, b.data);
        assert_ne!(a.data, synthetic(300, 7, 43).data);
        assert!(a.data.iter().all(|&x| x.fract() == 0.0 && (0.0..128.0).contains(&x)));
        // Against a full sort by a plain sum of squares (ties broken by id).
        let q = synthetic(5, 7, 7);
        let gt = ground_truth(&a, &q, 10, l2sq_auto);
        for i in 0..q.n() {
            let d = |r: usize| a.row(r).iter().zip(q.row(i)).map(|(x, y)| (x - y) * (x - y)).sum::<f32>();
            let mut all: Vec<(f32, u32)> = (0..a.n()).map(|r| (d(r), r as u32)).collect();
            all.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let want: Vec<u32> = all[..10].iter().map(|p| p.1).collect();
            assert_eq!(gt.row(i), &want[..]);
        }
    }

    #[test]
    fn normalized_rows_rank_by_angle_under_the_negated_dot() {
        // 2-d rows at angles 0°, 60°, 90°, 170° with lengths 3, 0.5, 7, 2, plus a zero row (stays zero).
        let mut base = Vecs { dim: 2, data: vec![3.0, 0.0, 0.25, 0.433_012_7, 0.0, 7.0, -1.969_615_5, 0.347_296_35, 0.0, 0.0] };
        normalize(&mut base);
        for i in 0..4 {
            let norm = base.row(i).iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((norm - 1.0).abs() < 1e-6, "row {i} has norm {norm}");
        }
        assert_eq!(base.row(4), &[0.0, 0.0]);
        // Query at 10°: angles 10°, 50°, 80°, 160° to the rows; the zero row (dot 0) sits at 90°.
        let q = Vecs { dim: 2, data: vec![0.984_807_8, 0.173_648_18] };
        assert_eq!(ground_truth(&base, &q, 5, neg_dot_neon).data, vec![0, 1, 2, 4, 3]);
    }

    #[test]
    fn empty_base_or_zero_k_gives_empty_results() {
        let base = Vecs { dim: 1, data: vec![1.0, 2.0] };
        let empty = Vecs { dim: 1, data: vec![] };
        let q = Vecs { dim: 1, data: vec![0.0] };
        assert!(topk(&empty, &[0.0], 5).is_empty());
        assert!(topk(&base, &[0.0], 0).is_empty());
        for gt in [ground_truth(&empty, &q, 5, l2sq_auto), ground_truth(&base, &q, 0, l2sq_auto)] {
            assert_eq!((gt.n(), gt.data.len()), (0, 0));
        }
    }

    #[test]
    fn ivecs_roundtrip_and_rejects_truncation() {
        let dir = std::env::temp_dir().join(format!("nanovec-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.ivecs");
        let v = Vecs { dim: 3, data: vec![1, 2, 3, 4, 5, 6] };
        write_ivecs(&p, &v).unwrap();
        assert_eq!(read_ivecs(&p, usize::MAX).unwrap().data, v.data);
        assert_eq!(read_ivecs(&p, 1).unwrap().data, vec![1, 2, 3]);
        let bytes = std::fs::read(&p).unwrap();
        std::fs::write(&p, &bytes[..bytes.len() - 1]).unwrap();
        assert!(read_ivecs(&p, usize::MAX).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
