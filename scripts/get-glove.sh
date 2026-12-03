#!/bin/bash
# Fetch GloVe-100 (ann-benchmarks HDF5, angular), check sha256, convert to fvecs/ivecs. Needs PY=python-with-h5py.
set -euo pipefail
PY=${PY:?set PY to a python with h5py and numpy}
mkdir -p data/dl data/glove
curl -sS -C - -o data/dl/glove-100-angular.hdf5 http://ann-benchmarks.com/glove-100-angular.hdf5
echo "544af1d5e84e112cd4749571dcfd8ca109818a572f850af75a3a09e093a953c4  data/dl/glove-100-angular.hdf5" | shasum -a 256 -c
"$PY" -I scripts/hdf5-to-vecs.py data/dl/glove-100-angular.hdf5 data/glove glove
shasum -a 256 -c <<'SUMS'
53173ebe378778ab891340b5980aef4477691b333087b1a899f3e932586bec29  data/glove/glove_base.fvecs
cae4f81a4e2e07d59200db85b549626bf0972f0818ed319a7d4cf53f9c981319  data/glove/glove_query.fvecs
9f9723a455b26db1378ae4c0b9e4389665a9b8769c4287630eaa6cc350f199eb  data/glove/glove_groundtruth.ivecs
SUMS
rm data/dl/glove-100-angular.hdf5
