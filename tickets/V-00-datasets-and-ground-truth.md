# V-00: SIFT1M dataset, scale-ladder subsets, exact ground truth
Status: done | Milestone: M0 | Depends on: none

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
- 2026-11-09 (review fixes): `ground_truth` is now single-threaded (`queries → topk`), so there is no `threads` param; `n == 0` or `k == 0` returns empty, with a test. `recall_at_k` is now tie-aware (distinct ids within the k-th true distance, 1e-5 relative slack), with tests for ties and repeated ids. `gt check` compares the saved 1M file with the provided ground truth without recomputing it, and the redundant tie loop is gone. The reader checks every row header directly. Removed the `debug = 1` profile. The result files now record the commands that produced them, and machine state is in one file. Regenerated 10K/100K: byte-identical to the threaded output (`gt_sha256_identity.txt`). The 1M file is still the one from the threaded version (commit 604c177), which used the same (distance, id) tie-break. Battery 12%, Low Power Mode on, so 1M was not rerun.
- 2026-11-09 (review round 2): `recall_at_k(base, query, found, truth, k)` now takes only ids and computes every distance itself with `l2sq`, using exact `<=` and no epsilon. The old 1e-5 relative slack could count a neighbour at k-th + 1 as a hit. `gt check` uses it; 1M recall stays 1.0. Trimmed `scripts/v00-tie-kinds.py` to the duplicate-vs-distinct counts.
- 2026-11-09 (during V-01 review): `scripts/v00-gt-ladder.sh <n> 5` was merged into `scripts/bench.sh`; the equivalent command is `scripts/bench.sh results/V-00 gt_<n> 5 /usr/bin/time -l target/release/gt <n>`. `data::l2sq` was replaced by `kernels::l2sq_auto`. The 10K/100K ground truth is byte-identical and the 1M `gt check` is unchanged (`results/V-01/gt_sha256_l2sq_auto.txt`).

## Review
- Round 1 (604c177): correctness PASS with findings (duplicate-tie wording, repeated ids inflated recall, ids-only recall biased by ties, k=0 panic); simplicity FAIL (evidence without commands, timings not labelled, unused `debug = 1`, redundant tie loop, threading not earned).
- Round 2 (60643ac): simplicity PASS; correctness FAIL (relative epsilon accepted neighbours at kth+1/+2; recall trusted index-reported distances).
- Round 3 (d7f645d): correctness PASS. recall_at_k recomputes both sides from ids with exact `<=`; `gt check` gives 1M recall@1/10/100 = 1.000000.
- Architect decisions: drop threading from ground truth (1.6x on a one-time job); tie-aware recall computed from ids only, with no epsilon.

## Answer / Evidence
**Data.** SIFT1M from `http://ann-benchmarks.com/sift-128-euclidean.hdf5`, sha256 `dd6f0a6ed6b7ebb8934680f861a33ed01ff33991eaee4fd60914d854a0ca5984`; converted base/query/groundtruth sha256s are in `results/V-00/data-NOTES.md` (mirror of the git-ignored `data/NOTES.md`). From `results/V-00/provenance.txt`:
```
data/dl/sift-128-euclidean.hdf5: OK
train (1000000, 128) float32 compression None
3aef8c409925cd1628c0959a347186f88cfb3a801d6e7b4301da731695271ded  -   (texmex, first 6602 base rows)
3aef8c409925cd1628c0959a347186f88cfb3a801d6e7b4301da731695271ded  -   (ours)
```
The full texmex tarball's sha256 is **NOT VERIFIED (FTP download stalled)**. The "provided" ground truth is ann-benchmarks' `neighbors`; whether it equals texmex's `sift_groundtruth.ivecs` is **NOT VERIFIED**.

**Correctness gate (1M, first 1,000 queries, top-100).** Tie-aware recall (`src/bench.rs`: unique found ids among the first k with `l2sq` ≤ the k-th true `l2sq`, both computed from `base`, with no epsilon), from `results/V-00/gt_check_1m.txt`:
```
ours=data/sift/gt_1000000.ivecs vs provided, tie-aware: recall@1=1.000000 recall@10=1.000000 recall@100=1.000000
positions_with_different_distance=0/100000
```
At all 100,000 (query, rank) positions, our distance equals the distance of the provided id. Every id difference is an equal-distance tie, and the distances are exact: all SIFT coordinates are integers ≤ 218, so every partial sum is an integer below 2^24 (`results/V-00/integer_check.txt`). Some ties are duplicate vectors and some are distinct vectors at the same distance (`results/V-00/tie_kinds.txt`):
```
positions with different ids: 1975 (duplicate vector 1537, distinct vector 438)
provided ids missing from our top-100: 11 (duplicate of a vector in ours 4, distinct 7)
```
We break ties by lower id; the provided file orders them differently. Under the earlier id-only recall these ties showed up as recall@1 = 0.995 and recall@100 = 0.99989 (`gt_1000000_run1.txt`). That is why recall is now tie-aware.

**Cost per rung: NOT REPRESENTATIVE** (on battery, Low Power Mode on, machine heavily loaded; threaded version, 8 threads, commit 604c177; `results/V-00/summary.txt`, raw `gt_<n>_run<i>.txt`, state in `machine_state.txt`):

| rung | runs | wall s, median (min-max) | peak RSS |
|---|---|---|---|
| 10K | 5 | 1.48 (1.42-1.69) | 11 MiB |
| 100K | 5 | 19.44 (17.22-22.32) | 70 MiB |
| 1M | 1 | 99.5 (an earlier run with the weaker check: 176.7) | 712 MiB |

Peak RSS is about the base vectors (n × 512 B) plus one n-entry (distance, id) buffer (one per thread in the threaded version that produced these numbers). The single-threaded version regenerated 100K with compute_s=10.8 in one run (`gt_sha256_identity.txt`), faster than the threaded median, which shows how starved the threads were. That is also NOT REPRESENTATIVE. Disk: `data/` is 502 MiB (base 516 MB, query 5 MB, provided GT 4 MB, our three GT files 404 KB each); the 525 MB HDF5 was deleted after conversion. Wall times mainly reflect how little CPU the machine gave us; they aren't a property of the code.

Tests (`cargo test --release`, 5 pass): `topk_on_hand_made_points` (hand-made 1-d set with a tie), `empty_base_or_zero_k_gives_empty_results`, `ivecs_roundtrip_and_rejects_truncation`, `recall_counts_overlap_ignoring_order`, `recall_counts_exact_ties_only_and_ids_once` (a neighbour at exactly the k-th distance counts, one at k-th + 1 doesn't, repeated ids count once).
