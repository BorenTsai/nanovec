# data/ (git-ignored; mirrored in results/V-00/data-NOTES.md)

## SIFT1M (V-00, 2026-11-09)
- Source: http://ann-benchmarks.com/sift-128-euclidean.hdf5 (525,128,288 bytes)
  sha256 dd6f0a6ed6b7ebb8934680f861a33ed01ff33991eaee4fd60914d854a0ca5984
- Why not texmex: ftp://ftp.irisa.fr/local/texmex/corpus/sift.tar.gz (168,280,445 bytes) ran at 7-50 KB/s and stalled;
  ann-benchmarks served at ~26 MB/s. No sha256 of the full texmex tarball was obtained.
- Converted once with scripts/hdf5-to-vecs.py (h5py 3.16.0 in a throwaway venv, run with python -I) to texmex layout:
  - sift/sift_base.fvecs        1,000,000 x 128 f32  sha256 21f66e2975057b5728ba56de1c825bac4f4d89d596609ae985741c6242631816
  - sift/sift_query.fvecs          10,000 x 128 f32  sha256 f7fc9be140accdfd64116c2fa2365ecdb69b8f084970c6b0532db5ff79ac8fdc
  - sift/sift_groundtruth.ivecs    10,000 x 100 i32  sha256 75571702a3e995a67479418940df669952e89d9ad99bc8539c2ba0c6365480af
    (ann-benchmarks "neighbors", not the texmex groundtruth file)
- Cross-check: the first 6,602 base rows are byte-identical to texmex's sift_base.fvecs (results/V-00/provenance.txt).
- Rebuild: PY=<python with h5py> scripts/get-sift.sh
- Ground truth: sift/gt_<n>.ivecs = exact top-100 (squared L2, ties by lower id) of the first 1,000 queries
  over the first n base vectors, n in {10000, 100000, 1000000}; built by `target/release/gt <n>`.
