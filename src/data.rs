//! Dataset I/O (texmex fvecs/ivecs) and exact brute-force ground truth.
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

const MAX_DIM: usize = 4096;

/// Row-major vectors: `data.len() == n * dim`.
pub struct Vecs<T> {
    pub dim: usize,
    pub data: Vec<T>,
}

impl<T> Vecs<T> {
    pub fn n(&self) -> usize {
        self.data.len() / self.dim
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
    let mut word = [0u8; 4];
    r.read_exact(&mut word)?;
    let dim = i32::from_le_bytes(word);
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
    let mut buf = vec![0u8; 4 * dim];
    for i in 0..n {
        if i > 0 {
            r.read_exact(&mut word)?;
            if i32::from_le_bytes(word) != dim as i32 {
                return Err(bad(format!("{}: row {i} dim differs from {dim}", path.display())));
            }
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

pub fn l2sq(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

/// Exact top-k ids for one query, ordered by (distance, id) so ties are deterministic.
pub fn topk(base: &Vecs<f32>, q: &[f32], k: usize) -> Vec<u32> {
    let mut d: Vec<(f32, u32)> = (0..base.n()).map(|i| (l2sq(base.row(i), q), i as u32)).collect();
    let k = k.min(d.len());
    let cmp = |a: &(f32, u32), b: &(f32, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
    if k < d.len() {
        d.select_nth_unstable_by(k, cmp);
        d.truncate(k);
    }
    d.sort_unstable_by(cmp);
    d.into_iter().map(|(_, i)| i).collect()
}

/// Exact top-k for every query, split across `threads` scoped threads.
pub fn ground_truth(base: &Vecs<f32>, queries: &Vecs<f32>, k: usize, threads: usize) -> Vecs<u32> {
    let k = k.min(base.n());
    let mut out = vec![0u32; queries.n() * k];
    let per = queries.n().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|s| {
        for (t, chunk) in out.chunks_mut(per * k).enumerate() {
            s.spawn(move || {
                for (j, row) in chunk.chunks_mut(k).enumerate() {
                    row.copy_from_slice(&topk(base, queries.row(t * per + j), k));
                }
            });
        }
    });
    Vecs { dim: k, data: out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topk_on_hand_made_points() {
        // 1-d points; query 2 -> squared distances 4, 9, 0, 1, 9, 64 (ids 1 and 4 tie)
        let base = Vecs { dim: 1, data: vec![0.0, 5.0, 2.0, 3.0, -1.0, 10.0] };
        let q = Vecs { dim: 1, data: vec![2.0, 10.0] };
        assert_eq!(topk(&base, &q.data[..1], 5), vec![2, 3, 0, 1, 4]);
        let gt = ground_truth(&base, &q, 3, 2);
        assert_eq!(gt.row(0), &[2, 3, 0]);
        assert_eq!(gt.row(1), &[5, 1, 3]);
        assert_eq!(topk(&base, &[0.0], 99), vec![0, 4, 2, 3, 1, 5]);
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
