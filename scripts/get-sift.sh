#!/bin/bash
# Fetch SIFT1M (ann-benchmarks HDF5), check sha256, convert to fvecs/ivecs. Needs PY=python-with-h5py.
set -euo pipefail
PY=${PY:?set PY to a python with h5py and numpy}
mkdir -p data/dl data/sift
curl -sS -C - -o data/dl/sift-128-euclidean.hdf5 http://ann-benchmarks.com/sift-128-euclidean.hdf5
echo "dd6f0a6ed6b7ebb8934680f861a33ed01ff33991eaee4fd60914d854a0ca5984  data/dl/sift-128-euclidean.hdf5" | shasum -a 256 -c
"$PY" -I scripts/hdf5-to-vecs.py data/dl/sift-128-euclidean.hdf5 data/sift sift
shasum -a 256 -c <<'SUMS'
21f66e2975057b5728ba56de1c825bac4f4d89d596609ae985741c6242631816  data/sift/sift_base.fvecs
f7fc9be140accdfd64116c2fa2365ecdb69b8f084970c6b0532db5ff79ac8fdc  data/sift/sift_query.fvecs
75571702a3e995a67479418940df669952e89d9ad99bc8539c2ba0c6365480af  data/sift/sift_groundtruth.ivecs
SUMS
rm data/dl/sift-128-euclidean.hdf5
