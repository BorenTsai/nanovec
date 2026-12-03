# One-off: ann-benchmarks HDF5 -> texmex fvecs/ivecs. Usage: python -I hdf5-to-vecs.py <in.hdf5> <out_dir> <name>
import sys, h5py, numpy as np

def write(path, a, dtype):
    a = np.ascontiguousarray(a, dtype=dtype)
    hdr = np.full((a.shape[0], 1), a.shape[1], dtype="<i4")
    np.hstack([hdr.view(dtype), a]).tofile(path)

src, out, name = sys.argv[1], sys.argv[2], sys.argv[3]
with h5py.File(src, "r") as f:
    for key in f:
        d = f[key]
        print(key, d.shape, d.dtype, "compression", d.compression)
    train, test, nbr = f["train"][:], f["test"][:], f["neighbors"][:]
assert train.ndim == 2 and test.shape[1] == train.shape[1] and nbr.shape == (test.shape[0], 100)
assert train.dtype == np.float32 and test.dtype == np.float32 and np.issubdtype(nbr.dtype, np.integer)
assert np.isfinite(train).all() and np.isfinite(test).all() and nbr.min() >= 0 and nbr.max() < train.shape[0]
print("zero rows: train", int((~train.any(axis=1)).sum()), "test", int((~test.any(axis=1)).sum()))
write(f"{out}/{name}_base.fvecs", train, "<f4")
write(f"{out}/{name}_query.fvecs", test, "<f4")
write(f"{out}/{name}_groundtruth.ivecs", nbr, "<i4")
