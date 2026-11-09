# V-00: SIFT1M dataset, scale-ladder subsets, exact ground truth
Status: in-review | Milestone: M0 | Depends on: none

## Question
Get real vectors onto disk in a format our code can read directly, and get the exact answers that every recall measurement depends on.

## Refined
- Download SIFT1M: 1M base vectors and 10K queries, 128-d f32, plus the provided top-100 ground truth. Record the source URL and sha256 in `data/NOTES.md`; it's git-ignored, so mirror the same text in `results/V-00/`.
- Store vectors in the simplest format we can mmap or read in one call (fvecs as provided, or raw little-endian f32 with a tiny header). Downloaded files are untrusted: put them in `data/`, and parse defensively, checking dimensions and lengths.
- Build the scale ladder: prefixes of 10K, 100K and 1M base vectors. Use the first 1,000 queries.
- Compute exact top-100 ground truth for each rung with a plain brute-force scan. Run the 10K rung first, then 100K, then 1M.
- **Correctness gate:** our 1M ground truth must match the provided ground truth (report any mismatches; ties may differ).
- `src/data.rs` + `src/bin/gt.rs`. Don't touch GloVe-100 yet.

## Acceptance criteria
- [x] sha256 of the downloads recorded
- [x] Ground truth for 10K / 100K / 1M saved under `data/`; peak RSS and wall time per rung saved in `results/V-00/`
- [x] 1M ground truth vs provided: match rate reported in the ticket (expect ~100%, with differences explained by ties)
- [x] Unit test: brute-force top-k on a tiny hand-made set
- [x] A recall@k function in `src/bench.rs`, with a test

## Work log
- 2026-11-09: Crate initialised at repo root (`nanovec`, edition 2021, **no dependencies**). `src/data.rs` (fvecs/ivecs reader, ivecs writer, `l2sq`, `topk`, threaded `ground_truth`), `src/bench.rs` (`recall_at_k`), `src/bin/gt.rs`, `scripts/v00-gt-ladder.sh` (bench-lock + `/usr/bin/time -l`, N runs per rung).
- 2026-11-09: texmex FTP (`ftp://ftp.irisa.fr/local/texmex/corpus/sift.tar.gz`, 168,280,445 B) ran at 7-50 KB/s and stalled, single or 16 ranged connections. Switched to the ann-benchmarks HDF5 mirror (~26 MB/s). Parsing HDF5 in Rust would need a heavy crate, so it is converted once to fvecs/ivecs by `scripts/hdf5-to-vecs.py` using h5py in a throwaway venv (tooling only, run `python -I`, not a crate dependency; asserts shapes, dtypes, finiteness, id range). `scripts/get-sift.sh` reproduces download, hash check and conversion; conversion is deterministic (rerun gave identical sha256s).
- 2026-11-09: Provenance cross-check: fetched the first 1 MB of the texmex tarball; the first 6,602 base rows are byte-identical to our converted base.
- 2026-11-09: My stray ranged-download loops (spinning after I removed their directory) pushed load average to ~240 and contaminated the first 10K runs; killed them, deleted those outputs, reran. The machine stays loaded anyway: **Low Power Mode on, on battery (16%)**, ~50% CPU busy with other apps, 8 GB swap used. The 8 gt threads together got ~1 core (16 CPU-s in 19 s wall at 100K). All timings below are under those conditions.
- 2026-11-09: Ladder: 10K (5 runs) → checked RSS 11 MiB → 100K (5 runs) → checked RSS 70 MiB, projected ~700 MiB for 1M against ~1.2 GB free swap → 1M. The first 1M run (176.7 s wall, 666 MiB peak RSS, recall vs provided as below) showed 5 top-1 differences, so I strengthened the check to compare distances position by position and reran 1M once (99.5 s). Only one saved 1M run because of the battery; it is a one-off build step, not a benchmark.

## Review

## Answer / Evidence
**Data.** SIFT1M from `http://ann-benchmarks.com/sift-128-euclidean.hdf5`, sha256 `dd6f0a6ed6b7ebb8934680f861a33ed01ff33991eaee4fd60914d854a0ca5984`; converted base/query/groundtruth sha256s are in `results/V-00/data-NOTES.md` (mirror of the git-ignored `data/NOTES.md`). From `results/V-00/provenance.txt`:
```
data/dl/sift-128-euclidean.hdf5: OK
train (1000000, 128) float32 compression None
3aef8c409925cd1628c0959a347186f88cfb3a801d6e7b4301da731695271ded  -   (texmex, first 6602 base rows)
3aef8c409925cd1628c0959a347186f88cfb3a801d6e7b4301da731695271ded  -   (ours)
```
The full texmex tarball's sha256 is **NOT VERIFIED (FTP download stalled)**. The "provided" ground truth is ann-benchmarks' `neighbors`; whether it equals texmex's `sift_groundtruth.ivecs` is **NOT VERIFIED**.

**Correctness gate (1M, first 1,000 queries, top-100).** `results/V-00/gt_1000000_run1.txt`:
```
vs_provided k=1 mean_recall=0.995000 min_recall=0.00 identical_lists=995/1000
vs_provided k=10 mean_recall=0.999100 min_recall=0.90 identical_lists=937/1000
vs_provided k=100 mean_recall=0.999890 min_recall=0.99 identical_lists=426/1000
positions_with_different_distance=0/100000 missing_ids_tied_at_kth=11 missing_ids_not_tied=0
```
At every one of the 100,000 (query, rank) positions, our distance equals the distance of the provided id. Every id difference is therefore a tie: SIFT has duplicate base vectors, so the order inside a tie (including 5 tied top-1s) and which tied ids make the cut at rank 100 (11 ids) differ. We break ties by lower id. The distances are exact: all SIFT coordinates are integers ≤ 218, so every partial sum is an integer below 2^24 (`results/V-00/integer_check.txt`).

**Cost per rung** (8 threads, Low Power Mode, battery, loaded machine; `results/V-00/summary.txt`, raw `gt_<n>_run<i>.txt`, state in `machine_state.txt`):

| rung | runs | wall s, median (min-max) | peak RSS |
|---|---|---|---|
| 10K | 5 | 1.48 (1.42-1.69) | 11 MiB |
| 100K | 5 | 19.44 (17.22-22.32) | 70 MiB |
| 1M | 1 | 99.5 (an earlier run with the weaker check: 176.7) | 712 MiB |

Peak RSS is about the base vectors (n × 512 B) plus one n-entry (distance, id) buffer per thread. Disk: `data/` is 502 MiB (base 516 MB, query 5 MB, provided GT 4 MB, our three GT files 404 KB each); the 525 MB HDF5 was deleted after conversion. Wall times mainly reflect how little CPU the machine gave us; they aren't a property of the code.

Tests (`cargo test --release`): `topk_on_hand_made_points` (hand-made 1-d set with a tie; also checks `ground_truth` across 2 threads), `ivecs_roundtrip_and_rejects_truncation`, `recall_counts_overlap_ignoring_order`.
