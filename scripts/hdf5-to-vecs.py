# One-off: ann-benchmarks SIFT HDF5 -> texmex fvecs/ivecs. Usage: python -I hdf5-to-vecs.py <in.hdf5> <out_dir>
import sys, h5py, numpy as np

def write(path, a, dtype):
    a = np.ascontiguousarray(a, dtype=dtype)
    hdr = np.full((a.shape[0], 1), a.shape[1], dtype="<i4")
    np.hstack([hdr.view(dtype), a]).tofile(path)

src, out = sys.argv[1], sys.argv[2]
with h5py.File(src, "r") as f:
    for name in f:
        d = f[name]
        print(name, d.shape, d.dtype, "compression", d.compression)
    train, test, nbr = f["train"][:], f["test"][:], f["neighbors"][:]
assert train.shape == (1_000_000, 128) and test.shape == (10_000, 128) and nbr.shape == (10_000, 100)
assert train.dtype == np.float32 and test.dtype == np.float32 and np.issubdtype(nbr.dtype, np.integer)
assert np.isfinite(train).all() and np.isfinite(test).all() and nbr.min() >= 0 and nbr.max() < 1_000_000
write(f"{out}/sift_base.fvecs", train, "<f4")
write(f"{out}/sift_query.fvecs", test, "<f4")
write(f"{out}/sift_groundtruth.ivecs", nbr, "<i4")
